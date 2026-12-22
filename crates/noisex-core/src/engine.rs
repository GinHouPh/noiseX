use core::sync::atomic::Ordering;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use noisex_audio::{AudioBackend, AudioBackendError, AudioEndpointInfo};
use noisex_dsp::{AtomicDspParams, DenoiserProfile};

use crate::config::{
    load_config, save_config, AppConfig, DspConfig, EndpointRef, MicMonitorStatus,
    PipelineEndpointConfig, PipelineId, PipelineMode, PipelineStatus, RxChannelMode,
};
use crate::error::{EngineError, EngineErrorCode};
use crate::monitor::MicMonitorController;
use crate::pipeline::{AudioPipeline, AudioPipelineHandle};
use crate::routing::RoutingValidator;
use crate::telemetry::EngineTelemetrySnapshot;

/// Auto-shutoff timeout for `Mic Monitor` (`DR-004`).
pub const MIC_MONITOR_TIMEOUT_SECS: f32 = 60.0;

struct ControllerState {
    config_path: PathBuf,
    config: AppConfig,
    endpoints: Vec<AudioEndpointInfo>,
    telemetry: EngineTelemetrySnapshot,
    ui_visible: bool,
    pipelines: HashMap<PipelineId, AudioPipelineHandle>,
    monitor: MicMonitorController,
    degraded_since: HashMap<PipelineId, Instant>,
    last_reconnect_attempt: HashMap<PipelineId, Instant>,
}

/// Orchestrator managing dual-pipeline lifecycles, `RoutingValidator`, `MicMonitor`, and `ConfigStore`.
/// Note: Control-plane state lives off the real-time audio callbacks (`DR-005`), while real-time DSP
/// parameters use wait-free `Arc<AtomicDspParams>`.
pub struct EngineController;

impl EngineController {
    /// Initializes `EngineController` with `backend` and `config_path`, performing `WF-004` first-run
    /// seeding or `.bak` corruption recovery and returning a clonable `EngineHandle`.
    pub fn spawn(backend: Box<dyn AudioBackend>, config_path: PathBuf) -> EngineHandle {
        let first_run = !config_path.exists();
        let (mut config, startup_err) = load_config(&config_path);
        let endpoints = backend.list_endpoints(None).unwrap_or_default();

        if first_run {
            config.seed_first_run_endpoints(&endpoints);
            let _ = save_config(&config_path, &config);
        }

        let dsp_atomics = Arc::new(AtomicDspParams::default());
        sync_dsp_atomics(&dsp_atomics, &config.dsp);

        let routing_validation = RoutingValidator::classify(&config, None, &endpoints);
        let telemetry = EngineTelemetrySnapshot {
            routing_validation,
            active_warning_banner: startup_err.map(|e| e.message),
            ..EngineTelemetrySnapshot::default()
        };

        let inner = ControllerState {
            config_path,
            config,
            endpoints,
            telemetry,
            ui_visible: true,
            pipelines: HashMap::new(),
            monitor: MicMonitorController::new(),
            degraded_since: HashMap::new(),
            last_reconnect_attempt: HashMap::new(),
        };

        EngineHandle {
            backend: Arc::from(backend),
            dsp_atomics,
            state: Arc::new(Mutex::new(inner)),
        }
    }
}

/// Clonable control-plane handle consumed by `noisex-app` and integration tests (`contracts/api_contracts.md`).
#[derive(Clone)]
pub struct EngineHandle {
    backend: Arc<dyn AudioBackend>,
    dsp_atomics: Arc<AtomicDspParams>,
    state: Arc<Mutex<ControllerState>>,
}

impl EngineHandle {
    /// Returns cached discovered Audio Endpoints (`US-005`).
    pub fn list_endpoints(&self) -> Vec<AudioEndpointInfo> {
        self.state
            .lock()
            .map(|s| s.endpoints.clone())
            .unwrap_or_default()
    }

