#![forbid(unsafe_code)]

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use rtrb::{Consumer, Producer, RingBuffer};

/// Shared lock-free telemetry for an `SpscAudioRing` (`DR-005`).
#[derive(Debug)]
pub struct RingTelemetry {
    xrun_count: AtomicU64,
    prefill_complete: AtomicBool,
    channels: usize,
    target_prefill_samples: usize,
}

impl RingTelemetry {
    /// Returns cumulative buffer underruns + overruns recorded since stream start (`XRun`).
    #[inline]
    pub fn xrun_count(&self) -> u64 {
        self.xrun_count.load(Ordering::Relaxed)
    }

    /// Resets XRun counter and re-arms startup pre-fill cushion.
    pub fn reset(&self) {
        self.xrun_count.store(0, Ordering::Relaxed);
        self.prefill_complete.store(false, Ordering::Relaxed);
    }

    /// Number of interleaved channels carried by this ring.
    #[inline]
    pub const fn channels(&self) -> usize {
        self.channels
    }
}

/// Producer half of a wait-free SPSC audio ring buffer (`rtrb 0.4.1`).
pub struct SpscAudioProducer {
    producer: Producer<f32>,
    telemetry: Arc<RingTelemetry>,
}

/// Consumer half of a wait-free SPSC audio ring buffer (`rtrb 0.4.1`).
pub struct SpscAudioConsumer {
    consumer: Consumer<f32>,
    telemetry: Arc<RingTelemetry>,
    last_frame_sample: [f32; 8],
}

/// Allocates a bounded wait-free SPSC ring buffer holding `capacity_frames * channels` samples,
/// pre-configured to wait for `target_prefill_frames` before starting render drain (`NFR-002`, `DR-005`).
pub fn create_spsc_audio_ring(
    capacity_frames: usize,
    channels: usize,
    target_prefill_frames: usize,
) -> (SpscAudioProducer, SpscAudioConsumer, Arc<RingTelemetry>) {
    let ch = channels.clamp(1, 8);
    let cap_samples = capacity_frames.max(target_prefill_frames * 2).max(256) * ch;
    let target_prefill_samples = target_prefill_frames * ch;

    let (producer, consumer) = RingBuffer::<f32>::new(cap_samples);
    let telemetry = Arc::new(RingTelemetry {
        xrun_count: AtomicU64::new(0),
        prefill_complete: AtomicBool::new(target_prefill_samples == 0),
        channels: ch,
        target_prefill_samples,
    });

    (
        SpscAudioProducer {
            producer,
            telemetry: Arc::clone(&telemetry),
        },
        SpscAudioConsumer {
            consumer,
            telemetry: Arc::clone(&telemetry),
            last_frame_sample: [0.0; 8],
        },
        telemetry,
    )
}

impl SpscAudioProducer {
    /// Pushes interleaved `samples` wait-free with zero heap allocations.
    /// If the ring lacks space for the entire slice, writes as many whole frames as fit and records an `XRun` overrun.
    pub fn push_interleaved(&mut self, samples: &[f32]) -> usize {
        if samples.is_empty() {
            return 0;
        }
        let ch = self.telemetry.channels;
        let free_slots = self.producer.slots();
        let writable_frames = (free_slots.min(samples.len())) / ch;
        let writable_samples = writable_frames * ch;

        if writable_samples < samples.len() {
            self.telemetry.xrun_count.fetch_add(1, Ordering::Relaxed);
        }
        if writable_samples == 0 {
            return 0;
        }

        if let Ok(mut chunk) = self.producer.write_chunk(writable_samples) {
            let (first, second) = chunk.as_mut_slices();
            let split = first.len();
            first.copy_from_slice(&samples[..split]);
            if !second.is_empty() {
                second.copy_from_slice(&samples[split..writable_samples]);
            }
            chunk.commit_all();
        }

        let filled_samples = self.producer_filled_samples();
        if filled_samples >= self.telemetry.target_prefill_samples {
            self.telemetry
                .prefill_complete
                .store(true, Ordering::Release);
        }
        writable_samples
    }

