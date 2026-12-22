use std::collections::HashSet;

use noisex_audio::{
    detect_virtual_cable_group, AudioEndpointInfo, AudioHostKind, EndpointDirection,
};

use crate::config::{
    AppConfig, EndpointRef, PipelineEndpointConfig, PipelineMode, RoutingValidation,
};
use crate::error::{EngineError, EngineErrorCode};

/// Single source of truth for `DR-001`..`DR-003` feedback-loop and multi-ASIO validation.
pub struct RoutingValidator;

impl RoutingValidator {
    /// Validates the active topology in `config` (plus optional `Mic Monitor` output) against discovered `endpoints`.
    pub fn validate(
        config: &AppConfig,
        monitor_output: Option<&EndpointRef>,
        endpoints: &[AudioEndpointInfo],
    ) -> Result<RoutingValidation, EngineError> {
        let tx_active = matches!(
            config.pipeline_mode,
            PipelineMode::OutboundOnly | PipelineMode::Bidirectional
        );
        let rx_active = matches!(
            config.pipeline_mode,
            PipelineMode::InboundOnly | PipelineMode::Bidirectional
        );

        let mut active_asio_drivers = HashSet::new();
        let mut active_capture_cable_groups = Vec::new();

        let mut tx_out_group: Option<String> = None;
        let mut rx_in_group: Option<String> = None;

        if tx_active {
            let (in_info, out_info) =
                Self::resolve_pair(&config.outbound_tx, endpoints, &mut active_asio_drivers)?;
            let in_group = Self::cable_group_of(&in_info);
            let out_group = Self::cable_group_of(&out_info);

            // DR-002: Single-pipeline self-loopback prevention.
            if in_info.device_id == out_info.device_id
                || (in_group.is_some() && in_group == out_group)
            {
                return Err(EngineError::new(
                    EngineErrorCode::ErrFeedbackLoop,
                    "Selected Outbound output loops back into the Outbound input device and was blocked to prevent audio feedback.",
                ));
            }
            if let Some(g) = in_group {
                active_capture_cable_groups.push(g);
            }
            // TX output cable is captured by the call application, so Mic Monitor must not render into it either.
            if let Some(g) = out_group.clone() {
                active_capture_cable_groups.push(g);
            }
            tx_out_group = out_group;
        }

        if rx_active {
            let (in_info, out_info) =
                Self::resolve_pair(&config.inbound_rx, endpoints, &mut active_asio_drivers)?;
            let in_group = Self::cable_group_of(&in_info);
            let out_group = Self::cable_group_of(&out_info);

            // DR-002: Single-pipeline self-loopback prevention.
            if in_info.device_id == out_info.device_id
                || (in_group.is_some() && in_group == out_group)
            {
                return Err(EngineError::new(
                    EngineErrorCode::ErrFeedbackLoop,
                    "Selected Inbound output loops back into the Inbound input device and was blocked to prevent audio feedback.",
                ));
            }
            if let Some(g) = in_group.clone() {
                active_capture_cable_groups.push(g);
            }
            rx_in_group = in_group;
        }

        // DR-001: Bidirectional Dual-Cable Isolation.
        if tx_active && rx_active && tx_out_group.is_some() && tx_out_group == rx_in_group {
            return Err(EngineError::new(
                EngineErrorCode::ErrSingleCableBidirectional,
                "Bidirectional mode requires two separate virtual cables (for example VB-Cable A and VB-Cable B) to prevent a feedback loop.",
            ));
        }

        // DR-002: Active Mic Monitor loopback prevention.
        if let Some(mon_ref) = monitor_output {
            let mon_info = Self::resolve_endpoint(mon_ref, EndpointDirection::Output, endpoints)?;
            if mon_info.host == AudioHostKind::Asio {
                active_asio_drivers.insert(mon_info.device_id.clone());
            }
            if let Some(mon_group) = Self::cable_group_of(&mon_info) {
                if active_capture_cable_groups.iter().any(|g| g == &mon_group) {
                    return Err(EngineError::new(
                        EngineErrorCode::ErrFeedbackLoop,
                        "Selected Mic Test output loops back into an active input virtual cable and was blocked to prevent audio feedback.",
                    ));
                }
            }
        }

        // DR-003: Single-ASIO-Driver Process Exclusivity.
        if active_asio_drivers.len() > 1 {
            return Err(EngineError::new(
                EngineErrorCode::ErrMultipleAsioDrivers,
                "Windows ASIO allows only one ASIO driver at a time. Pair your ASIO device with a WASAPI virtual cable, or select channels on the same ASIO interface.",
            ));
        }

        Ok(RoutingValidation::Valid)
    }