    /// Re-enumerates Windows Audio Endpoints from the underlying `AudioBackend` (`US-005`).
    pub fn refresh_endpoints(&self) -> Result<Vec<AudioEndpointInfo>, EngineError> {
        let fresh = self.backend.list_endpoints(None).map_err(map_backend_err)?;
        let mut guard = self.lock_state()?;
        guard.endpoints = fresh.clone();
        Self::recompute_validation(&mut guard);
        Ok(fresh)
    }

    /// Validates topology (`DR-001`..`DR-003`) and starts real `AudioPipeline` workers (`US-003`, `US-006`).
    pub fn start_engine(&self) -> Result<(), EngineError> {
        let mut guard = self.lock_state()?;
        let mon_ref = (guard.telemetry.mic_monitor_status == MicMonitorStatus::Active)
            .then_some(guard.config.mic_monitor_output.as_ref())
            .flatten();
        RoutingValidator::validate(&guard.config, mon_ref, &guard.endpoints)?;

        self.dsp_atomics.bypass.store(false, Ordering::Relaxed);
        self.dsp_atomics.tx_mute.store(false, Ordering::Relaxed);
        let desired = desired_pipeline_ids(guard.config.pipeline_mode);

        for pid in desired {
            if guard.pipelines.contains_key(&pid) {
                continue;
            }
            match self.spawn_pipeline_locked(&mut guard, pid) {
                Ok(()) => {}
                Err(err) => {
                    // Roll back any pipeline started by this call (DR-009 fault containment keeps siblings clean).
                    Self::stop_all_pipelines(&mut guard);
                    match pid {
                        PipelineId::OutboundTx => {
                            guard.telemetry.outbound_tx.status = PipelineStatus::Error
                        }
                        PipelineId::InboundRx => {
                            guard.telemetry.inbound_rx.status = PipelineStatus::Error
                        }
                    }
                    Self::recompute_validation(&mut guard);
                    return Err(err);
                }
            }
        }

        Self::refresh_stored_statuses(&mut guard, &self.dsp_atomics);
        Self::recompute_validation(&mut guard);
        Ok(())
    }

    /// Stops all active pipelines cleanly (`WF-001`), joining MMCSS workers and closing OS streams.
    pub fn stop_engine(&self) -> Result<(), EngineError> {
        let mut handles: Vec<AudioPipelineHandle> = {
            let mut guard = self.lock_state()?;
            guard.pipelines.drain().map(|(_, h)| h).collect()
        };
        for handle in handles.drain(..) {
            handle.stop();
        }
        let mut guard = self.lock_state()?;
        guard.monitor.stop();
        guard.telemetry.outbound_tx.status = PipelineStatus::Stopped;
        guard.telemetry.inbound_rx.status = PipelineStatus::Stopped;
        guard.telemetry.mic_monitor_status = MicMonitorStatus::Off;
        guard.telemetry.mic_monitor_remaining_secs = 0.0;
        Ok(())
    }

    /// Switches `PipelineMode` (`OutboundOnly` | `InboundOnly` | `Bidirectional`), enforcing `WF-003`.
    pub fn set_pipeline_mode(&self, mode: PipelineMode) -> Result<(), EngineError> {
        let mut guard = self.lock_state()?;
        let any_running = !guard.pipelines.is_empty();

        let mut candidate = guard.config.clone();
        candidate.pipeline_mode = mode;

        if any_running {
            RoutingValidator::validate(&candidate, None, &guard.endpoints)?;
            guard.config = candidate;
            let desired = desired_pipeline_ids(mode);
            Self::stop_undesired_pipelines(&mut guard, &desired);
            for pid in desired {
                if !guard.pipelines.contains_key(&pid) {
                    self.spawn_pipeline_locked(&mut guard, pid)?;
                }
            }
            Self::refresh_stored_statuses(&mut guard, &self.dsp_atomics);
        } else {
            guard.config = candidate;
        }

        Self::recompute_validation(&mut guard);
        let _ = save_config(&guard.config_path, &guard.config);
        Ok(())
    }

