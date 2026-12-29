// Variable-rate playback with waveform-aligned overlapping grains at 48 kHz.
// Only the pitch pedal allocates this history, at engine construction.
use super::Resonator;
const MASK: usize = 2047;
const FADE: usize = 192;
pub(super) struct Shifter {
    buf: [f32; 2048],
    pos: usize,
    delay: f32,
    jump: f32,
    fade: usize,
    aa: [Resonator; 2],
    filtered: f32,
}
impl Shifter {
    pub fn new() -> Self {
        Self {
            buf: [0.; 2048],
            pos: 0,
            delay: 240.,
            jump: 0.,
            fade: 0,
            aa: Default::default(),
            filtered: 0.,
        }
    }
    #[inline]
    fn tap(&self, d: usize) -> f32 {
        self.buf[self.pos.wrapping_sub(d) & MASK]
    }
    fn read(&self, d: f32) -> f32 {
        let n = d as usize;
        let x = self.tap(n);
        x + d.fract() * (self.tap(n + 1) - x)
    }
    // Search a bounded set of offsets for the best match to the recent waveform.
    // The second pass resolves the best lag to one sample.
    fn offset(&self, down: bool) -> f32 {
        let base = self.delay as usize;
        let score = |lag: usize| {
            let other = if down { base - lag } else { base + lag };
            let mut err = 0.;
            let mut energy = 1e-12;
            for k in (0..192).step_by(6) {
                let x = self.tap(base + k);
                let y = self.tap(other + k);
                err += (x - y) * (x - y);
                energy += x * x + y * y;
            }
            err / energy
        };
        let mut best = 320;
        let mut low = f32::MAX;
        for lag in (320..=1000).step_by(8) {
            let e = score(lag);
            if e < low {
                low = e;
                best = lag
            }
        }
        for lag in best - 7..=best + 7 {
            let e = score(lag);
            if e < low {
                low = e;
                best = lag
            }
        }
        if down {
            -(best as f32)
        } else {
            best as f32
        }
    }
    pub fn process(&mut self, x: f32, a: f32) -> f32 {
        let bend = (2. * a - 1.).clamp(-1., 1.);
        let step = 1. - bend.exp2();
        // Suppress foldback on upward bends without darkening octave-down bass.
        let mut low = x;
        for (f, q) in self.aa.iter_mut().zip([0.765367, 1.847759]) {
            low = f.low(low, 0.73, q);
        }
        self.filtered += 0.012 * ((bend * 5.).clamp(0., 1.) - self.filtered);
        self.pos = (self.pos + 1) & MASK;
        self.buf[self.pos] = x + (low - x) * self.filtered;
        if self.fade == 0
            && ((step > 0. && self.delay >= 1040.) || (step < 0. && self.delay <= 240.))
        {
            self.delay = self.delay.max(220.);
            self.jump = self.offset(step > 0.);
            self.fade = FADE;
        }
        let mut y = self.read(self.delay);
        if self.fade > 0 {
            let t = 1. - self.fade as f32 / FADE as f32;
            y += (self.read(self.delay + self.jump) - y) * t * t * (3. - 2. * t);
            self.fade -= 1;
            if self.fade == 0 {
                self.delay += self.jump;
            }
        }
        self.delay = (self.delay + step).clamp(1., 1400.);
        let amount = (bend.abs() * 40.).min(1.);
        x + amount * (y - x)
    }
}
#[test]
fn check_octaves() {
    for (hz, control, ratio) in [
        (82.407, 0., 0.5),
        (110., 0., 0.5),
        (196., 1., 2.),
        (110., 0.75, 2f32.sqrt()),
    ] {
        let mut s = Shifter::new();
        let mut re = 0.;
        let mut im = 0.;
        let mut power = 0.;
        let mut crossings = 0;
        let mut last = 0.;
        for n in 0..120000 {
            let p = n as f32 * std::f32::consts::TAU * hz / 48000.;
            let y = s.process(p.sin(), control);
            if n >= 24000 {
                if last < 0. && y >= 0. {
                    crossings += 1
                }
                re += y * (p * ratio).cos();
                im += y * (p * ratio).sin();
                power += y * y;
            }
            last = y;
        }
        let purity = 2. * (re * re + im * im) / (96000. * power);
        println!(
            "{hz} Hz -> {} Hz, energy at target {purity}",
            crossings as f32 / 2.
        );
        assert!((crossings as f32 / 2. - hz * ratio).abs() < 0.6 && purity > 0.90);
    }
}