    /// Validates only the Mic Monitor topology (`DR-002`/`DR-003`). Unlike [`Self::validate`],
    /// a configured-but-incomplete pipeline pair (e.g. no virtual cable installed yet,
    /// `FLOW-001` failure branch) is skipped instead of failing with `ERR_MISSING_DEVICE`,
    /// so `"Test Mic"` still works; complete active pairs keep full loopback protection.
    pub fn validate_monitor_output(
        config: &AppConfig,
        monitor_output: &EndpointRef,
        endpoints: &[AudioEndpointInfo],
    ) -> Result<(), EngineError> {
        let mon_info =
            Self::resolve_endpoint(monitor_output, EndpointDirection::Output, endpoints)?;

        let mut active_asio_drivers = HashSet::new();
        let mut capture_groups: Vec<String> = Vec::new();

        // The monitor always sources from the TX input device, so its cable group is
        // a capture group even when the TX pipeline itself is stopped.
        if let Some(in_ref) = &config.outbound_tx.input_device {
            if let Ok(in_info) = Self::resolve_endpoint(in_ref, EndpointDirection::Input, endpoints)
            {
                if let Some(g) = Self::cable_group_of(&in_info) {
                    capture_groups.push(g);
                }
            }
        }

        let tx_active = matches!(
            config.pipeline_mode,
            PipelineMode::OutboundOnly | PipelineMode::Bidirectional
        );
        let rx_active = matches!(
            config.pipeline_mode,
            PipelineMode::InboundOnly | PipelineMode::Bidirectional
        );

        if tx_active
            && config.outbound_tx.input_device.is_some()
            && config.outbound_tx.output_device.is_some()
        {
            let (in_info, out_info) =
                Self::resolve_pair(&config.outbound_tx, endpoints, &mut active_asio_drivers)?;
            if let Some(g) = Self::cable_group_of(&in_info) {
                capture_groups.push(g);
            }
            if let Some(g) = Self::cable_group_of(&out_info) {
                capture_groups.push(g);
            }
        }
        if rx_active
            && config.inbound_rx.input_device.is_some()
            && config.inbound_rx.output_device.is_some()
        {
            let (in_info, _) =
                Self::resolve_pair(&config.inbound_rx, endpoints, &mut active_asio_drivers)?;
            if let Some(g) = Self::cable_group_of(&in_info) {
                capture_groups.push(g);
            }
        }

        if let Some(mon_group) = Self::cable_group_of(&mon_info) {
            if capture_groups.iter().any(|g| g == &mon_group) {
                return Err(EngineError::new(
                    EngineErrorCode::ErrFeedbackLoop,
                    "Selected Mic Test output loops back into an active input virtual cable and was blocked to prevent audio feedback.",
                ));
            }
        }

        if mon_info.host == AudioHostKind::Asio {
            active_asio_drivers.insert(mon_info.device_id.clone());
        }
        if active_asio_drivers.len() > 1 {
            return Err(EngineError::new(
                EngineErrorCode::ErrMultipleAsioDrivers,
                "Windows ASIO allows only one ASIO driver at a time. Pair your ASIO device with a WASAPI virtual cable, or select channels on the same ASIO interface.",
            ));
        }

        Ok(())
    }

    /// Maps a validation result into a non-throwing `RoutingValidation` enum for live UI telemetry.
    pub fn classify(
        config: &AppConfig,
        monitor_output: Option<&EndpointRef>,
        endpoints: &[AudioEndpointInfo],
    ) -> RoutingValidation {
        match Self::validate(config, monitor_output, endpoints) {
            Ok(valid) => valid,
            Err(err) => match err.code {
                EngineErrorCode::ErrMissingDevice => RoutingValidation::InvalidMissingDevice,
                EngineErrorCode::ErrSingleCableBidirectional => {
                    RoutingValidation::InvalidSingleCableBidirectional
                }
                EngineErrorCode::ErrFeedbackLoop => RoutingValidation::InvalidFeedbackLoop,
                EngineErrorCode::ErrMultipleAsioDrivers => {
                    RoutingValidation::InvalidMultipleAsioDrivers
                }
                _ => RoutingValidation::InvalidMissingDevice,
            },
        }
    }

    fn resolve_pair(
        pair: &PipelineEndpointConfig,
        endpoints: &[AudioEndpointInfo],
        active_asio_drivers: &mut HashSet<String>,
    ) -> Result<(AudioEndpointInfo, AudioEndpointInfo), EngineError> {
        let in_ref = pair.input_device.as_ref().ok_or_else(|| {
            EngineError::new(
                EngineErrorCode::ErrMissingDevice,
                "Select both an input and output audio device for the active pipeline.",
            )
        })?;
        let out_ref = pair.output_device.as_ref().ok_or_else(|| {
            EngineError::new(
                EngineErrorCode::ErrMissingDevice,
                "Select both an input and output audio device for the active pipeline.",
            )
        })?;

        let in_info = Self::resolve_endpoint(in_ref, EndpointDirection::Input, endpoints)?;
        let out_info = Self::resolve_endpoint(out_ref, EndpointDirection::Output, endpoints)?;

        if in_info.host == AudioHostKind::Asio {
            active_asio_drivers.insert(in_info.device_id.clone());
        }
        if out_info.host == AudioHostKind::Asio {
            active_asio_drivers.insert(out_info.device_id.clone());
        }

        Ok((in_info, out_info))
    }

    fn resolve_endpoint(
        ep_ref: &EndpointRef,
        direction: EndpointDirection,
        endpoints: &[AudioEndpointInfo],
    ) -> Result<AudioEndpointInfo, EngineError> {
        endpoints
            .iter()
            .find(|e| {
                e.direction == direction
                    && e.host == ep_ref.host
                    && (e.device_id == ep_ref.device_id || e.display_name == ep_ref.display_name)
            })
            .cloned()
            .ok_or_else(|| {
                EngineError::new(
                    EngineErrorCode::ErrMissingDevice,
                    format!(
                        "Audio device '{}' is not currently available.",
                        ep_ref.display_name
                    ),
                )
            })
    }

    fn cable_group_of(info: &AudioEndpointInfo) -> Option<String> {
        info.virtual_cable_group_key
            .clone()
            .or_else(|| detect_virtual_cable_group(&info.display_name))
    }
}