    /// Updates input/output `EndpointRef` bindings for `pipeline_id` (`US-003`, `US-005`).
    /// If that pipeline is currently live, it is restarted hot with the new endpoints (`WF-003`).
    pub fn set_pipeline_endpoints(
        &self,
        pipeline_id: PipelineId,
        mut endpoints: PipelineEndpointConfig,
    ) -> Result<(), EngineError> {
        if let Some(frames) = endpoints.preferred_buffer_frames {
            endpoints.preferred_buffer_frames = Some(frames.clamp(64, 2048));
        }
        let mut guard = self.lock_state()?;
        let was_live = guard.pipelines.contains_key(&pipeline_id);

        if was_live {
            let mut candidate = guard.config.clone();
            match pipeline_id {
                PipelineId::OutboundTx => candidate.outbound_tx = endpoints.clone(),
                PipelineId::InboundRx => candidate.inbound_rx = endpoints.clone(),
            }
            candidate.sanitize_in_place();
            RoutingValidator::validate(&candidate, None, &guard.endpoints)?;
            guard.config = candidate;

            if let Some(old) = guard.pipelines.remove(&pipeline_id) {
                old.stop();
            }
            self.spawn_pipeline_locked(&mut guard, pipeline_id)?;
        } else {
            match pipeline_id {
                PipelineId::OutboundTx => guard.config.outbound_tx = endpoints,
                PipelineId::InboundRx => guard.config.inbound_rx = endpoints,
            }
            guard.config.sanitize_in_place();
        }

        Self::refresh_stored_statuses(&mut guard, &self.dsp_atomics);
        Self::recompute_validation(&mut guard);
        let _ = save_config(&guard.config_path, &guard.config);
        Ok(())
    }

    /// Toggles click-free Bypass Mode across active pipelines (`US-002`).
    pub fn set_bypass(&self, bypassed: bool) -> Result<(), EngineError> {
        let mut guard = self.lock_state()?;
        let tx_live = is_pipeline_live(guard.telemetry.outbound_tx.status);
        let rx_live = is_pipeline_live(guard.telemetry.inbound_rx.status);
        if !tx_live && !rx_live {
            return Err(EngineError::new(
                EngineErrorCode::ErrPipelineNotRunning,
                "Start an audio pipeline before toggling Bypass Mode.",
            ));
        }

        self.dsp_atomics.bypass.store(bypassed, Ordering::Relaxed);
        let next_status = if bypassed {
            PipelineStatus::Bypassed
        } else {
            PipelineStatus::Running
        };
        if tx_live {
            guard.telemetry.outbound_tx.status = next_status;
        }
        if rx_live {
            guard.telemetry.inbound_rx.status = next_status;
        }
        Ok(())
    }

    /// Toggles TX Mute (`DR-010`): TX output renders silence while pipelines keep
    /// running; RX and the Mic Monitor tee are unaffected. Wait-free atomic (`DR-005`).
    pub fn set_tx_mute(&self, muted: bool) -> Result<(), EngineError> {
        let guard = self.lock_state()?;
        let tx_live = guard.pipelines.contains_key(&PipelineId::OutboundTx);
        if !tx_live {
            return Err(EngineError::new(
                EngineErrorCode::ErrPipelineNotRunning,
                "Start the outbound pipeline before toggling TX Mute.",
            ));
        }
        self.dsp_atomics.tx_mute.store(muted, Ordering::Relaxed);
        Ok(())
    }

    /// Persists startup preferences (`launch_at_login`, hotkey bindings) sanitized
    /// per `database_schema.md` (`CR-004`). Hotkey OS registration is the app's job.
    pub fn set_startup_preferences(
        &self,
        launch_at_login: bool,
        hotkey_bypass: &str,
        hotkey_tx_mute: &str,
    ) -> Result<(), EngineError> {
        let mut guard = self.lock_state()?;
        guard.config.launch_at_login = launch_at_login;
        guard.config.hotkey_bypass = hotkey_bypass.to_string();
        guard.config.hotkey_tx_mute = hotkey_tx_mute.to_string();
        guard.config.sanitize_in_place();
        save_config(&guard.config_path, &guard.config)
    }

