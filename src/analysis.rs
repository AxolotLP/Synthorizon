//! Turns sound into numbers the scenes can move to.
use std::sync::Arc;

use rustfft::num_complex::Complex32;
use rustfft::{Fft, FftPlanner};

pub const RATE: u32 = 48000;
pub const BANDS: usize = 64;
pub const WAVE: usize = 512;
const SIZE: usize = 4096;
const LOW: f32 = 35.0;
const HIGH: f32 = 14000.0;

#[derive(Clone, Debug)]
pub struct State {
    /// Loudness per band from low to high, 0..1
    pub bands: [f32; BANDS],
    /// Slowly falling peaks of the bands
    pub peaks: [f32; BANDS],
    /// Current waveform, -1..1
    pub wave: [f32; WAVE],
    pub bass: f32,
    pub treble: f32,
    /// Jumps to 1 on every beat and fades out
    pub beat: f32,
    pub silent: bool,
    pub connected: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            bands: [0.0; BANDS],
            peaks: [0.0; BANDS],
            wave: [0.0; WAVE],
            bass: 0.0,
            treble: 0.0,
            beat: 0.0,
            silent: true,
            connected: true,
        }
    }
}

pub struct Analyzer {
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    sound: Vec<f32>,
    state: State,
    /// Loudest band of the last seconds in dB, so quiet music moves just as much
    top: f32,
    /// Loudest sample of the last seconds
    amplitude: f32,
    /// Usual strength of the low notes
    usual: f32,
    since_beat: f32,
    since_sound: f32,
}

impl Default for Analyzer {
    fn default() -> Self {
        let hann = |i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / SIZE as f32).cos();
        Self {
            fft: FftPlanner::new().plan_fft_forward(SIZE),
            window: (0..SIZE).map(hann).collect(),
            sound: vec![0.0; SIZE],
            state: State::default(),
            top: -30.0,
            amplitude: 0.1,
            usual: 0.0,
            since_beat: 1.0,
            since_sound: 10.0,
        }
    }
}

/// Frequency at a band border
fn border(i: f32) -> f32 {
    LOW * (HIGH / LOW).powf(i / BANDS as f32)
}

fn mean(v: &[f32]) -> f32 {
    v.iter().sum::<f32>() / v.len() as f32
}

impl Analyzer {
    pub fn push(&mut self, new: &[[f32; 2]]) -> State {
        let dt = new.len() as f32 / RATE as f32;
        let n = new.len().min(SIZE);
        self.sound.drain(..n);
        let mono = new[new.len() - n..].iter().map(|s| (s[0] + s[1]) * 0.5);
        self.sound
            .extend(mono.map(|v| if v.is_finite() { v } else { 0.0 }));
        let loud = self.sound[SIZE - n..]
            .iter()
            .fold(0f32, |m, v| m.max(v.abs()));
        self.since_sound = if loud > 0.0005 {
            0.0
        } else {
            self.since_sound + dt
        };
        self.state.silent = self.since_sound > 1.0;

        let mut data: Vec<Complex32> = self
            .sound
            .iter()
            .zip(&self.window)
            .map(|(s, w)| Complex32::new(s * w, 0.0))
            .collect();
        self.fft.process(&mut data);
        let bin = RATE as f32 / SIZE as f32;
        // A full-scale tone has the strength 1
        let strength = |i: usize| data[i.min(SIZE / 2)].norm() * 4.0 / SIZE as f32;
        let mut db = [0f32; BANDS];
        for (i, out) in db.iter_mut().enumerate() {
            let (a, b) = (border(i as f32) / bin, border(i as f32 + 1.0) / bin);
            let peak = if b - a < 1.5 {
                // The low bands are narrower than the steps of the analysis
                let m = (a + b) / 2.0;
                let (low, part) = (m as usize, m.fract());
                strength(low) * (1.0 - part) + strength(low + 1) * part
            } else {
                (a.round() as usize..=b.round() as usize)
                    .map(strength)
                    .fold(0.0, f32::max)
            };
            // High notes are weaker in music, but should be visible just as well
            let tilt = 3.0 * (border(i as f32) / 1000.0).log2();
            *out = 20.0 * (peak + 1e-7).log10() + tilt;
        }
        let top = db.iter().copied().fold(-60.0, f32::max);
        let speed = if top > self.top { 4.0 } else { 0.3 };
        self.top += (top - self.top) * (dt * speed).min(1.0);
        for (i, db) in db.iter().enumerate() {
            let v = ((db - self.top + 38.0) / 40.0).clamp(0.0, 1.0);
            let v = if loud > 0.0005 { v * v } else { 0.0 };
            let old = &mut self.state.bands[i];
            let speed = if v > *old { 45.0 } else { 9.0 };
            *old += (v - *old) * (dt * speed).min(1.0);
            let peak = &mut self.state.peaks[i];
            *peak = (*peak - dt * 0.35).max(*old);
        }

        // Bands up to about 150 Hz
        let bass: f32 = (3..12).map(strength).map(|v| v * v).sum::<f32>().sqrt();
        self.since_beat += dt;
        self.state.beat *= (-dt * 6.0).exp();
        if bass > self.usual * 1.35 && bass > 0.004 && self.since_beat > 0.24 {
            self.state.beat = 1.0;
            self.since_beat = 0.0;
        }
        self.usual += (bass - self.usual) * (dt * 2.5).min(1.0);
        self.state.bass = mean(&self.state.bands[..15]);
        self.state.treble = mean(&self.state.bands[40..]);
        self.wave(loud, dt);
        self.state.clone()
    }

