use super::*;
// Names, control legends and enamel colors. Slots 7 and 8 are signal-chain anchors.
pub const NAMES: [&str; 33] = [
    "Gate",
    "Compressor",
    "Overdrive",
    "Fuzz",
    "Chorus",
    "Delay",
    "Room",
    "Amp",
    "Cab",
    "Clean Boost",
    "Treble Boost",
    "Green Drive",
    "Hard Clip",
    "Metal Edge",
    "Octave Fuzz",
    "Tape Heat",
    "Auto Wah",
    "Wah",
    "Phaser",
    "Flanger",
    "Tremolo",
    "Vibrato",
    "Rotary",
    "Auto Pan",
    "Slapback",
    "Tape Echo",
    "Ping Pong",
    "Spring",
    "Plate",
    "Bit Crush",
    "Ring Mod",
    "Tilt EQ",
    "Pitch Lift",
];
pub const LABELS: [[&str; 2]; 33] = [
    ["Floor", "Release"],
    ["Squash", "Makeup"],
    ["Drive", "Tone"],
    ["Fuzz", "Tone"],
    ["Rate", "Depth"],
    ["Time", "Mix"],
    ["Decay", "Mix"],
    ["", ""],
    ["", ""],
    ["Gain", "Body"],
    ["Gain", "Cut"],
    ["Drive", "Tone"],
    ["Gain", "Filter"],
    ["Gain", "Scoop"],
    ["Octave", "Fuzz"],
    ["Heat", "Bias"],
    ["Sense", "Peak"],
    ["Sweep", "Peak"],
    ["Rate", "Depth"],
    ["Rate", "Depth"],
    ["Rate", "Depth"],
    ["Rate", "Depth"],
    ["Speed", "Depth"],
    ["Rate", "Width"],
    ["Time", "Mix"],
    ["Time", "Feedback"],
    ["Time", "Mix"],
    ["Decay", "Mix"],
    ["Decay", "Mix"],
    ["Bits", "Hold"],
    ["Pitch", "Mix"],
    ["Tilt", "Pivot"],
    ["Sweep", "Blend"],
];
pub const COLORS: [u32; 33] = [
    0x87919b, 0xe29d3f, 0x37804c, 0xcc5835, 0x368ac1, 0x7766ab, 0x30948c, 0xcab889, 0xa9a7a4,
    0xe4dbba, 0xb0834d, 0x52a73c, 0x56595c, 0x922431, 0xe37825, 0x985139, 0xe0b440, 0x517476,
    0xe47a30, 0x976ac8, 0x51957a, 0x4e77b7, 0x6570a0, 0x36abb4, 0x987653, 0x477765, 0xe8c794,
    0x459eba, 0x54677a, 0xe85285, 0xb34b50, 0x808689, 0xc52c3b,
];
pub const GROUPS: [&str; 33] = [
    "Dynamics",
    "Dynamics",
    "Drive",
    "Drive",
    "Modulation",
    "Delay",
    "Reverb",
    "",
    "",
    "Dynamics",
    "Dynamics",
    "Drive",
    "Drive",
    "Drive",
    "Drive",
    "Drive",
    "Filter",
    "Filter",
    "Modulation",
    "Modulation",
    "Modulation",
    "Modulation",
    "Modulation",
    "Modulation",
    "Delay",
    "Delay",
    "Delay",
    "Reverb",
    "Reverb",
    "Creative",
    "Creative",
    "Filter",
    "Pitch",
];
#[path = "pitch.rs"]
mod pitch;
pub struct Fx {
    shifter: Option<Box<pitch::Shifter>>,
    a: Filter,
    b: Filter,
    mix: Filter,
    phase: f32,
    z: [f32; 6],
    sv: Resonator,
    anti: [Resonator; 2],
    line: Line,
    prev: f32,
    counter: u32,
    hold: f32,
    dc: Filter,
}
impl Fx {
    pub fn new(id: usize) -> Self {
        Self {
            shifter: (id == 32).then(|| Box::new(pitch::Shifter::new())),
            a: Filter::default(),
            b: Filter::default(),
            mix: Filter::default(),
            phase: 0.,
            z: [0.; 6],
            sv: Resonator::default(),
            anti: Default::default(),
            line: Line::new(match id {
                19 | 21 | 22 => 1800,
                24 => 10000,
                25 | 26 => 48000,
                27 | 28 => 8000,
                _ => 1,
            }),
            prev: 0.,
            counter: 0,
            hold: 0.,
            dc: Filter::default(),
        }
    }
    pub fn tick(&mut self, id: usize, x: f32, a: f32, b: f32, on: bool, right: bool) -> f32 {
        let m = self.mix.lp(on as u8 as f32, 0.004);
        if let Some(shifter) = self.shifter.as_mut() {
            let wet = shifter.process(x, a);
            return x + (wet - x) * (m * b);
        }
        if m < 0.00001 {
            self.prev = x;
            return x;
        }
        let speed = match id {
            18 | 19 => 0.04 + 2.7 * a * a,
            20 | 21 | 23 => 0.25 + 11. * a * a,
            22 => 0.45 + 6.6 * a,
            30 => 24. + 1400. * a * a,
            _ => 0.,
        };
        self.phase = (self.phase + speed / 48000.).fract();
        let wave = if speed > 0. {
            (self.phase * std::f32::consts::TAU).sin()
        } else {
            0.
        };
        let side = if right { -1. } else { 1. };
        let wet = match id {
            9 => (x + self.a.lp(x, 0.045) * (b - 0.5)) * (1. + 3. * a),
            10 => (x - self.a.lp(x, 0.022 + 0.19 * b) * 0.92) * (1. + 5. * a),
            11..=15 => {
                let mut out = 0.;
                for step in 1..=4 {
                    let u = self.prev + (x - self.prev) * step as f32 * 0.25;
                    let mut v = match id {
                        11 => {
                            let h = u - self.a.lp(u, 0.023) * 0.91;
                            let c = sat(h * (1.9 + 29. * a * a));
                            0.12 * u + 0.54 * self.b.lp(c, 0.021 + 0.24 * b * b)
                        }
                        12 => {
                            let h = u - 0.65 * self.a.lp(u, 0.009);
                            self.b.lp(
                                (h * (2. + 48. * a * a)).clamp(-0.49, 0.53),
                                0.018 + 0.41 * (1. - b).powi(2),
                            )
                        }
                        13 => {
                            let h = u - self.a.lp(u, 0.013) * 0.84;
                            let c = sat(2.6 * sat(h * (2. + 48. * a * a)));
                            0.46 * (c - 0.92 * b * self.sv.band(c, 0.013, 1.14))
                        }
                        14 => {
                            let h = u * (1. - a) + u.abs() * a;
                            let q = h - self.a.lp(h, 0.002);
                            self.b.lp(sat(q * (3. + 58. * b * b)), 0.16) * 0.61
                        }
                        _ => {
                            let bias = (b - 0.5) * 0.92;
                            let c = sat(u * (1. + 6. * a) + bias) - sat(bias);
                            self.a.lp(c, 0.24) / (1. + 2.2 * a)
                        }
                    };
                    for (j, q) in [1.84776, 0.76537].iter().enumerate() {
                        v = self.anti[j].low(v, 0.303347, *q)
                    }
                    out = v;
                }
                self.prev = x;
                out - self.dc.lp(out, 0.003)
            }
            16 | 17 => {
                let env = self
                    .a
                    .lp(x.abs(), if x.abs() > self.a.0 { 0.019 } else { 0.00045 });
                let w = if id == 16 {
                    (env * (1. + 17. * a)).min(1.)
                } else {
                    a
                };
                let g = 0.018 + 0.173 * w * w;
                0.35 * x + (1.35 + 2. * b) * self.sv.band(x, g, 0.9 - 0.74 * b)
            }
            18 => {
                let g = 0.02 + 0.186 * (1. + wave).powi(2);
                let c = (g - 1.) / (g + 1.);
                let mut y = x;
                for z in &mut self.z {
                    let u = c * y + *z;
                    *z = y - c * u;
                    y = u
                }
                x * (1. - 0.5 * b) + y * b * 0.5
            }
            19 => {
                let y = self.line.read(16. + 105. * (1. + wave));
                self.line.push(x + y * 0.47 * b);
                (x + 0.79 * b * y) / (1. + 0.48 * b)
            }
            20 => x * (1. - b * (0.5 + 0.5 * wave)),
            21 => {
                self.line.push(x);
                self.line.read(248. + (146. - 92. * a) * b * wave)
            }
            22 => {
                self.line.push(x);
                let y = self.line.read(210. + 32. * b * wave * side);
                (0.42 * x + 0.58 * y) * (1. - 0.39 * b * wave * side)
            }
            23 => x * (1. - b * (0.5 + 0.5 * wave * side)),
            24 => {
                let y = self.line.read(1440. + 7200. * a);
                self.line.push(x);
                x + b * self.a.lp(y, 0.39)
            }
            25 => {
                self.phase = (self.phase + 0.64 / 48000.).fract();
                let y = self.a.lp(
                    self.line
                        .read(3900. + 26500. * a + 11. * (self.phase * 6.283185).sin()),
                    0.27,
                );
                self.line.push(sat(x + y * b * 0.87));
                x + y * (0.22 + 0.41 * b)
            }
            26 => {
                let t = 3600. + 17700. * a;
                let y = self.line.read(t * 2.);
                let z = self.line.read(t);
                self.line.push(x + y * 0.49);
                x + b * if right { y } else { z }
            }
            27 | 28 => {
                let spring = id == 27;
                let l = if spring {
                    [627., 1057., 1373., 1987.]
                } else {
                    [1361., 1879., 2297., 3163.]
                };
                let d = if right { 1.033 } else { 1. };
                let mut y = x * 0.42;
                for (i, t) in l.iter().enumerate() {
                    let v = self.line.read(t * d + i as f32 * 80.);
                    y += v * [0.34, -0.31, 0.28, 0.26][i];
                }
                let back = self.line.read(if spring { 2147. * d } else { 4021. * d });
                let mut fb = self.a.lp(back, if spring { 0.32 } else { 0.54 });
                for j in 0..5 {
                    let k = if spring { 0.72 - j as f32 * 0.15 } else { 0.54 };
                    let v = self.z[j] - k * fb;
                    self.z[j] = fb + v * k;
                    fb = v
                }
                self.line.push(y * 0.26 + x * 0.10 + fb * (0.22 + 0.43 * a));
                x + b * (back * 1.6 + y - x * 0.42)
            }
            29 => {
                if self.counter == 0 {
                    let bins = 2f32.powi(3 + (a * 11.) as i32);
                    self.hold = (x * bins).round() / bins;
                    self.counter = (b * 34.) as u32
                } else {
                    self.counter -= 1
                }
                self.hold
            }
            30 => x * (1. - b + b * wave),
            31 => {
                let lo = self.a.lp(x, 0.022 + 0.29 * b * b);
                let tilt = (a - 0.5) * 1.6;
                lo * (1. - tilt) + (x - lo) * (1. + tilt)
            }
            _ => x,
        };
        x + (wet.clamp(-4., 4.) - x) * m
    }
}