    /// Hot-swaps active neural `DenoiserProfile` (`Eco` ↔ `Max`) wait-free (`US-001`).
    pub fn set_denoiser_profile(&self, profile: DenoiserProfile) {
        self.dsp_atomics
            .profile_is_max
            .store(matches!(profile, DenoiserProfile::Max), Ordering::Relaxed);
        if let Ok(mut guard) = self.state.lock() {
            guard.config.dsp.profile = profile;
            let _ = save_config(&guard.config_path, &guard.config);
        }
    }

    /// Updates `Suppression Strength` (`[0.0, 1.0]`, clamped per `DR-007`) wait-free via atomics (`US-001`).
    pub fn set_suppression_strength(&self, strength: f32) {
        let clamped = if strength.is_finite() {
            strength.clamp(0.0, 1.0)
        } else {
            0.85
        };
        self.dsp_atomics.strength.store(clamped);
        if let Ok(mut guard) = self.state.lock() {
            guard.config.dsp.suppression_strength = clamped;
            let _ = save_config(&guard.config_path, &guard.config);
        }
    }

    /// Updates advanced DSP parameters and `RxChannelMode` (`US-002`, `US-004`).
    pub fn set_advanced_dsp(
        &self,
        dsp: DspConfig,
        rx_mode: RxChannelMode,
    ) -> Result<(), EngineError> {
        let mut guard = self.lock_state()?;
        guard.config.dsp = dsp;
        guard.config.rx_channel_mode = rx_mode;
        guard.config.sanitize_in_place();
        sync_dsp_atomics(&self.dsp_atomics, &guard.config.dsp);
        save_config(&guard.config_path, &guard.config)
    }

    /// Enables or disables `"Hear Myself"` `Mic Monitor`, enforcing `DR-002` and `DR-004` (`US-008`).
    pub fn set_mic_monitor(
        &self,
        enabled: bool,
        output_override: Option<EndpointRef>,
    ) -> Result<(), EngineError> {
        let mut guard = self.lock_state()?;
        if !enabled {
            guard.monitor.stop();
            guard.telemetry.mic_monitor_status = MicMonitorStatus::Off;
            guard.telemetry.mic_monitor_remaining_secs = 0.0;
            return Ok(());
        }

        if !guard.ui_visible {
            return Err(EngineError::new(
                EngineErrorCode::ErrMonitorRequiresVisibleUi,
                "Open the noiseX window to run Mic Test.",
            ));
        }

        let target = output_override
            .clone()
            .or_else(|| guard.config.mic_monitor_output.clone())
            .ok_or_else(|| {
                EngineError::new(
                    EngineErrorCode::ErrMonitorOpenFailed,
                    "Could not start Mic Test: no playback device selected.",
                )
            })?;

        // Validate only the monitor topology (FLOW-001: "Test Mic" must work even when
        // the configured TX pipeline has no virtual cable selected yet). The override
        // is persisted only after validation succeeds.
        RoutingValidator::validate_monitor_output(&guard.config, &target, &guard.endpoints)?;
        if let Some(override_ref) = output_override {
            guard.config.mic_monitor_output = Some(override_ref);
        }

        // Start the real monitor tee pipeline (TX input -> monitor playback output, WF-002).
        let tx_input = guard
            .config
            .outbound_tx
            .input_device
            .clone()
            .ok_or_else(|| {
                EngineError::new(
                    EngineErrorCode::ErrMonitorOpenFailed,
                    "Could not start Mic Test: no microphone device selected.",
                )
            })?;
        let monitor_pair = PipelineEndpointConfig {
            input_device: Some(tx_input),
            output_device: Some(target.clone()),
            preferred_buffer_frames: guard.config.outbound_tx.preferred_buffer_frames,
        };
        let catalog = guard.endpoints.clone();
        guard
            .monitor
            .start(
                Arc::clone(&self.backend),
                &monitor_pair,
                &catalog,
                Arc::clone(&self.dsp_atomics),
            )
            .map_err(|_| {
                EngineError::new(
                    EngineErrorCode::ErrMonitorOpenFailed,
                    "Could not start Mic Test on the selected playback device.",
                )
            })?;

        guard.telemetry.mic_monitor_status = MicMonitorStatus::Active;
        guard.telemetry.mic_monitor_remaining_secs = MIC_MONITOR_TIMEOUT_SECS;
        Ok(())
    }

