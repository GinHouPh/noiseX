use core::f32::consts::PI;
use core::sync::atomic::{AtomicUsize, Ordering};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use noisex_audio::{create_spsc_audio_ring, AdaptiveResampler};

struct CountingAlloc;

thread_local! {
    static TRACK_ALLOCS: Cell<bool> = const { Cell::new(false) };
}

static THREAD_ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);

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

fn simulate_clock_skew_soak(input_sr: u32, output_sr: u32, skew_ppm: f64, duration_secs: usize) {
    let channels = 1_usize;
    let target_midpoint_frames = 240_usize; // 5.0 ms @ 48 kHz
    let (mut out_prod, mut out_cons, telemetry) =
        create_spsc_audio_ring(8192, channels, target_midpoint_frames);

    let mut resampler =
        AdaptiveResampler::new(input_sr, output_sr, channels, 240, target_midpoint_frames)
            .expect("construct AdaptiveResampler");

    // Pre-fill ring to exact target midpoint (240 frames = 5.0 ms)
    out_prod.push_interleaved(&vec![0.0_f32; target_midpoint_frames * channels]);

    // Simulate 10 ms ticks across `duration_secs` (e.g. 3,600s = 360,000 ticks = 60 minutes!).
    let total_ticks = duration_secs * 100;
    let skewed_input_frames_per_tick =
        ((input_sr as f64) * 0.010) * (1.0 + skew_ppm * 1.0e-6);
    let output_frames_per_tick = ((output_sr as f64) * 0.010).round() as usize;

    let mut fractional_in_accum = 0.0_f64;
    let mut in_buf = [0.0_f32; 1024];
    let mut resampled_buf = [0.0_f32; 2048];
    let mut render_buf = [0.0_f32; 1024];
    let mut max_steady_fill_err_ms = 0.0_f32;

    for tick in 0..total_ticks {
        fractional_in_accum += skewed_input_frames_per_tick;
        let in_frames_now = fractional_in_accum.floor() as usize;
        fractional_in_accum -= in_frames_now as f64;

        for (i, s) in in_buf[..in_frames_now].iter_mut().enumerate() {
            let phase = ((tick * 480 + i) as f32) * 2.0 * PI * 300.0 / (input_sr as f32);
            *s = 0.2 * phase.sin();
        }

        // Update PI clock-drift controller every 20 ms (2 ticks) per CR-004
        if tick % 2 == 0 {
            let current_fill = out_prod.available_frames();
            let _ppm = resampler.update_from_ring_fill(current_fill);
        }

        let produced =
            resampler.process_interleaved(&in_buf[..in_frames_now], &mut resampled_buf);
        out_prod.push_interleaved(&resampled_buf[..produced]);

        let _popped = out_cons.pop_interleaved_or_silence(&mut render_buf[..output_frames_per_tick]);

        // After 5-second PI controller convergence, measure peak excursion from 240-frame midpoint
        if tick >= 500 {
            let fill_now = out_cons.available_frames() as isize;
            let err_frames = (fill_now - (target_midpoint_frames as isize)).unsigned_abs();
            let err_ms = (err_frames as f32) / (output_sr as f32) * 1000.0;
            if err_ms > max_steady_fill_err_ms {
                max_steady_fill_err_ms = err_ms;
            }
        }
    }

    assert_eq!(
        telemetry.xrun_count(),
        0,
        "NFR-002 violated ({input_sr}->{output_sr}, {skew_ppm} ppm): recorded {} XRuns",
        telemetry.xrun_count()
    );
    assert!(
        max_steady_fill_err_ms <= 2.0,
        "NFR-002 violated ({input_sr}->{output_sr}, {skew_ppm} ppm): fill error {max_steady_fill_err_ms:.3} ms exceeded +-2.0 ms"
    );
}

#[test]
fn test_nfr002_plus_and_minus_150ppm_clock_skew_60min_zero_xruns() {
    // Full 60-minute (3,600s) simulated soak in --release; 10-minute (600s) in unoptimized debug
    let secs = if cfg!(debug_assertions) { 600 } else { 3_600 };
    simulate_clock_skew_soak(48_000, 48_000, 150.0, secs);
    simulate_clock_skew_soak(44_100, 48_000, -150.0, secs);
}

#[test]
fn test_dr005_zero_heap_alloc_in_ring_and_adaptive_resampler() {
    let (mut prod, mut cons, telemetry) = create_spsc_audio_ring(4096, 2, 240);
    let mut resampler =
        AdaptiveResampler::new(44_100, 48_000, 2, 240, 240).expect("stereo resampler");

    let in_chunk = [0.05_f32; 441 * 2];
    let mut mid_buf = [0.0_f32; 1024 * 2];
    let mut out_chunk = [0.0_f32; 480 * 2];

    // Pre-fill midpoint
    prod.push_interleaved(&[0.0_f32; 240 * 2]);

    let steps = if cfg!(debug_assertions) { 400 } else { 5_000 };
    let allocs = count_thread_allocations(|| {
        for step in 0..steps {
            if step % 2 == 0 {
                let _ = resampler.update_from_ring_fill(prod.available_frames());
            }
            let produced = resampler.process_interleaved(&in_chunk, &mut mid_buf);
            prod.push_interleaved(&mid_buf[..produced]);
            let _ = cons.pop_interleaved_or_silence(&mut out_chunk);
        }
    });

    assert_eq!(
        allocs, 0,
        "DR-005 / NFR-006 violated: SpscAudioRing + AdaptiveResampler allocated {allocs} times"
    );
    assert_eq!(telemetry.xrun_count(), 0);
}
