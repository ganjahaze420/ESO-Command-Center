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
            self.tone(start, hz * ratio, g * gain, 5., decay)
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
        self.texture(start, 9, g * 0.66, false);
        for (ratio, gain, decay) in [
            (1., 0.57, 65.),
            (1.023, 0.28, 44.),
            (1.617, 0.49, 37.),
            (2.44, 0.21, 21.),
            (314.0 / 100.0, 0.08, 12.),
        ] {
            self.tone(start, hz * ratio, g * gain, 0.45, decay * damp)
        }
    }
    fn harp(&mut self, start: usize, hz: f32, g: f32) {
        self.texture(start, 11, g * 0.22, true);
        for i in 1..=5 {
            let h = i as f32;
            self.tone(
                start,
                hz * h * (1. + 0.0001 * h * h),
                g / h.powf(1.5),
                2.,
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
                self.0[i] += self.0[i - d] * 0.115;
            }
        }
    }
    fn finish(mut self, peak: f32) -> Vec<i16> {
        for (i, x) in self.0.iter_mut().rev().take(14 * MS).enumerate() {
            *x *= i as f32 / (14 * MS) as f32
        }
        let high = self.0.iter().fold(0f32, |a, x| a.max(x.abs())).max(0.01);
        self.0
            .into_iter()
            .map(|x| (x / high * peak * 32767.) as i16)
            .collect()
    }
}
pub(super) fn render(cue: Cue) -> Vec<i16> {
    use Cue::*;
    match cue {
        Reminder => {
            let mut m = Mix::new(1050);
            m.bell(0, 523.25, 0.8);
            m.bell(300, 659.25, 0.8);
            m.room();
            m.finish(0.15)
        }
        Task => {
            let mut m = Mix::new(865);
            m.bell(0, 783.99, 1.);
            m.room();
            m.finish(0.16)
        }
        Step => {
            let mut m = Mix::new(125);
            m.wood(0, 568., 1.);
            m.finish(0.185)
        }
        Undo => {
            let mut m = Mix::new(315);
            m.texture(0, 16, 0.22, true);
            // Integrate a rapidly falling pitch for a damped string release.
            m.layer(0, 310, |t| {
                let phase = TAU * (219.99 * t + 13.5 * (1. - (-19. * t).exp()));
                (phase.sin() + 0.35 * (2. * phase).sin() + 0.11 * (3. * phase).sin())
                    * (t * 700.).min(1.)
                    * (-18. * t).exp()
            });
            m.finish(0.16)
        }
        Goal => {
            let mut m = Mix::new(1480);
            // A short horn call rising into a D major chord with a struck bell.
            for (start, hz, body) in [
                (0, 220., 128.),
                (135, 293.66, 147.),
                (285, 369.99, 164.),
                (445, 440., 308.),
                (445, 293.66, 288.),
                (445, 369.99, 299.),
                (445, 146.83, 236.),
            ] {
                for (h, g) in [
                    (1.0_f32, 0.64),
                    (2., 0.53),
                    (3., 0.28),
                    (4., 0.12),
                    (5., 0.066),
                ] {
                    m.tone(start, hz * h, g, 35., body / h.sqrt());
                    m.tone(start + 9, hz * h * 1.004, g * 0.46, 61., body / h.sqrt());
                }
            }
            m.bell(450, 1174.66, 1.35);
            m.room();
            m.finish(0.235)
        }
        Achievement => {
            let mut m = Mix::new(1570);
            for (i, hz) in [329.63, 493.88, 659.25, 830.61, 987.77, 1318.51, 1661.22]
                .into_iter()
                .enumerate()
            {
                m.harp(i * 69, hz, 1. - i as f32 * 0.056)
            }
            m.shimmer(141, 659.25, 0.35);
            m.bell(440, 1975.53, 0.45);
            m.bell(625, 2637., 0.21);
            m.room();
            m.finish(0.196)
        }
        Income => {
            let mut m = Mix::new(690);
            m.texture(0, 572, 0.3, true);
            for (i, (start, hz)) in [
                (12, 2350.),
                (125, 2876.),
                (212, 2148.),
                (289, 3145.),
                (351, 2520.),
                (399, 2041.),
            ]
            .into_iter()
            .enumerate()
            {
                let g = 1. - 0.086 * i as f32;
                m.coin(start, hz, g, 0.85);
                m.coin(start + 26, hz * 0.883, g * 0.31, 0.41);
                m.wood(start + 5, 185. + i as f32 * 6., 0.29);
            }
            m.wood(468, 143., 0.45);
            m.texture(383, 223, 0.44, true);
            m.finish(0.195)
        }
        Expense => {
            let mut m = Mix::new(570);
            m.wood(0, 262., 0.84);
            m.coin(5, 1680., 0.52, 0.48);
            m.texture(9, 431, 0.94, true);
            m.texture(52, 291, 0.19, false);
            for (i, start) in [26, 55, 96, 131, 183, 251, 326, 410]
                .into_iter()
                .enumerate()
            {
                m.wood(start, 341. - i as f32 * 19., 0.13);
                m.coin(start, 2025. - i as f32 * 85., 0.135, 0.29)
            }
            m.wood(419, 179., 0.64);
            m.coin(424, 1440., 0.39, 0.38);
            m.finish(0.198)
        }
        Transfer => {
            let mut m = Mix::new(538);
            m.coin(0, 1820., 1., 0.77);
            m.coin(207, 2540., 0.94, 1.14);
            m.finish(0.169)
        }
        Reconcile => {
            let mut m = Mix::new(1140);
            m.coin(0, 2264., 1., 1.);
            m.shimmer(164, 587.33, 0.62);
            m.shimmer(284, 880., 0.46);
            m.room();
            m.finish(0.17)
        }
    }
}