    /// Notifies `EngineController` of GUI window visibility; hiding forces `Mic Monitor` `off` (`DR-004`).
    pub fn notify_ui_visibility(&self, visible: bool) {
        if let Ok(mut guard) = self.state.lock() {
            guard.ui_visible = visible;
            if !visible && guard.telemetry.mic_monitor_status == MicMonitorStatus::Active {
                guard.monitor.stop();
                guard.telemetry.mic_monitor_status = MicMonitorStatus::Off;
                guard.telemetry.mic_monitor_remaining_secs = 0.0;
            }
        }
    }

    /// Advances internal timers deterministically (for `DR-004` 60s timeout & reconnect tests without sleep flakiness).
    pub fn advance_clock(&self, elapsed: Duration) {
        if let Ok(mut guard) = self.state.lock() {
            if guard.telemetry.mic_monitor_status == MicMonitorStatus::Active {
                let next = guard.telemetry.mic_monitor_remaining_secs - elapsed.as_secs_f32();
                if next <= 0.0 {
                    guard.monitor.stop();
                    guard.telemetry.mic_monitor_status = MicMonitorStatus::Off;
                    guard.telemetry.mic_monitor_remaining_secs = 0.0;
                    guard.telemetry.active_warning_banner =
                        Some("Mic test auto-stopped after 60s".to_string());
                } else {
                    guard.telemetry.mic_monitor_remaining_secs = next;
                }
            }
        }
    }

    /// Returns a snapshot of live engine telemetry (`contracts/api_contracts.md`).
    pub fn read_telemetry_snapshot(&self) -> EngineTelemetrySnapshot {
        self.poll_hotplug_reconnects();
        let guard = match self.state.lock() {
            Ok(g) => g,
            Err(_) => return EngineTelemetrySnapshot::default(),
        };
        let mut snap = guard.telemetry.clone();
        let bypassed = self.dsp_atomics.bypass.load(Ordering::Relaxed);
        for (pid, handle) in &guard.pipelines {
            let mut live = handle.telemetry().snapshot(*pid);
            if bypassed && live.status == PipelineStatus::Running {
                live.status = PipelineStatus::Bypassed;
            }
            match pid {
                PipelineId::OutboundTx => snap.outbound_tx = live,
                PipelineId::InboundRx => snap.inbound_rx = live,
            }
        }
        snap
    }

    /// Returns the current `AppConfig` (`contracts/api_contracts.md`).
    pub fn current_config(&self) -> AppConfig {
        self.state
            .lock()
            .map(|s| s.config.clone())
            .unwrap_or_default()
    }

    /// Exposes shared wait-free `AtomicDspParams` for DSP workers.
    pub fn dsp_atomics(&self) -> Arc<AtomicDspParams> {
        Arc::clone(&self.dsp_atomics)
    }

    fn spawn_pipeline_locked(
        &self,
        guard: &mut ControllerState,
        pipeline_id: PipelineId,
    ) -> Result<(), EngineError> {
        let pair = match pipeline_id {
            PipelineId::OutboundTx => guard.config.outbound_tx.clone(),
            PipelineId::InboundRx => guard.config.inbound_rx.clone(),
        };
        let handle = AudioPipeline::start(
            Arc::clone(&self.backend),
            pipeline_id,
            &pair,
            &guard.endpoints,
            Arc::clone(&self.dsp_atomics),
            guard.config.rx_channel_mode,
            true,
        )?;
        guard.pipelines.insert(pipeline_id, handle);
        Ok(())
    }

