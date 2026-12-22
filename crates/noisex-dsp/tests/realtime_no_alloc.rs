use core::f32::consts::PI;
use core::sync::atomic::{AtomicUsize, Ordering};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::Arc;

use noisex_dsp::{
    linear_to_dbfs, AtomicDspParams, DspChain, MaxDenoiserStage, FRAME_SAMPLES_48K,
    INTERNAL_DSP_SAMPLE_RATE_HZ,
};

struct CountingAlloc;

thread_local! {
    static TRACK_ALLOCS: Cell<bool> = const { Cell::new(false) };
}

static THREAD_ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);

// Note: Test-only custom global allocator required by testing_strategy.md §1 to prove DR-005 / NFR-006.
// Production crates forbid unsafe_code via `#![forbid(unsafe_code)]` in crates/noisex-dsp/src/lib.rs.
#[allow(unsafe_code)]
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let tracking = TRACK_ALLOCS.try_with(Cell::get).unwrap_or(false);
        if tracking {
            THREAD_ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL_ALLOC: CountingAlloc = CountingAlloc;

fn count_thread_allocations<F: FnOnce()>(f: F) -> usize {
    THREAD_ALLOC_COUNT.store(0, Ordering::Relaxed);
    TRACK_ALLOCS.with(|c| c.set(true));
    f();
    TRACK_ALLOCS.with(|c| c.set(false));
    THREAD_ALLOC_COUNT.load(Ordering::Relaxed)
}

#[test]
fn test_dr005_zero_heap_alloc_on_dsp_hot_path() {
    let params = Arc::new(AtomicDspParams::default());
    let mut chain = DspChain::new(Arc::clone(&params));
    chain.warm_up_current_thread();

    let mut frame = [0.0_f32; FRAME_SAMPLES_48K];
    let total_frames = if cfg!(debug_assertions) { 400 } else { 10_000 };
    let switch_to_max = total_frames / 4;
    let change_strength = total_frames / 2;
    let enable_bypass = (total_frames * 3) / 4;
    let disable_bypass = (total_frames * 7) / 8;

    let allocs = count_thread_allocations(|| {
        for step in 0..total_frames {
            for (i, s) in frame.iter_mut().enumerate() {
                let t =
                    ((step * FRAME_SAMPLES_48K + i) as f32) / (INTERNAL_DSP_SAMPLE_RATE_HZ as f32);
                *s = 0.15 * (2.0 * PI * 220.0 * t).sin() + 0.02 * ((i as f32) * 0.73).sin();
            }

            if step == switch_to_max {
                params.profile_is_max.store(true, Ordering::Relaxed);
            }
            if step == change_strength {
                params.strength.store(0.45);
            }
            if step == enable_bypass {
                params.bypass.store(true, Ordering::Relaxed);
            }
            if step == disable_bypass {
                params.bypass.store(false, Ordering::Relaxed);
                params.profile_is_max.store(false, Ordering::Relaxed);
            }

            let _metrics = chain.process_frame_48k(&mut frame);
        }
    });

    assert_eq!(
        allocs, 0,
        "DR-005 / NFR-006 violated: real-time DspChain::process_frame_48k allocated {allocs} times on heap"
    );
    let _ = MaxDenoiserStage::new();
}

#[test]
fn test_us002_bypass_crossfade_has_no_click_discontinuity() {
    let params = Arc::new(AtomicDspParams::default());
    params.strength.store(0.0); // Pure unity gain path to isolate bypass crossfade step continuity
    params.hpf_enabled.store(false, Ordering::Relaxed);
    params.vad_gate_enabled.store(false, Ordering::Relaxed);

    let mut chain = DspChain::new(Arc::clone(&params));
    chain.warm_up_current_thread();

    let freq = 300.0_f32;
    let amp = 0.35_f32;
    // Nominal sample-to-sample delta of a 300 Hz sine at 48 kHz is `2*pi*300/48000 * 0.35 = 0.01374`.
    let max_nominal_slope = 2.0 * PI * freq / (INTERNAL_DSP_SAMPLE_RATE_HZ as f32) * amp;

    let mut history = Vec::with_capacity(FRAME_SAMPLES_48K * 12);
    for frame_idx in 0..12 {
        if frame_idx == 6 {
            params.bypass.store(true, Ordering::Relaxed);
        }
        if frame_idx == 9 {
            params.bypass.store(false, Ordering::Relaxed);
        }
        let mut frame = [0.0_f32; FRAME_SAMPLES_48K];
        for (i, s) in frame.iter_mut().enumerate() {
            let sample_n = frame_idx * FRAME_SAMPLES_48K + i;
            *s = amp * (2.0 * PI * freq * (sample_n as f32) / 48_000.0).sin();
        }
        chain.process_frame_48k(&mut frame);
        history.extend_from_slice(&frame);
    }

    // Check around frames 6..11 (after initial 480-sample delay pre-fill) for any step discontinuity.
    let mut max_step_transient = 0.0_f32;
    for w in history[FRAME_SAMPLES_48K * 3..].windows(2) {
        let excess_jump = ((w[1] - w[0]).abs() - max_nominal_slope).max(0.0);
        if excess_jump > max_step_transient {
            max_step_transient = excess_jump;
        }
    }

    let transient_dbfs = linear_to_dbfs(max_step_transient);
    assert!(
        transient_dbfs < -60.0,
        "Expected Bypass crossfade step transient < -60 dBFS, got {transient_dbfs:.2} dBFS"
    );
}

#[test]
fn test_cr003_zero_strength_preserves_lookahead_aligned_dry_signal() {
    let params = Arc::new(AtomicDspParams::default());
    params.profile_is_max.store(true, Ordering::Relaxed);
    params.strength.store(0.0);
    params.hpf_enabled.store(false, Ordering::Relaxed);
    params.vad_gate_enabled.store(false, Ordering::Relaxed);

    let mut chain = DspChain::new(Arc::clone(&params));
    let latency = chain.active_latency_samples();
    assert_eq!(
        latency, 960,
        "Max profile lookahead+STFT delay must be 960 samples (20 ms)"
    );

    let total_samples = FRAME_SAMPLES_48K * 8;
    let input: Vec<f32> = (0..total_samples)
        .map(|n| 0.4 * (2.0 * PI * 500.0 * (n as f32) / 48_000.0).sin())
        .collect();
    let mut output = Vec::with_capacity(total_samples);

    for chunk in input.chunks_exact(FRAME_SAMPLES_48K) {
        let mut frame = [0.0_f32; FRAME_SAMPLES_48K];
        frame.copy_from_slice(chunk);
        chain.process_frame_48k(&mut frame);
        output.extend_from_slice(&frame);
    }

    // After `latency` samples (960) + crossfade settle, output[n] must match input[n - latency].
    for n in (latency + 240)..total_samples {
        let diff = (output[n] - input[n - latency]).abs();
        assert!(
            diff < 1.0e-4,
            "CR-003 dry delay alignment mismatch at sample {n}: out={} expected={} diff={diff}",
            output[n],
            input[n - latency]
        );
    }
}
