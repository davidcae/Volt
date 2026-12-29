use super::*;
// Rack-wide controls. Dry pickup and silent electronics are the defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Feel {
    pub pickup: u8,
    pub load: u16,
    pub cable: u16,
    pub tube: u8,
    pub pre: [u8; 2],
    pub iron: u8,
    pub sag: u8,
    pub breakup: u8,
    pub excursion: u8,
    pub spread: u8,
    pub timing: u8,
    pub hiss: u8,
    pub hum: u8,
    pub mains: u8,
    pub drift: u8,
    pub definition: u8,
}
impl Default for Feel {
    fn default() -> Self {
        Self {
            pickup: 0,
            load: 1000,
            cable: 470,
            tube: 0,
            pre: [0; 2],
            iron: 38,
            sag: 48,
            breakup: 35,
            excursion: 45,
            spread: 0,
            timing: 18,
            hiss: 0,
            hum: 0,
            mains: 50,
            drift: 0,
            definition: 62,
        }
    }
}
impl Feel {
    pub fn encode(self) -> String {
        let Self {
            pickup,
            load,
            cable,
            tube,
            pre: [v1, v2],
            iron,
            sag,
            breakup,
            excursion,
            spread,
            timing,
            hiss,
            hum,
            mains,
            drift,
            definition,
        } = self;
        format!(" R1 {pickup} {load} {cable} {tube} {iron} {sag} {breakup} {excursion} {spread} {timing} {hiss} {hum} {mains} {drift} {v1} {v2} {definition}")
    }
    pub fn read(mut it: std::str::SplitWhitespace) -> Option<Self> {
        if it.next()? != "R1" {
            return None;
        }
        let mut next = || it.next()?.parse::<u16>().ok();
        let pickup = next()?;
        let load = next()?;
        let cable = next()?;
        let tube = next()?;
        let mut percent = || next().filter(|v| *v <= 100).map(|v| v as u8);
        let f = Self {
            pickup: pickup as u8,
            load,
            cable,
            tube: tube as u8,
            iron: percent()?,
            sag: percent()?,
            breakup: percent()?,
            excursion: percent()?,
            spread: percent()?,
            timing: percent()?,
            hiss: percent()?,
            hum: percent()?,
            mains: percent()?,
            drift: percent()?,
            pre: [percent()?, percent()?],
            // R1 racks written before 0.15 retain their original voicing.
            definition: match it.next() {
                None => 0,
                Some(value) => value.parse::<u8>().ok().filter(|n| *n <= 100)?,
            },
        };
        (pickup <= 4
            && tube <= 4
            && f.pre.iter().all(|v| *v <= 3)
            && (47..=2200).contains(&load)
            && (100..=1200).contains(&cable)
            && (8..=34).contains(&f.timing)
            && matches!(f.mains, 50 | 60))
        .then_some(f)
    }
}
// Series winding resistance and inductance feeding the parallel cable and input.
#[derive(Default)]
struct Pickup {
    key: (u8, u16, u16),
    mode: Resonator,
    g: f32,
    q: f32,
    gain: f32,
    mix: Filter,
}
impl Pickup {
    fn tick(&mut self, x: f32, f: Feel) -> f32 {
        let key = (f.pickup, f.load, f.cable);
        if self.key != key {
            self.key = key;
            let (l, r, pot, level): (f32, f32, f32, f32) = match f.pickup {
                1 => (2.25, 5900., 250000., 0.87),
                2 => (4.6, 8100., 500000., 1.05),
                3 => (7.1, 14400., 500000., 1.26),
                4 => (5.4, 8800., 330000., 1.0),
                _ => (2.5, 6500., 250000., 1.),
            };
            let c = (f.cable as f32 + 110.) * 1e-12;
            let conductance = 1. / pot + 0.001 / f.load as f32;
            let dc = 1. + r * conductance;
            let w = (dc / (l * c)).sqrt();
            self.g = (w / 96000.).tan();
            self.q = ((r / l + conductance / c) / w).max(0.39);
            self.gain = level / dc;
        }
        let mix = self.mix.lp(if f.pickup == 0 { 0. } else { 1. }, 0.004);
        if mix == 0. {
            return x;
        }
        let v = self.mode.low(x, self.g, self.q) * self.gain;
        x + mix * (v - x)
    }
}
pub(super) struct Front {
    pickup: Pickup,
    seed: u32,
    phase: f32,
    noise: Filter,
    hum: Filter,
    history: Line,
    amt: Filter,
    delay: f32,
    speed: Filter,
    goal: f32,
    count: u32,
    shade: Filter,
}
impl Front {
    pub fn new(f: Feel) -> Self {
        Self {
            pickup: Pickup::default(),
            seed: 0x917281,
            phase: 0.,
            noise: Filter::default(),
            hum: Filter::default(),
            history: Line::new(2048),
            amt: Filter(0.),
            delay: f.timing as f32 * 48.,
            speed: Filter::default(),
            goal: 0.,
            count: 0,
            shade: Filter::default(),
        }
    }
    fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        self.seed as i32 as f32 / 2147483648.
    }
    pub fn tick(&mut self, x: f32, f: Feel) -> [f32; 2] {
        let mut v = self.pickup.tick(x, f);
        let h = self.hum.lp(f.hum as f32 * 0.01, 0.002);
        let n = self.noise.lp(f.hiss as f32 * 0.01, 0.002);
        if n > 0. {
            v += self.rand() * n * n * 0.0007;
        }
        if h > 0. {
            self.phase = (self.phase + f.mains as f32 / 48000.).fract();
            let p = self.phase * std::f32::consts::TAU;
            v += h * h * 0.001 * (p.sin() + 0.26 * (2. * p).sin() + 0.12 * (3. * p).sin());
        }
        // A second take feeds the right amp BEFORE distortion. Slow random tape-speed
        // movement avoids a stationary comb without adding delay to the left attack.
        self.history.push(v);
        if self.count == 0 {
            self.goal = self.rand() * 95.;
            self.count = 7800 + (self.seed % 9800);
        }
        self.count -= 1;
        let target = f.timing as f32 * 48. + self.goal;
        self.delay += self.speed.lp(
            ((target - self.delay) * 0.00026).clamp(-0.006, 0.006),
            0.001,
        );
        let mix = self.amt.lp(f.spread as f32 * 0.01, 0.0015);
        if mix == 0. {
            return [v, v];
        }
        let tap = self.history.read(self.delay.clamp(2., 1999.));
        let other = tap * 0.83 + self.shade.lp(tap, 0.24) * 0.14;
        [v, v + mix * (other - v)]
    }
}
#[derive(Default)]
pub(super) struct Circuit {
    cathode: [Filter; 2],
    low: Filter,
    supply: Filter,
    flux: Filter,
    eddy: Filter,
    cone: Resonator,
    cone2: Resonator,
}
impl Circuit {
    // Operating-point approximation for each optional triode socket.
    // Charge builds quickly on positive grid peaks and bleeds off more slowly.
    pub fn triode(&mut self, stage: usize, kind: u8, input: f32) -> f32 {
        if kind == 0 {
            return input;
        }
        let (mu, bias, limit, release) = match kind {
            1 => (1.23, 0.19, 1.26, 0.00029),
            2 => (0.87, 0.12, 1.48, 0.00042),
            _ => (0.54, 0.065, 1.82, 0.00061),
        };
        let v = input * mu / limit;
        let grid = (v - 0.64).clamp(0., 2.);
        let cathode = &mut self.cathode[stage];
        let offset = bias - 0.18 * cathode.lp(grid, if grid > cathode.0 { 0.003 } else { release });
        (sat(v + offset) - sat(offset)) * limit
    }