    fn stop_all_pipelines(guard: &mut ControllerState) {
        let handles: Vec<AudioPipelineHandle> = guard.pipelines.drain().map(|(_, h)| h).collect();
        for handle in handles {
            handle.stop();
        }
    }

    fn stop_undesired_pipelines(guard: &mut ControllerState, desired: &[PipelineId]) {
        let undesired: Vec<PipelineId> = guard
            .pipelines
            .keys()
            .filter(|id| !desired.contains(id))
            .copied()
            .collect();
        for pid in undesired {
            if let Some(handle) = guard.pipelines.remove(&pid) {
                handle.stop();
            }
        }
    }

    fn refresh_stored_statuses(state: &mut ControllerState, atomics: &AtomicDspParams) {
        let bypassed = atomics.bypass.load(Ordering::Relaxed);
        let live_state = if bypassed {
            PipelineStatus::Bypassed
        } else {
            PipelineStatus::Running
        };
        state.telemetry.outbound_tx.status =
            if state.pipelines.contains_key(&PipelineId::OutboundTx) {
                live_state
            } else if state.telemetry.outbound_tx.status != PipelineStatus::Error {
                PipelineStatus::Stopped
            } else {
                state.telemetry.outbound_tx.status
            };
        state.telemetry.inbound_rx.status = if state.pipelines.contains_key(&PipelineId::InboundRx)
        {
            live_state
        } else if state.telemetry.inbound_rx.status != PipelineStatus::Error {
            PipelineStatus::Stopped
        } else {
            state.telemetry.inbound_rx.status
        };
    }

    /// Hot-plug reconnect supervisor tick (`WF-001`, `DR-009`, `NFR-008`): driven from
    /// `read_telemetry_snapshot` (GUI polls at 2–60 Hz). Detects `degraded_device_lost` pipelines,
    /// retries restart at most every 500 ms once endpoints reappear, and gives up after 5 minutes.
    fn poll_hotplug_reconnects(&self) {
        let mut guard = match self.state.lock() {
            Ok(g) => g,
            Err(_) => return,
        };

        // Monitor pipeline fault -> force monitor off (never resurrect self-test unexpectedly).
        let monitor_degraded = guard.monitor.telemetry().is_some_and(|t| {
            t.snapshot(PipelineId::OutboundTx).status == PipelineStatus::DegradedDeviceLost
        });
        if monitor_degraded {
            guard.monitor.stop();
            guard.telemetry.mic_monitor_status = MicMonitorStatus::Off;
            guard.telemetry.mic_monitor_remaining_secs = 0.0;
            guard.telemetry.active_warning_banner =
                Some("Mic Test device disconnected.".to_string());
        }

        let degraded_ids: Vec<PipelineId> = guard
            .pipelines
            .iter()
            .filter_map(|(pid, h)| {
                (h.telemetry().snapshot(*pid).status == PipelineStatus::DegradedDeviceLost)
                    .then_some(*pid)
            })
            .collect();

        // Clear stale tracking for pipelines that recovered or were manually stopped.
        guard
            .degraded_since
            .retain(|pid, _| degraded_ids.contains(pid));
        guard
            .last_reconnect_attempt
            .retain(|pid, _| degraded_ids.contains(pid));

        if degraded_ids.is_empty() {
            return;
        }

        let now = Instant::now();
        for pid in degraded_ids {
            guard.telemetry.active_warning_banner = Some(
                "Audio device disconnected — waiting to auto-reconnect when plugged back in."
                    .to_string(),
            );

            let since = *guard.degraded_since.entry(pid).or_insert(now);
            if now.duration_since(since) > Duration::from_secs(300) {
                if let Some(handle) = guard.pipelines.remove(&pid) {
                    handle.stop();
                }
                guard.degraded_since.remove(&pid);
                guard.last_reconnect_attempt.remove(&pid);
                match pid {
                    PipelineId::OutboundTx => {
                        guard.telemetry.outbound_tx.status = PipelineStatus::Stopped
                    }
                    PipelineId::InboundRx => {
                        guard.telemetry.inbound_rx.status = PipelineStatus::Stopped
                    }
                }
                continue;
            }

            let due = guard
                .last_reconnect_attempt
                .get(&pid)
                .is_none_or(|t| now.duration_since(*t) >= Duration::from_millis(500));
            if !due {
                continue;
            }
            guard.last_reconnect_attempt.insert(pid, now);

            if let Ok(fresh) = self.backend.list_endpoints(None) {
                guard.endpoints = fresh;
            }
            if RoutingValidator::validate(&guard.config, None, &guard.endpoints).is_err() {
                continue;
            }

            // Spawn replacement first; inserting replaces (and drops/stops) the degraded handle.
            if self.spawn_pipeline_locked(&mut guard, pid).is_ok() {
                guard.degraded_since.remove(&pid);
                guard.last_reconnect_attempt.remove(&pid);
                guard.telemetry.active_warning_banner = None;
                Self::refresh_stored_statuses(&mut guard, &self.dsp_atomics);
            }
        }
    }