    fn wave(&mut self, loud: f32, dt: f32) {
        self.amplitude = loud.max(self.amplitude * (-dt * 0.5).exp()).max(0.01);
        // Always begin where the curve crosses zero upwards, then the picture stands still
        let span = WAVE * 2;
        let last = SIZE - span - 24;
        let first = last - 1200;
        let start = (first..last)
            .find(|&i| self.sound[i] <= 0.0 && self.sound[i + 1] > 0.0)
            .unwrap_or(first);
        for (i, out) in self.state.wave.iter_mut().enumerate() {
            let at = start + i * 2;
            // Without the highest notes the curve is calmer
            let v = mean(&self.sound[at..at + 24]) * 1.3 / self.amplitude;
            *out += (v.clamp(-1.0, 1.0) - *out) * (dt * 40.0).min(1.0);
        }
    }
}

/// Short piece of music for tests and pictures: kick drum, bass and a melody
pub fn demo(sample: usize) -> [f32; 2] {
    let t = sample as f32 / RATE as f32;
    let tone = |f: f32| (std::f32::consts::TAU * f * t).sin();
    let beat = t % 0.5;
    let kick = (std::f32::consts::TAU * (50.0 * beat + 5.0 * (1.0 - (-beat * 30.0).exp()))).sin()
        * (-beat * 9.0).exp();
    let root = [55.0, 43.65, 65.41, 49.0][(t / 2.0) as usize % 4];
    let bass = (1..8u8)
        .map(|n| tone(root * f32::from(n)) / f32::from(n))
        .sum::<f32>();
    let step = [4.0, 6.0, 8.0, 12.0, 10.0, 8.0, 6.0, 5.0][(t * 8.0) as usize % 8];
    let pluck = (-(t % 0.125) * 14.0).exp();
    let lead = (1..12u8)
        .map(|n| tone(root * step * f32::from(n)) / f32::from(n))
        .sum::<f32>()
        * pluck;
    let hat = ((sample as f32 * 12.9898).sin() * 43758.547).fract() * (-(t % 0.25) * 60.0).exp();
    let v = kick * 0.5 + bass * 0.10 + lead * 0.10 + hat * 0.08;
    [v; 2]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(a: &mut Analyzer, seconds: f32, f: impl Fn(usize) -> f32) -> Vec<State> {
        (0..(seconds * RATE as f32) as usize / 512)
            .map(|step| {
                let block: Vec<[f32; 2]> = (0..512).map(|i| [f(step * 512 + i); 2]).collect();
                a.push(&block)
            })
            .collect()
    }

    fn sine(f: f32, volume: f32) -> impl Fn(usize) -> f32 {
        move |i| (std::f32::consts::TAU * f * i as f32 / RATE as f32).sin() * volume
    }

    #[test]
    fn tones_hit_their_band() {
        for f in [60.0, 440.0, 3000.0, 10000.0] {
            // Quiet and loud music should look alike
            for volume in [0.02, 0.8] {
                let s = feed(&mut Analyzer::default(), 4.0, sine(f, volume));
                let s = s.last().unwrap();
                let best = (0..BANDS).max_by(|&a, &b| s.bands[a].total_cmp(&s.bands[b]));
                let i = best.unwrap() as f32;
                assert!(
                    border(i - 1.0) <= f && f <= border(i + 2.0),
                    "{f} Hz: band {i}"
                );
                assert!(s.bands[i as usize] > 0.6, "{f} Hz at {volume}");
                assert!(!s.silent);
            }
        }
    }

    #[test]
    fn beats_are_counted() {
        let s = feed(&mut Analyzer::default(), 10.0, |i| demo(i)[0]);
        let beats = s.windows(2).filter(|w| w[1].beat > w[0].beat).count();
        // 120 beats per minute
        assert!((17..=22).contains(&beats), "{beats}");
    }

    #[test]
    fn silence_and_broken_values() {
        let mut a = Analyzer::default();
        feed(&mut a, 1.0, |i| demo(i)[0]);
        feed(&mut a, 0.1, |_| f32::NAN);
        let s = feed(&mut a, 3.0, |_| 0.0);
        let s = s.last().unwrap();
        assert!(s.silent);
        assert!(s.bands.iter().all(|v| *v < 0.01));
        assert!(s.wave.iter().all(|v| v.abs() < 0.01));
    }
}
