//! Sound of the computer or the microphone on Windows and macOS.
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use super::{STEP, Source};
use crate::analysis::RATE;

#[derive(Default)]
struct Queue {
    frames: VecDeque<[f32; 2]>,
    broken: bool,
}

pub struct Input {
    source: Source,
    device: cpal::Device,
    shared: Arc<(Mutex<Queue>, Condvar)>,
    /// Nothing arrived last time
    idle: bool,
    _stream: cpal::Stream,
}

fn device(source: Source) -> Option<cpal::Device> {
    let host = cpal::default_host();
    match source {
        Source::System => host.default_output_device(),
        Source::Microphone => host.default_input_device(),
    }
}

impl Input {
    pub fn open(source: Source) -> Option<Self> {
        let device = device(source)?;
        // Reading from an output delivers what it is playing
        let config = match source {
            Source::System => device.default_output_config(),
            Source::Microphone => device.default_input_config(),
        };
        let config = config.ok()?.config();
        let channels = usize::from(config.channels.max(1));
        let mut resampler = Resampler::new(config.sample_rate);
        let shared = Arc::<(Mutex<Queue>, Condvar)>::default();
        let (ours, errors) = (Arc::clone(&shared), Arc::clone(&shared));
        let stream = device
            .build_input_stream(
                config,
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    let mut q = ours.0.lock().unwrap();
                    for f in data.chunks_exact(channels) {
                        let frame = [f[0], f[1.min(channels - 1)]];
                        resampler.push(frame, |f| q.frames.push_back(f));
                    }
                    // Never lag behind the sound
                    let old = q.frames.len().saturating_sub(STEP * 8);
                    q.frames.drain(..old);
                    ours.1.notify_all();
                },
                move |e| {
                    use cpal::ErrorKind::{DeviceNotAvailable, StreamInvalidated};
                    if matches!(e.kind(), DeviceNotAvailable | StreamInvalidated) {
                        errors.0.lock().unwrap().broken = true;
                        errors.1.notify_all();
                    }
                },
                None,
            )
            .ok()?;
        stream.play().ok()?;
        Some(Self {
            source,
            device,
            shared,
            idle: false,
            _stream: stream,
        })
    }

    /// Waits for new sound. false = the connection is gone
    pub fn read(&mut self, buf: &mut [[f32; 2]]) -> bool {
        let step = Duration::from_secs_f64(buf.len() as f64 / f64::from(RATE));
        // Windows delivers nothing at all while nobody is playing anything. That is silence
        let patience = if self.idle { step } else { step * 6 };
        let q = self.shared.0.lock().unwrap();
        let short = |q: &mut Queue| !q.broken && q.frames.len() < buf.len();
        let (mut q, _) = self
            .shared
            .1
            .wait_timeout_while(q, patience, short)
            .unwrap();
        self.idle = q.frames.len() < buf.len();
        for b in buf {
            *b = q.frames.pop_front().unwrap_or_default();
        }
        !q.broken
    }

    /// The user has switched to other speakers or another microphone
    pub fn outdated(&self, _: Duration) -> bool {
        let now = device(self.source).and_then(|d| d.id().ok());
        now.is_some() && now != self.device.id().ok()
    }
}

/// Converts to our sample rate, linear is good enough for a picture
struct Resampler {
    /// Input frames per output frame
    step: f64,
    /// Position of the next output frame after `last`
    at: f64,
    last: [f32; 2],
}

impl Resampler {
    fn new(rate: u32) -> Self {
        Self {
            step: f64::from(rate.max(1)) / f64::from(RATE),
            at: 1.0,
            last: [0.0; 2],
        }
    }

    fn push(&mut self, new: [f32; 2], mut out: impl FnMut([f32; 2])) {
        while self.at <= 1.0 {
            let k = self.at as f32;
            out([0, 1].map(|i| self.last[i] + (new[i] - self.last[i]) * k));
            self.at += self.step;
        }
        self.at -= 1.0;
        self.last = new;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resampler_keeps_time_and_values() {
        for rate in [44_100, RATE, 96_000, 192_000] {
            let mut r = Resampler::new(rate);
            let mut out = Vec::new();
            for i in 0..rate {
                r.push([i as f32 / rate as f32, 0.5], |f| out.push(f));
            }
            assert!((out.len() as i64 - i64::from(RATE)).abs() <= 1, "{rate}");
            let middle = out[RATE as usize / 2];
            assert!((middle[0] - 0.5).abs() < 0.001, "{rate} {middle:?}");
            assert!((middle[1] - 0.5).abs() < 0.001);
        }
    }
}