    /// Returns currently queued whole frames waiting in the ring (`CR-004` feedback input).
    #[inline]
    pub fn available_frames(&self) -> usize {
        self.producer_filled_samples() / self.telemetry.channels
    }

    /// Returns available free frame capacity before overrun.
    #[inline]
    pub fn free_frames(&self) -> usize {
        self.producer.slots() / self.telemetry.channels
    }

    #[inline]
    fn producer_filled_samples(&self) -> usize {
        self.producer
            .buffer()
            .capacity()
            .saturating_sub(self.producer.slots())
    }
}

impl SpscAudioConsumer {
    /// Pops `out.len()` interleaved samples wait-free with zero heap allocations.
    /// During initial startup pre-fill, outputs silence without counting an XRun; after pre-fill,
    /// any underrun smoothly decays the last sample to zero and increments `xrun_count`.
    pub fn pop_interleaved_or_silence(&mut self, out: &mut [f32]) -> usize {
        if out.is_empty() {
            return 0;
        }
        let ch = self.telemetry.channels;
        let avail_slots = self.consumer.slots();

        if !self.telemetry.prefill_complete.load(Ordering::Acquire) {
            if avail_slots >= self.telemetry.target_prefill_samples {
                self.telemetry
                    .prefill_complete
                    .store(true, Ordering::Release);
            } else {
                out.fill(0.0);
                return 0;
            }
        }

        let readable_frames = (avail_slots.min(out.len())) / ch;
        let readable_samples = readable_frames * ch;

        if readable_samples > 0 {
            if let Ok(chunk) = self.consumer.read_chunk(readable_samples) {
                let (first, second) = chunk.as_slices();
                let split = first.len();
                out[..split].copy_from_slice(first);
                if !second.is_empty() {
                    out[split..readable_samples].copy_from_slice(second);
                }
                chunk.commit_all();
            }

            let last_base = readable_samples - ch;
            self.last_frame_sample[..ch].copy_from_slice(&out[last_base..readable_samples]);
        }

        if readable_samples < out.len() {
            self.telemetry.xrun_count.fetch_add(1, Ordering::Relaxed);
            // Smooth zero-click exponential fade-out across missing tail frames
            let missing_frames = (out.len() - readable_samples) / ch;
            for f in 0..missing_frames {
                let decay = (1.0 - ((f + 1) as f32 / (missing_frames.max(1) as f32))).max(0.0);
                let base = readable_samples + f * ch;
                for c in 0..ch {
                    out[base + c] = self.last_frame_sample[c] * decay;
                }
            }
            self.last_frame_sample.fill(0.0);
        }

        readable_samples
    }

    /// Pops up to `out.len()` interleaved samples without counting partial reads as XRuns
    /// (used on the capture-to-DSP worker side where the worker drains available chunks).
    pub fn pop_available_interleaved(&mut self, out: &mut [f32]) -> usize {
        if out.is_empty() {
            return 0;
        }
        let ch = self.telemetry.channels;
        let readable_frames = (self.consumer.slots().min(out.len())) / ch;
        let readable_samples = readable_frames * ch;
        if readable_samples == 0 {
            return 0;
        }
        if let Ok(chunk) = self.consumer.read_chunk(readable_samples) {
            let (first, second) = chunk.as_slices();
            let split = first.len();
            out[..split].copy_from_slice(first);
            if !second.is_empty() {
                out[split..readable_samples].copy_from_slice(second);
            }
            chunk.commit_all();
        }
        readable_samples
    }

    /// Returns currently queued whole frames waiting to be consumed.
    #[inline]
    pub fn available_frames(&self) -> usize {
        self.consumer.slots() / self.telemetry.channels
    }
}
