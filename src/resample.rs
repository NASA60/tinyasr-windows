//! Streaming sample-rate conversion to the 16 kHz mono the engine hears: a windowed-sinc polyphase filter.

pub const OUT_RATE: u32 = 16_000;

pub struct Resampler {
    phases: Vec<Vec<f32>>, // filter taps per output phase
    l: u64,                // out = in * l / m
    m: u64,
    half: usize,
    buf: Vec<f32>, // input kept: buf[0] is input sample `base`
    base: i64,
    n_in: u64,
    n_out: u64,
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

impl Resampler {
    /// None when no conversion is needed.
    pub fn new(from: u32) -> Option<Resampler> {
        if from == OUT_RATE || from == 0 {
            return None;
        }
        let g = gcd(from as u64, OUT_RATE as u64);
        let (l, m) = (OUT_RATE as u64 / g, from as u64 / g);
        // pass band up to 95% of the lower Nyquist rate; 20 zero crossings on each side
        let cut = 0.95 * (OUT_RATE as f64 / from as f64).min(1.0);
        let half = (20.0 / cut).ceil() as usize;
        let mut phases = Vec::with_capacity(l as usize);
        for p in 0..l {
            let frac = p as f64 / l as f64;
            let mut taps: Vec<f64> = (0..2 * half)
                .map(|k| {
                    let t = k as f64 - (half as f64 - 1.0) - frac;
                    let x = std::f64::consts::PI * t * cut;
                    let sinc = if x.abs() < 1e-9 { 1.0 } else { x.sin() / x };
                    let w = (t / half as f64).clamp(-1.0, 1.0);
                    let win = 0.42 + 0.5 * (std::f64::consts::PI * w).cos() + 0.08 * (2.0 * std::f64::consts::PI * w).cos();
                    sinc * win
                })
                .collect();
            let sum: f64 = taps.iter().sum();
            taps.iter_mut().for_each(|t| *t /= sum);
            phases.push(taps.into_iter().map(|t| t as f32).collect());
        }
        Some(Resampler { phases, l, m, half, buf: vec![0.0; half], base: -(half as i64), n_in: 0, n_out: 0 })
    }

    pub fn push(&mut self, x: &[f32], out: &mut Vec<f32>) {
        self.n_in += x.len() as u64;
        self.buf.extend_from_slice(x);
        self.run(out, u64::MAX);
    }

    /// End of input: the last samples still inside the filter.
    pub fn finish(&mut self, out: &mut Vec<f32>) {
        let total = (self.n_in * self.l).div_ceil(self.m);
        self.buf.extend(std::iter::repeat_n(0.0, 2 * self.half + 2));
        self.run(out, total);
    }

    fn run(&mut self, out: &mut Vec<f32>, limit: u64) {
        while self.n_out < limit {
            let pos = self.n_out * self.m;
            let first = (pos / self.l) as i64 - (self.half as i64 - 1) - self.base;
            let taps = &self.phases[(pos % self.l) as usize];
            debug_assert!(first >= 0);
            let first = first as usize;
            let Some(x) = self.buf.get(first..first + taps.len()) else { break };
            out.push(x.iter().zip(taps).map(|(a, b)| a * b).sum());
            self.n_out += 1;
        }
        let next = ((self.n_out * self.m / self.l) as i64 - (self.half as i64 - 1) - self.base).max(0) as usize;
        if next > 65_536 {
            self.buf.drain(..next.min(self.buf.len()));
            self.base += next as i64;
        }
    }
}

/// Interleaved audio to mono.
pub fn downmix(x: &[f32], channels: usize, out: &mut Vec<f32>) {
    match channels {
        0 => {}
        1 => out.extend_from_slice(x),
        n => out.extend(x.chunks_exact(n).map(|f| f.iter().sum::<f32>() / n as f32)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(rate: u32, hz: f64, secs: f64) -> Vec<f32> {
        (0..(rate as f64 * secs) as usize).map(|i| (0.5 * (2.0 * std::f64::consts::PI * hz * i as f64 / rate as f64).sin()) as f32).collect()
    }

    fn convert(rate: u32, x: &[f32], chunk: usize) -> Vec<f32> {
        let mut r = Resampler::new(rate).unwrap();
        let mut out = Vec::new();
        x.chunks(chunk).for_each(|c| r.push(c, &mut out));
        r.finish(&mut out);
        out
    }

    #[test]
    fn keeps_speech_tones_in_place() {
        for rate in [8_000, 11_025, 22_050, 32_000, 44_100, 48_000, 96_000] {
            let out = convert(rate, &tone(rate, 1000.0, 2.0), 777);
            let want = tone(OUT_RATE, 1000.0, 2.0);
            assert!((out.len() as i64 - want.len() as i64).abs() <= 1, "{rate}: {} samples", out.len());
            let err = out.iter().zip(&want).skip(800).take(30_000).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
            assert!(err < 0.002, "{rate}: error {err}");
        }
    }

    #[test]
    fn removes_what_would_alias() {
        for rate in [44_100, 48_000] {
            let out = convert(rate, &tone(rate, 11_000.0, 1.0), 4096);
            let peak = out[800..15_000].iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(peak < 0.001, "{rate}: {peak}");
        }
    }

    #[test]
    fn chunk_size_does_not_matter() {
        let x = tone(44_100, 440.0, 3.0);
        assert_eq!(convert(44_100, &x, 1), convert(44_100, &x, x.len()));
    }
}