    fn lock_state(&self) -> Result<std::sync::MutexGuard<'_, ControllerState>, EngineError> {
        self.state.lock().map_err(|_| {
            EngineError::new(
                EngineErrorCode::ErrEndpointOpenFailed,
                "Internal engine controller state lock poisoned.",
            )
        })
    }

    fn recompute_validation(state: &mut ControllerState) {
        let mon_ref = (state.telemetry.mic_monitor_status == MicMonitorStatus::Active)
            .then_some(state.config.mic_monitor_output.as_ref())
            .flatten();
        state.telemetry.routing_validation =
            RoutingValidator::classify(&state.config, mon_ref, &state.endpoints);
    }
}

const fn is_pipeline_live(status: PipelineStatus) -> bool {
    matches!(status, PipelineStatus::Running | PipelineStatus::Bypassed)
}

fn desired_pipeline_ids(mode: PipelineMode) -> Vec<PipelineId> {
    match mode {
        PipelineMode::OutboundOnly => vec![PipelineId::OutboundTx],
        PipelineMode::InboundOnly => vec![PipelineId::InboundRx],
        PipelineMode::Bidirectional => vec![PipelineId::OutboundTx, PipelineId::InboundRx],
    }
}

fn sync_dsp_atomics(atomics: &AtomicDspParams, dsp: &DspConfig) {
    atomics.profile_is_max.store(
        matches!(dsp.profile, DenoiserProfile::Max),
        Ordering::Relaxed,
    );
    atomics.strength.store(dsp.suppression_strength);
    atomics
        .hpf_enabled
        .store(dsp.hpf_enabled, Ordering::Relaxed);
    atomics.hpf_cutoff_hz.store(dsp.hpf_cutoff_hz);
    atomics
        .vad_gate_enabled
        .store(dsp.vad_gate_enabled, Ordering::Relaxed);
    atomics
        .vad_gate_threshold_dbfs
        .store(dsp.vad_gate_threshold_dbfs);
    atomics.limiter_ceiling_dbfs.store(dsp.limiter_ceiling_dbfs);
}

fn map_backend_err(err: AudioBackendError) -> EngineError {
    match err {
        AudioBackendError::AsioUnavailable => EngineError::new(
            EngineErrorCode::ErrAsioUnavailable,
            "ASIO backend is unavailable (no ASIO drivers installed or binary built without ASIO support).",
        ),
        AudioBackendError::DeviceNotFound(msg) => EngineError::new(
            EngineErrorCode::ErrMissingDevice,
            format!("Audio device not found: {msg}"),
        ),
        AudioBackendError::EndpointOpenFailed(msg) => EngineError::new(
            EngineErrorCode::ErrEndpointOpenFailed,
            format!("Could not open audio device: {msg}"),
        ),
    }
}
