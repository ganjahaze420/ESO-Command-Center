// Deterministic one-shot synthesis. Times in milliseconds, frequencies in Hz.
// A strike excites several independently damped modes of a resonant body.
use super::{Cue, RATE};
use std::f32::consts::{PI, TAU};
const MS: usize = RATE / 1000;
struct Mix(Vec<f32>);
impl Mix {
    fn new(ms: usize) -> Self {
        Self(vec![0.; ms * MS])
    }
    fn layer(&mut self, start: usize, length: usize, mut sample: impl FnMut(f32) -> f32) {
        for (i, v) in self.0[start * MS..]
            .iter_mut()
            .take(length * MS)
            .enumerate()
        {
            *v += sample(i as f32 / RATE as f32);
        }
    }
    fn tone(&mut self, start: usize, hz: f32, gain: f32, attack: f32, decay: f32) {
        let end = (attack + decay * 6.) as usize;
        self.layer(start, end, |t| {
            let ms = t * 1000.;
            let env = if ms < attack {
                (ms / attack * PI * 0.5).sin()
            } else {
                (-(ms - attack) / decay).exp()
            };
            gain * env * (t * TAU * hz).sin()
        });
    }
    // Difference of two low-pass filters isolates the grain of a scrape or hit.
    fn texture(&mut self, start: usize, len: usize, gain: f32, soft: bool) {
        let mut seed = 0x81425679u32.wrapping_add(start as u32);
        let (mut slow, mut fast) = (0., 0.);
        self.layer(start, len, |t| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let n = (seed as i32) as f32 / i32::MAX as f32;
            fast += (n - fast) * if soft { 0.19 } else { 0.67 };
            slow += (n - slow) * 0.035;
            let x = t * 1000. / len as f32;
            let shape = if len > 70 {
                (PI * x).sin() * (0.72 + 0.18 * (TAU * t * 21.).sin() + 0.1 * (TAU * t * 53.).sin())
            } else {
                (1. - x).powi(4)
            };
            (fast - slow) * gain * shape
        })
    }
    fn bell(&mut self, start: usize, hz: f32, g: f32) {
        for (ratio, gain, decay) in [
            (1., 0.68, 205.),
            (1.004, 0.19, 165.),
            (2.007, 0.26, 141.),
            (2.714, 0.17, 83.),
            (4.18, 0.066, 54.),
            (5.44, 0.04, 33.),
        ] {
            self.tone(start, hz * ratio, g * gain, 12., decay)
        }
    }
    fn wood(&mut self, start: usize, hz: f32, g: f32) {
        self.texture(start, 12, g * 0.74, true);
        for (ratio, gain, decay) in [
            (1., 0.9, 21.),
            (1.58, 0.5, 14.),
            (2.83, 0.38, 8.),
            (4.37, 0.14, 6.),
        ] {
            self.tone(start, hz * ratio, g * gain, 0.7, decay)
        }
    }
    fn coin(&mut self, start: usize, hz: f32, g: f32, damp: f32) {
        self.texture(start, 9, g * 0.22, false);
        for (ratio, gain, decay) in [
            (1., 0.57, 65.),
            (1.023, 0.28, 44.),
            (1.617, 0.49, 37.),
            (2.44, 0.21, 21.),
            (314.0 / 100.0, 0.08, 12.),
        ] {
            self.tone(start, hz * ratio, g * gain, 2.5, decay * damp)
        }
    }
    fn harp(&mut self, start: usize, hz: f32, g: f32) {
        self.texture(start, 11, g * 0.13, true);
        for i in 1..=5 {
            let h = i as f32;
            self.tone(
                start,
                hz * h * (1. + 0.0001 * h * h),
                g / h.powf(1.8),
                4.,
                164. / h.sqrt(),
            )
        }
    }
    fn shimmer(&mut self, start: usize, hz: f32, g: f32) {
        for (i, r) in [1., 1.502, 2.004, 2.998].into_iter().enumerate() {
            self.tone(start + i * 32, hz * r, g / (i + 1) as f32, 54., 182.);
            self.tone(
                start + i * 32,
                hz * r + 3.7,
                g * 0.53 / (i + 1) as f32,
                83.,
                189.,
            );
        }
    }
    fn room(&mut self) {
        for delay in [37, 59, 93] {
            let d = delay * MS;
            for i in d..self.0.len() {
                self.0[i] += self.0[i - d] * 0.078;
            }
        }
    }
    fn finish(mut self, peak: f32) -> Vec<i16> {
        for (i, x) in self.0.iter_mut().rev().take(14 * MS).enumerate() {
            *x *= i as f32 / (14 * MS) as f32
        }
        // Match the strongest 50 ms window across timbres. Leave headroom for
        // simultaneous events, including a reconciliation with a repair.
        let high = self.0.iter().fold(0f32, |a, x| a.max(x.abs())).max(0.01);
        let rms = self.0.chunks(50 * MS).map(|chunk| {
            (chunk.iter().map(|x| x * x).sum::<f32>() / chunk.len() as f32).sqrt()
        }).fold(0.001_f32, f32::max);
        let scale = (peak / high).min(0.052 / rms);
        self.0.into_iter().map(|x| (x * scale * 32767.) as i16).collect()
    }

    // A lightly doubled string with a quiet lower resonance.
    fn lute(&mut self, at: usize, hz: f32, gain: f32) {
        self.harp(at, hz, gain);
        self.tone(at + 5, hz * 0.998, gain * 0.28, 8., 104.);
        self.tone(at, hz * 0.5, gain * 0.20, 9., 76.);
    }
    fn pouch(&mut self, at: usize, gain: f32) {
        self.texture(at, 145, gain * 0.46, true);
        self.wood(at + 16, 174., gain * 0.32);
        self.tone(at + 12, 122., gain * 0.45, 6., 36.);
    }
}

