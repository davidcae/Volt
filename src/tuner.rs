// YIN cumulative mean normalized difference at 8 kHz, evaluated every 48 ms.
pub struct Tracker {
    data: [f32; 1280],
    n: usize,
    phase: usize,
    lp: [f32; 3],
}
impl Tracker {
    pub fn new() -> Self {
        Self {
            data: [0.; 1280],
            n: 0,
            phase: 0,
            lp: [0.; 3],
        }
    }
    pub fn push(&mut self, mut x: f32) -> Option<f32> {
        for f in &mut self.lp {
            *f += 0.30 * (x - *f);
            x = *f
        }
        self.phase = (self.phase + 1) % 6;
        if self.phase != 0 {
            return None;
        }
        self.data[self.n] = x;
        self.n += 1;
        if self.n < 1280 {
            return None;
        }
        let f = estimate(&self.data);
        self.data.copy_within(384.., 0);
        self.n -= 384;
        Some(f)
    }
}
fn estimate(x: &[f32; 1280]) -> f32 {
    if x[896..].iter().map(|v| v * v).sum::<f32>() < 0.00006 {
        return 0.;
    }
    let mut d = [1f32; 266];
    let mut sum = 0.;
    for lag in 1..266 {
        let mut e = [0f32; 8];
        for (a, b) in x[..1008].chunks_exact(8).zip(x[lag..].chunks_exact(8)) {
            for i in 0..8 {
                e[i] += (a[i] - b[i]).powi(2)
            }
        }
        let val = e.iter().sum::<f32>();
        sum += val;
        if sum < 1e-12 {
            continue;
        }
        d[lag] = val * lag as f32 / sum;
        if lag >= 9 && d[lag - 1] < 0.15 && d[lag - 1] <= d[lag - 2] && d[lag - 1] < d[lag] {
            let (a, b, c) = (d[lag - 2], d[lag - 1], d[lag]);
            let offset = (0.5 * (a - c) / (a - 2. * b + c)).clamp(-0.5, 0.5);
            let period = lag as f32 - 1. + offset;
            // Refine over several cycles using unnormalized differences to avoid YIN interpolation bias.
            let cycles = (230. / period).floor().clamp(1., 8.);
            let target = (cycles * period).round() as usize;
            let diff = |n: usize| {
                x[..1008]
                    .iter()
                    .zip(&x[n..])
                    .map(|(a, b)| (a - b).powi(2))
                    .sum::<f32>()
            };
            let mut best = target;
            let mut error = diff(target);
            for n in target - 2..=target + 2 {
                let e = diff(n);
                if e < error {
                    best = n;
                    error = e;
                }
            }
            let (l, r) = (diff(best - 1), diff(best + 1));
            let fine = (0.5 * (l - r) / (l + r - 2. * error).max(1e-14)).clamp(-0.5, 0.5);
            return 8000. * cycles / (best as f32 + fine);
        }
    }
    0.
}
pub fn note(hz: f32, reference: f32) -> (String, f32) {
    let midi = 69. + 12. * (hz / reference).log2();
    let key = midi.round() as i32;
    let name = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ][key.rem_euclid(12) as usize];
    (
        format!("{name}{}", key.div_euclid(12) - 1),
        (midi - key as f32) * 100.,
    )
}
#[test]
fn tuning() {
    for hz in [
        30.87f32, 41.20, 55., 61.735, 65.406, 73.416, 82.407, 110., 146.83, 196., 246.94, 329.63,
        440., 466.16, 659.25,
    ] {
        let mut t = Tracker::new();
        let mut result = 0.;
        for i in 0..14400 {
            let a = std::f32::consts::TAU * hz * i as f32 / 48000.;
            if let Some(f) =
                t.push(0.13 * a.sin() + 0.055 * (2. * a).sin() + 0.031 * (3. * a).sin())
            {
                result = f
            }
        }
        let error = 1200. * (result / hz).log2();
        println!("{hz} Hz {error:.2} cents");
        assert!(error.abs() < 1.);
    }
    assert_eq!(estimate(&[0.; 1280]), 0.);
    assert_eq!(note(440., 440.), ("A4".to_owned(), 0.));
    assert_eq!(note(82.407, 440.).0, "E2");
    assert!(note(438., 440.).1 < 0. && note(442., 440.).1 > 0.);
}