    pub fn droop(&mut self, y: f32, base: f32, f: Feel) -> f32 {
        let low = self.low.lp(y, 0.023);
        let draw = low.abs() * 1.7 + (y - low).abs() * 0.72;
        let v = self.supply.lp(
            draw,
            if draw > self.supply.0 {
                0.003
            } else {
                0.000135
            },
        );
        (0.32 * base + 0.68 * v) * f.sag as f32 * 0.021
    }
    pub fn iron(&mut self, y: f32, f: Feel) -> f32 {
        let amount = f.iron as f32 * 0.01;
        let flux = self.flux.lp(y, 0.012);
        let rounded = sat(flux * 3.) / 3.;
        let v = y + amount * 0.75 * (rounded - flux);
        v - amount * 0.32 * (v - self.eddy.lp(v, 0.69))
    }
    pub fn speaker(&mut self, y: f32, travel: f32, f: Feel) -> f32 {
        let depth = f.breakup as f32 * 0.01;
        let flex = (travel * 1.6 + y.abs() * 0.27).min(1.);
        let edge = self.cone.band(y, 0.181 + 0.008 * flex * depth, 0.31);
        let rim = self.cone2.band(y, 0.297 - 0.01 * flex * depth, 0.26);
        y + depth * (0.39 * edge - 0.26 * rim + flex * 0.26 * (sat(3. * edge) - edge))
    }
}
// Gain, bias contribution, screen supply sensitivity, output drive.
pub(super) fn valve(t: u8) -> (f32, f32, f32, f32) {
    match t {
        1 => (1.16, 0.045, 1.14, 0.91),
        2 => (0.92, -0.018, 0.77, 1.07),
        3 => (1.38, 0.092, 1.34, 0.8),
        4 => (0.81, -0.035, 0.52, 1.12),
        _ => (1., 0., 1., 1.),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn impedance_response() {
        fn response(hz: f32, coil: u8, load: u16, pf: u16) -> f32 {
            let mut p = Pickup::default();
            let f = Feel {
                pickup: coil,
                load,
                cable: pf,
                ..Default::default()
            };
            let mut sum = 0.;
            for i in 0..9600 {
                let x = (i as f32 * std::f32::consts::TAU * hz / 48000.).sin();
                let y = p.tick(x, f);
                if i >= 4800 {
                    sum += y * y;
                }
            }
            (sum / 2400.).sqrt()
        }
        for coil in 1..=4 {
            let a = response(3500., coil, 1000, 470);
            let b = response(3500., coil, 47, 470);
            let c = response(3500., coil, 1000, 1200);
            println!("coil {coil} 3.5 kHz: {a} {b} {c}");
            assert!(a > b && (a - c).abs() > 0.05);
        }
    }
    #[test]
    fn response() {
        let mut output = Vec::new();
        for (i, preset_id) in [6, 6, 6, 1, 1, 1, 23, 23, 23].into_iter().enumerate() {
            let mut r = Rack::new(preset(preset_id));
            r.feel = match i {
                1 => Feel {
                    pickup: 1,
                    ..Default::default()
                },
                2 => Feel {
                    pickup: 2,
                    ..Default::default()
                },
                4 => Feel {
                    tube: 1,
                    pre: [1, 2],
                    iron: 74,
                    sag: 78,
                    breakup: 64,
                    excursion: 65,
                    drift: 44,
                    ..Default::default()
                },
                5 => Feel {
                    tube: 4,
                    iron: 17,
                    sag: 18,
                    breakup: 18,
                    ..Default::default()
                },
                7 => Feel {
                    spread: 95,
                    ..Default::default()
                },
                8 => Feel {
                    spread: 95,
                    drift: 58,
                    pickup: 2,
                    tube: 2,
                    iron: 21,
                    sag: 24,
                    ..Default::default()
                },
                _ => Feel::default(),
            };
            let mut m = Mixer::new(r, Default::default());
            let mut diff = 0.;
            let mut energy = 0.;
            for n in 0..96000 {
                let x = m.test_signal();
                let y = m.tick(x, &r);
                diff += (y[0] - y[1]).abs();
                let fade = (n.min(95999 - n) as f32 / 960.).min(1.);
                for s in y {
                    assert!(s.is_finite() && s.abs() <= 0.881);
                    energy += s * s;
                    output.extend(((s * fade * 32767.) as i16).to_le_bytes());
                }
            }
            assert!(energy > 0.1);
            if i >= 7 {
                assert!(diff > 200.);
            }
            println!("demo {i} energy {energy}, stereo {diff}");
        }
        if let Ok(path) = std::env::var("VOLT_FEEL") {
            std::fs::write(path, output).unwrap();
        }
    }
    #[test]
    fn silence_and_sag() {
        let mut c = Circuit::default();
        let mut front = Front::new(Feel::default());
        let mut d = Circuit::default();
        let mut bass = 0.;
        let mut treble = 0.;
        let f = Feel::default();
        for i in 0..24000 {
            assert_eq!(front.tick(0., f), [0.; 2]);
            let phase = i as f32 * std::f32::consts::TAU / 48000.;
            bass = c.droop((phase * 80.).sin(), 0.5, f);
            treble = d.droop((phase * 3000.).sin(), 0.5, f);
        }
        assert!(bass > treble);
        for mains in [50, 60] {
            let mut energy = 0.;
            for _ in 0..4800 {
                energy += front.tick(
                    0.,
                    Feel {
                        mains,
                        hum: 65,
                        hiss: 36,
                        ..f
                    },
                )[0]
                .abs();
            }
            assert!(energy > 0.1);
        }
    }
}

#[test]
fn sockets() {
    for stage in 0..2 {
        let mut c = Circuit::default();
        let levels = [1, 2, 3].map(|kind| c.triode(stage, kind, 0.34));
        assert!(levels[0] > levels[1] && levels[1] > levels[2]);
        assert_eq!(c.triode(stage, 0, 0.34), 0.34);
    }
}