// A common D pentatonic palette keeps rapid check/uncheck pairs consonant.
pub(super) fn render(cue: Cue) -> Vec<i16> {
    use Cue::*;
    let (duration, peak) = match cue {
        Step => (220, 0.118),
        Task => (540, 0.155),
        Undo => (365, 0.105),
        Reminder => (1160, 0.155),
        Goal => (1240, 0.18),
        Achievement => (1480, 0.19),
        Income => (480, 0.145),
        Expense => (405, 0.132),
        Transfer => (535, 0.14),
        Reconcile => (795, 0.155),
    };
    let mut m = Mix::new(duration);
    match cue {
        Step => {
            m.wood(0, 293.66, 0.26);
            m.lute(4, 440., 0.85);
        }
        Task => {
            m.lute(0, 440., 0.78);
            m.lute(82, 587.33, 0.90);
            m.bell(90, 880., 0.24);
        }
        Undo => {
            m.lute(0, 440., 0.62);
            m.lute(73, 293.66, 0.69);
        }
        Reminder => {
            m.tone(0, 293.66, 0.21, 42., 250.);
            m.bell(0, 587.33, 0.77);
            m.bell(340, 440., 0.81);
            m.tone(355, 660., 0.12, 58., 190.);
        }
        Goal => {
            for (at, hz) in [(0, 293.66), (110, 369.99), (220, 440.), (365, 587.33)] {
                m.lute(at, hz, 0.70);
            }
            m.shimmer(315, 293.66, 0.37);
            m.bell(372, 880., 0.35);
        }
        Achievement => {
            for (at, hz) in [(0, 220.), (72, 293.66), (144, 440.), (216, 587.33),
                             (288, 739.99), (390, 880.), (560, 1174.66)] {
                m.harp(at, hz, 0.72);
            }
            m.shimmer(155, 220., 0.33);
            m.shimmer(445, 293.66, 0.46);
            m.bell(550, 1174.66, 0.58);
        }
        Income => {
            m.pouch(0, 0.62);
            m.coin(32, 1174.66, 0.68, 0.92);
            m.coin(98, 1479.98, 0.54, 0.85);
            m.coin(172, 1760., 0.43, 1.12);
        }
        Expense => {
            m.coin(0, 1318.51, 0.58, 0.7);
            m.coin(59, 880., 0.53, 0.59);
            m.pouch(108, 0.93);
        }
        Transfer => {
            m.coin(0, 1174.66, 0.60, 0.76);
            m.texture(42, 148, 0.28, true);
            m.pouch(153, 0.51);
            m.coin(201, 1174.66, 0.64, 0.86);
        }
        Reconcile => {
            m.pouch(0, 0.43);
            m.coin(28, 1174.66, 0.52, 0.75);
            m.lute(122, 440., 0.56);
            m.bell(224, 587.33, 0.71);
        }
    }
    if matches!(cue, Task | Goal | Achievement | Reminder | Reconcile) { m.room(); }
    m.finish(peak)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_endings_and_headroom_for_rapid_actions() {
        for cue in super::super::ALL {
            let samples = render(cue);
            assert_eq!(samples.last(), Some(&0));
            assert!(samples.len() <= 1500 * MS);
            assert!(samples.iter().all(|x| x.unsigned_abs() < 6554));
            let loudest = samples.chunks(50 * MS).map(|chunk| {
                (chunk.iter().map(|&x| f32::from(x).powi(2)).sum::<f32>()
                    / chunk.len() as f32).sqrt()
            }).fold(0_f32, f32::max);
            assert!((300.0..=1710.0).contains(&loudest), "{cue:?} {loudest}");
        }
        let mut mix = vec![0_i32; RATE];
        for (i, cue) in [Cue::Step, Cue::Task, Cue::Undo, Cue::Task].into_iter().enumerate() {
            for (out, sample) in mix[i * 55 * MS..].iter_mut().zip(render(cue)) {
                *out += i32::from(sample);
            }
        }
        assert!(mix.iter().all(|v| v.abs() < 32767));
    }
}
