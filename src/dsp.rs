#[path = "feel.rs"]
pub mod feel;
use feel::Feel;
#[path = "stomps.rs"]
pub mod stomps;
pub fn is_pedal(id: usize) -> bool {
    id != 7 && id != 8
}
pub const ORDER: [usize; 9] = [0, 1, 2, 3, 7, 8, 4, 5, 6];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rig {
    pub order: [usize; 9],
    pub extra: [bool; 24],
    pub controls: [[f32; 2]; 24],
    pub level: f32,
    pub pan: f32,
    pub enabled: bool,
    pub cab_on: bool,
    pub amp_on: bool,
    pub distance: f32,
    pub mic: usize,
    pub neural: bool,
    pub mic_b: usize,
    pub blend: f32,
    pub edge_b: f32,
    pub distance_b: f32,
    pub invert_b: bool,
    pub hp: f32,
    pub lp: f32,
    pub a: usize,
    pub c: usize,
    pub on: [bool; 7],
    pub k: [f32; 25],
    pub bypass: bool,
}
pub const AMPS: [&str; 40] = [
    "Pacific 65",
    "Copper 30",
    "Regent 80",
    "Foundry 100",
    "Texas RG",
    "Sunset Plexi",
    "Dual Rect",
    "Red 51",
    "Haze Glass",
    "Haze 34",
    "Silk DI",
    "Silk Lead",
    "Ice Rack",
    "Crown JVM",
    "Hybrid 81",
    "Titan 150",
    "Iron D",
    "Nordic 50",
    "Noir Twin",
    "Arc X100",
    "Legacy V",
    "V Blue",
    "V Red",
    "Vector 120",
    "Drift 6L6",
    "Prism 8",
    "Atlas Mk",
    "Frost DI",
    "Pink SLO",
    "Ecstasy",
    "Tweed B",
    "Mod JMP",
    "Small 16",
    "Bass 100",
    "Gypsy 45",
    "Wood DI",
    "Gold 45",
    "Jazz 120",
    "Lab Five",
    "Century",
];
pub const DESC: [&str; 40] = [
    "Blackface clean",
    "Chime / class A style",
    "British crunch",
    "Modern tight",
    "Randall RG-100ES style",
    "Van Halen / early Super Lead",
    "Mesa/Boogie Rectifier style",
    "5150 / metalcore",
    "Deftones / ambient clean",
    "Deftones / rack drive",
    "Polyphia / parallel clean",
    "Polyphia / articulate lead",
    "Laiho / Lee Jackson + VHT",
    "Laiho / Marshall JVM",
    "Death / Valvestate 8100",
    "Korn / Triple Rectifier",
    "Modern / German Diezel drive",
    "Malmsteen / non-master Mk II",
    "Lynch / dark American clean",
    "Vai / Carvin X-100B",
    "Vai / Carvin Legacy sustain",
    "Vai / Synergy clean",
    "Vai / Synergy lead",
    "Modern / Invective-style tight",
    "Modern / 5150 III style",
    "Modern / extended-range attack",
    "Modern / graphic EQ lead",
    "Modern / parallel studio clean",
    "Vai / Soldano-style cascade",
    "Vai / Bogner-style drive",
    "Vai / B-MAN edge of breakup",
    "Vai / hot-rodded British JMP",
    "Jimmy Page / Supro-style combo",
    "British Super Bass / Tool",
    "Jimi Hendrix / vintage stack",
    "Electric acoustic / body and air",
    "Gary Moore / JTM blues",
    "Jazz / high headroom",
    "B.B. King / Lab Series clean",
    "Pantera / solid-state drive",
];
pub const CABS: [&str; 7] = [
    "1x12   Open",
    "2x12   Vintage",
    "4x12   Sealed",
    "4x12   Brit 25",
    "4x12   Oversize",
    "4x12   Razor",
    "4x12   Studio 79",
];
pub const PRE: [&str; 115] = [
    "Dime / Pantera",
    "Brown '78",
    "Mesa wall",
    "Modern 51",
    "Drop attack",
    "Lead 5150",
    "Glass house",
    "Sunset drive",
    "British crunch",
    "Black steel",
    "Velvet fuzz",
    "After midnight",
    "Deftones Clean",
    "Deftones Drive",
    "Polyphia Clean",
    "Polyphia Lead",
    "Brown '79 Center",
    "Brown '79 Stereo",
    "Octave Bass DI",
    "Copper Bloom NAM",
    "Laiho / Lake Rack",
    "Laiho / Ice Lead",
    "Laiho / JVM Rhythm",
    "Laiho / JVM Solo",
    "Laiho / Drop B",
    "Death / Early Stack",
    "Death / Individual",
    "Death / Symbolic",
    "Death / Human Lead",
    "Death / Last Control",
    "Korn / Munky Rect",
    "Korn / Head Rect",
    "Korn / Iron Low",
    "Korn / Requiem ABC",
    "Korn / Clean Swirl",
    "Korn / Filter Grind",
    "Yngwie / Mk II 50",
    "Yngwie / Rising",
    "Yngwie / YJM Stack",
    "Yngwie / Concert",
    "Lynch / Slow Neon",
    "Lynch / BlueBob",
    "Lynch / Big Dream",
    "Lynch / Black Lodge",
    "Lynch / Night Radio",
    "Vai / Crossroads",
    "Vai / Blue Powder",
    "Vai / Roth JMP",
    "Vai / Whitesnake",
    "Vai / Pink Lead",
    "Vai / Passion Rack",
    "Vai / Universe",
    "Vai / Ecstasy",
    "Vai / Fire Garden",
    "Vai / Legacy Clean",
    "Vai / Legacy I",
    "Vai / Legacy III",
    "Vai / Jemini",
    "Vai / Synergy Blue",
    "Vai / Synergy Red",
    "Vai / B-MAN",
    "Vai / Inviolate",
    "Vai / Hydra FX",
    "Modern / Vector",
    "Modern / Low F sharp",
    "Modern / Drift 6L6",
    "Modern / Atlas V",
    "Modern / Glass Tap",
    "Modern / Wide Clean",
    "Modern / Fluid Lead",
    "Zeppelin / Small Box",
    "Zeppelin / Royal Hall",
    "Zeppelin / Fuzz",
    "Zeppelin / Echo",
    "Zeppelin / Twelve",
    "Hendrix / Wind",
    "Hendrix / Fuzz",
    "Hendrix / Wah",
    "Hendrix / Octave",
    "Hendrix / Vibe",
    "Tool / Silver AB",
    "Tool / Super Bass",
    "Tool / Blue Drive",
    "Tool / Delay",
    "Tool / Pitch",
    "Acoustic / Spruce",
    "Acoustic / Cedar",
    "Acoustic / Piezo",
    "Acoustic / Finger",
    "Acoustic / Stage",
    "Moore / Blues",
    "Moore / Paris",
    "Moore / Green",
    "Moore / Rock",
    "Moore / Sustain",
    "Jazz / Archtop",
    "Jazz / Club",
    "Jazz / Chorus",
    "Jazz / Fusion",
    "Jazz / Hollow",
    "BB King / Lucille",
    "BB King / Memphis",
    "BB King / Twin",
    "BB King / Regal",
    "BB King / Late Set",
    "Pantera / Cowboys",
    "Pantera / Vulgar",
    "Pantera / Far Beyond",
    "Pantera / Squeal",
    "Pantera / Clean",
    "AAL / Silk Drive",
    "AAL / Low String",
    "AAL / Liquid Legato",
    "AAL / Thumb Snap",
    "AAL / Halo Lead",
];
#[path = "bank.rs"]
pub mod bank;
pub fn preset(i: usize) -> Rig {
    if (20..PRE.len()).contains(&i) {
        return bank::build(i);
    }

    let mut r = legacy_preset(i);
    // Factory changes are applied once. User slots decode their stored settings.
    match i {
        1 => {
            r.blend = 14.;
            r.distance_b = 8.;
            r.k[4] = 58.;
        }
        2 => {
            r.hp = 54.;
            r.lp = 7400.;
            r.blend = 24.;
            r.distance_b = 7.;
            r.k[0] = 58.;
        }
        3..=5 => {
            r.hp = [71., 49., 82.][i - 3];
            r.lp = [8200., 7600., 6900.][i - 3];
            r.blend = [17., 13., 30.][i - 3];
            r.distance_b = 5.;
        }
        6 => {
            r.mic = 2;
            r.distance = 12.;
            r.k[24] = 15.;
        }
        7 => {
            r.mic = 1;
            r.k[15] = 18.;
            r.k[16] = 58.;
            r.distance = 9.;
        }
        8 => {
            r.hp = 67.;
            r.k[4] = 52.;
            r.blend = 18.;
            r.distance_b = 7.;
        }
        9 => {
            r.k[15] = 12.;
            r.k[16] = 58.;
            r.hp = 55.;
            r.lp = 7600.;
        }
        10 => {
            r.mic = 1;
            r.k[17] = 48.;
            r.k[18] = 40.;
            r.lp = 6800.;
        }
        11 => {
            r.k[20] = 37.;
            r.k[22] = 19.;
            r.k[24] = 33.;
            r.distance = 18.;
        }
        12 => {
            r.blend = 24.;
            r.distance_b = 15.;
            r.k[24] = 41.;
        }
        13 => {
            r.hp = 43.;
            r.lp = 7400.;
            r.blend = 27.;
            r.distance_b = 6.;
        }
        14 => {
            r.mic = 2;
            r.hp = 76.;
            r.k[14] = 42.;
        }
        15 => {
            r.blend = 19.;
            r.distance_b = 7.;
            r.k[22] = 17.;
        }
        16 | 17 => {
            r.blend = 12.;
            r.distance_b = 5.;
        }
        18 => {
            r.controls[22] = [29., 38.];
        }
        19 => {
            r.distance_b = 10.;
            r.lp = 8100.;
        }
        _ => {}
    }
    r
}
// Save formats before FX7 omitted the second mic and neural settings.
pub fn legacy_preset(i: usize) -> Rig {
    let (a, c, g, b, m, t, pr, master, mic, bits) = match i {
        0 => (4, 5, 64, 61, 23, 69, 60, 54, 33, 1),
        1 => (5, 3, 57, 42, 63, 70, 63, 88, 23, 0),
        2 => (6, 4, 62, 54, 44, 59, 48, 53, 43, 1),
        3 => (7, 2, 54, 48, 57, 58, 51, 54, 34, 5),
        4 => (3, 4, 49, 44, 57, 64, 55, 48, 27, 5),
        5 => (7, 3, 68, 42, 64, 59, 49, 56, 46, 97),
        6 => (0, 0, 36, 49, 46, 65, 48, 58, 38, 66),
        7 => (1, 1, 44, 55, 57, 58, 48, 58, 38, 68),
        8 => (2, 2, 63, 52, 68, 56, 48, 58, 38, 1),
        9 => (3, 2, 69, 62, 32, 65, 48, 58, 38, 5),
        10 => (1, 1, 42, 63, 56, 45, 48, 58, 38, 73),
        12 => (8, 1, 39, 55, 43, 59, 49, 60, 44, 114),
        13 => (9, 2, 63, 59, 46, 57, 51, 57, 46, 65),
        14 => (10, 0, 42, 37, 55, 64, 59, 61, 24, 66),
        15 => (11, 3, 53, 43, 61, 58, 56, 57, 28, 99),
        16 | 17 => (5, 6, 55, 39, 51, 76, 67, 91, 14, 64),
        19 => (1, 6, 65, 53, 56, 55, 53, 66, 22, 64),
        18 => (10, 0, 30, 65, 50, 42, 44, 50, 45, 2),
        _ => (0, 1, 43, 48, 53, 60, 48, 58, 38, 114),
    };
    let mut r = Rig {
        order: ORDER,
        extra: [false; 24],
        controls: std::array::from_fn(|i| match i + 9 {
            9 | 10 => [22., 50.],
            11..=15 => [36., 53.],
            27 | 28 => [53., 33.],
            29 => [38., 17.],
            31 => [64., 40.],
            32 => [0., 100.],
            _ => [40., 54.],
        }),
        level: 100.,
        pan: 50.,
        enabled: true,
        cab_on: true,
        amp_on: true,
        distance: 0.,
        mic: 0,
        neural: false,
        mic_b: 1,
        blend: 0.,
        edge_b: 55.,
        distance_b: 18.,
        invert_b: false,
        hp: 48.,
        lp: 8900.,
        a,
        c,
        on: std::array::from_fn(|j| bits & (1 << j) != 0),
        bypass: false,
        k: [
            g as f32,
            b as f32,
            m as f32,
            t as f32,
            pr as f32,
            master as f32,
            mic as f32,
            48.,
            55.,
            27.,
            50.,
            24.,
            32.,
            51.,
            47.,
            34.,
            62.,
            65.,
            48.,
            31.,
            35.,
            44.,
            26.,
            52.,
            18.,
        ],
    };
    match i {
        0 => {
            r.k[..7].copy_from_slice(&[58., 62., 28., 62., 56., 55., 37.]);
            r.k[11] = 28.;
            r.k[12] = 13.;
            r.blend = 16.;
            r.distance_b = 4.;
            r.hp = 62.;
            r.lp = 8200.;
        }
        1 => {
            r.install(8, 28);
            r.controls[19] = [40., 31.];
            r.hp = 62.;
            r.lp = 9900.;
            r.k[7] = 30.;
            r.k[8] = 81.;
            r.k[23] = 39.;
            r.k[24] = 29.;
        }
        19 => {
            r.neural = true;
            r.blend = 32.;
            r.k[24] = 14.;
            r.hp = 65.;
        }
        18 => {
            // Keep the 41 Hz fundamental out of the guitar cabinet high-pass.
            r.install(0, 32);
            r.install(2, 31);
            r.controls[22] = [25., 36.];
            r.k[13] = 61.;
            r.k[14] = 55.;
            r.amp_on = false;
            r.cab_on = false;
        }
        16 | 17 => {
            r.install(7, 28);
            r.controls[19] = [53., if i == 17 { 80. } else { 35. }];
            r.hp = 74.;
            r.lp = 8400.;
            r.k[7] = 38.;
            r.k[8] = 76.;
            r.k[23] = 51.;
            r.k[24] = if i == 17 { 52. } else { 17. };
            if i == 17 {
                r.pan = 13.5;
            }
        }
        3 | 4 => {
            r.k[11] = 33.;
            r.k[12] = 12.;
            r.k[15] = 8.;
            r.k[16] = if i == 3 { 47. } else { 72. };
        }
        5 => {
            r.k[21] = 39.;
            r.k[22] = 21.;
            r.k[24] = 15.;
        }
        11 => r.k[24] = 46.,
        12 => {
            r.k[7] = 64.;
            r.k[8] = 81.;
            r.k[13] = 32.;
            r.k[14] = 24.;
            r.k[19..].copy_from_slice(&[13., 53., 43., 23., 78., 49.]);
        }
        13 => {
            r.k[11] = 22.;
            r.k[12] = 29.;
            r.k[7] = 35.;
            r.k[23] = 39.;
            r.k[24] = 12.;
        }
        14 => {
            r.k[13] = 58.;
            r.k[14] = 48.;
            r.k[7] = 25.;
            r.k[23] = 36.;
            r.k[24] = 17.;
        }
        15 => {
            r.k[11] = 15.;
            r.k[13] = 25.;
            r.k[14] = 22.;
            r.k[21..].copy_from_slice(&[31., 20., 49., 20.]);
        }
        _ => {}
    }
    r
}
pub fn legacy_rack(first: usize) -> Rack {
    let mut rack = Rack {
        feel: Default::default(),
        lanes: [legacy_preset(first), legacy_preset(13), legacy_preset(14)],
    };
    rack.lanes[1].enabled = false;
    rack.lanes[2].enabled = false;
    rack
}
#[derive(Default, Clone, Copy)]
struct Filter(f32);
impl Filter {
    fn lp(&mut self, x: f32, a: f32) -> f32 {
        self.0 += a * (x - self.0);
        if self.0.abs() < 1e-22 {
            self.0 = 0.;
        }
        self.0
    }
}
fn sat(x: f32) -> f32 {
    let y = x.clamp(-3., 3.);
    y * (27. + y * y) / (27. + 9. * y * y)
}
struct Line {
    v: Vec<f32>,
    i: usize,
}
impl Line {
    fn new(n: usize) -> Self {
        Self {
            v: vec![0.; n],
            i: 0,
        }
    }
    fn read(&self, n: f32) -> f32 {
        let k = (self.i + self.v.len() - n as usize) % self.v.len();
        let j = if k == 0 { self.v.len() - 1 } else { k - 1 };
        self.v[k] + n.fract() * (self.v[j] - self.v[k])
    }
    fn push(&mut self, x: f32) {
        self.v[self.i] = x;
        self.i = (self.i + 1) % self.v.len()
    }
}
// State-variable resonators for the enclosure, cone breakup and upper-mid notch.
// g = tan(pi * center frequency / sample rate), qinv = 1/Q.
#[derive(Clone, Copy, Default)]
struct Resonator {
    z1: f32,
    z2: f32,
}
impl Resonator {
    fn low(&mut self, x: f32, g: f32, q: f32) -> f32 {
        let old = self.z2;
        self.band(x, g, q);
        (old + self.z2) * 0.5
    }
    fn band(&mut self, x: f32, g: f32, qinv: f32) -> f32 {
        if self.z1.abs() + self.z2.abs() < 1e-22 {
            self.z1 = 0.;
            self.z2 = 0.;
        }
        let v = (self.z1 + g * (x - self.z2)) / (1. + g * (g + qinv));
        let low = self.z2 + g * v;
        self.z1 = 2. * v - self.z1;
        self.z2 = 2. * low - self.z2;
        v * qinv
    }
}
impl Rig {
    pub fn active(&self, id: usize) -> bool {
        match id {
            7 => self.amp_on,
            8 => self.cab_on,
            0..=6 => self.on[id],
            _ => self.extra[id - 9],
        }
    }
    pub fn set(&mut self, id: usize, b: bool) {
        match id {
            7 => self.amp_on = b,
            8 => self.cab_on = b,
            0..=6 => self.on[id] = b,
            _ => self.extra[id - 9] = b,
        }
    }
    pub fn param(&mut self, id: usize, j: usize) -> &mut f32 {
        if id < 7 {
            &mut self.k[11 + id * 2 + j]
        } else {
            &mut self.controls[id - 9][j]
        }
    }
    pub fn install(&mut self, col: usize, id: usize) {
        let old = self.order[col];
        if let Some(index) = self.order.iter().position(|&b| b == id) {
            self.order.swap(col, index)
        } else if is_pedal(old) && is_pedal(id) {
            self.set(old, false);
            self.order[col] = id;
        } else {
            return;
        }
        self.set(id, true)
    }
}
// A close microphone moves through 20 cm of air. The pressure from the
// baffle and adjacent cones arrives later than the direct wave. Keep both
// microphones phase-coherent when they are in the same position.
struct AirPath {
    taps: Line,
    shade: Filter,
}
impl Default for AirPath {
    fn default() -> Self {
        Self {
            taps: Line::new(192),
            shade: Filter::default(),
        }
    }
}
impl AirPath {
    fn tick(&mut self, x: f32, cab: usize, edge: f32, distance: f32) -> f32 {
        let d = distance.clamp(0., 1.);
        let delay = 1. + d * (0.2 * 48000. / 343.);
        let (rim, wall, level) = [
            (18., 89., -0.085),
            (31., 106., -0.067),
            (38., 81., 0.081),
            (28., 74., 0.098),
            (45., 114., 0.093),
            (34., 77., 0.064),
            (29., 91., 0.073),
        ][cab];
        self.taps.push(x);
        let direct = self.taps.read(delay);
        let side = self.taps.read(delay + rim - 11. * edge - 4. * d);
        let back = self.taps.read(delay + wall - 9. * d);
        let reflection = self.shade.lp(
            side * (0.058 + 0.12 * d + 0.048 * edge) + back * level,
            0.38,
        );
        (direct + reflection) / (1.04 + 0.12 * d)
    }
}

// Approximate the impedance peak and inductive rise seen by a tube
// output transformer. A stiffer feedback loop damps the load response.
#[derive(Default)]
struct OutputStage {
    cone: Resonator,
    coil: Filter,
    charge: Filter,
    dc: Filter,
}
impl OutputStage {
    fn load(&mut self, x: f32, a: usize, c: usize) -> f32 {
        let damping = [
            0.16, 0.46, 0.32, 0.09, 0., 0.41, 0.29, 0.12, 0.11, 0.17, 0., 0.18,
        ][a];
        let g = [0.0076, 0.0065, 0.0056, 0.0072, 0.0052, 0.0062, 0.0071][c];
        let peak = self.cone.band(x, g, if c < 2 { 0.95 } else { 0.54 });
        let inductive = x - self.coil.lp(x, 0.32);
        x + damping * (peak + 0.54 * inductive)
    }
    fn grid(&mut self, drive: f32, sag: f32) -> f32 {
        // Grid conduction charges the coupling capacitor near overload.
        // Release over ~55 ms lets the next attack depend on the last one.
        let current = (drive.abs() - 0.72).clamp(0., 2.);
        let rate = if current > self.charge.0 {
            0.008
        } else {
            0.00038
        };
        self.charge.lp(current, rate) * sag
    }
}
// Shared speaker motion, independent cone, off-axis and microphone filters.
#[derive(Default)]
struct Mic {
    air: AirPath,
    peaks: [f32; 3],
    modes: [Resonator; 7],
    p: [Filter; 6],
}
impl Mic {
    fn process(
        &mut self,
        mut y: f32,
        cone: f32,
        top: f32,
        c: usize,
        external: bool,
        edge: f32,
        dist: f32,
        mic: usize,
    ) -> f32 {
        if external {
            y = self.p[0].lp(y, 1. - 0.74 * edge);
        } else {
            y += cone * (0.86 - 0.64 * edge);
            y += 0.57 * self.modes[0].band(y, self.peaks[0], 0.24);
            y -= 0.74 * self.modes[1].band(y, self.peaks[1], 0.31);
            y += 0.37 * self.modes[2].band(y, self.peaks[2], 0.19);
            if c == 6 {
                y += (y - self.p[1].lp(y, 0.32)) * (1.85 - edge);
            }
            for f in &mut self.p[2..5] {
                y = f.lp(y, top * (1. - 0.54 * edge));
            }
            let g = [0.49, 0.445, 0.43, 0.392, 0.426, 0.41, 0.428][c];
            for (j, q) in [1.84776, 0.76537].iter().enumerate() {
                y = self.modes[3 + j].low(y, g, *q)
            }
        }
        let bass = self.modes[5].band(y, 0.009, 0.94);
        let treble = self.modes[6].band(y, 0.235, 0.61);
        y += bass * ([0., 0.19, -0.08][mic] - dist * 0.37) + treble * [0., -0.44, 0.25][mic];
        let close = self.p[5].lp(y, ([1., 0.61, 0.93][mic] - dist * 0.32).max(0.24));
        if external {
            close
        } else {
            self.air.tick(close, c, edge, dist)
        }
    }
}
struct Channel {
    definition: Filter,
    drive_low: Filter,
    restore_low: Filter,
    cabinet_mid: Resonator,
    circuit: feel::Circuit,
    feel: Feel,
    variance: f32,
    body: [Resonator; 6],
    contour: [Resonator; 5],
    stage: OutputStage,
    net: crate::nam::Net,
    neural_eq: [Filter; 4],
    mics: [Mic; 2],
    blend: Filter,
    fx: Vec<stomps::Fx>,
    smooth: [[f32; 2]; 24],
    pub ir: Option<crate::ir::Cab>,
    modes: [Resonator; 28],
    p: [Filter; 44],
    kn: [f32; 25],
    mix: [Filter; 8],
    early: Line,
    tank: [Line; 4],
    echo: Line,
    ch: Line,
    phase: f32,
    last: f32,
    delay: f32,
    pluck: Line,
    seed: u32,
    n: usize,
}
impl Channel {
    pub fn new(r: Rig) -> Self {
        Self {
            ir: None,
            definition: Filter(Feel::default().definition as f32 * 0.01),
            drive_low: Default::default(),
            restore_low: Default::default(),
            cabinet_mid: Default::default(),
            circuit: Default::default(),
            feel: Feel::default(),
            variance: 1.,
            body: Default::default(),
            contour: Default::default(),
            stage: Default::default(),
            net: crate::nam::Net::factory(),
            neural_eq: Default::default(),
            mics: Default::default(),
            blend: Filter(r.blend * 0.01),
            fx: (9..stomps::NAMES.len()).map(stomps::Fx::new).collect(),
            smooth: r.controls.map(|p| p.map(|v| v * 0.01)),
            p: [Filter::default(); 44],
            kn: r.k.map(|v| v * 0.01),
            mix: [Filter::default(); 8],
            early: Line::new(5000),
            tank: std::array::from_fn(|_| Line::new(5000)),
            echo: Line::new(48000),
            ch: Line::new(1400),
            phase: 0.,
            last: 0.,
            modes: Default::default(),
            delay: 4800. + r.k[21] * 300.,
            pluck: Line::new(600),
            seed: 123,
            n: 0,
        }
    }
    pub fn test_signal(&mut self) -> f32 {
        self.n = (self.n + 1) % 96000;
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = if self.n < 583 {
            {
                // A displaced string released near the bridge, with a short pick transient.
                let t = self.n as f32 / 583.;
                let triangle = if t < 0.145 {
                    t / 0.145
                } else {
                    (1. - t) / 0.855
                };
                let saw = (triangle - 0.5) * 0.33;
                saw + 0.055 * (t * 18.84956).sin()
                    + 0.033 * (t * 43.9823).sin()
                    + 0.018 * (t * 81.6814).sin()
                    + (self.seed as i32 as f32) * 2.5e-11
            }
        } else {
            (self.pluck.read(582.) + self.pluck.read(583.)) * 0.497
        };
        self.pluck.push(x);
        self.p[28].lp(x, 0.28)
    }
    fn tick(&mut self, raw: f32, r: &Rig, right_side: bool) -> f32 {
        let p = &mut self.p;
        for (x, y) in self.kn.iter_mut().zip(r.k) {
            *x += 0.003 * (y * 0.01 - *x)
        }
        let k = &self.kn;
        let w: [f32; 8] = std::array::from_fn(|i| {
            self.mix[i].lp(
                if (i == 7 && r.bypass) || (i < 7 && r.on[i]) {
                    1.
                } else {
                    0.
                },
                0.004,
            )
        });
        let f = self.feel;
        let clarity = self.definition.lp(f.definition as f32 * 0.01, 0.002);
        let spread = self.variance * f.drift as f32 * 0.00055;
        let dry = raw * (0.25 + 3. * k[10] * k[10]);
        let mut x = dry - p[0].lp(dry, 0.006);
        let a = match r.a {
            0..=11 => r.a,
            n => [
                9, 2, 4, 6, 3, 5, 0, 2, 11, 0, 11, 3, 7, 3, 7, 8, 11, 2, 1, 2, 1, 2, 5, 8, 2, 8, 0,
                4,
            ][n - 12],
        };
        for block in r.order {
            match block {
                0 => {
                    let env = p[1].0;
                    let env = p[1].lp(x.abs(), if x.abs() > env { 0.09 } else { 0.0007 });
                    let gate = p[2].lp(
                        (env / (0.0001 + 0.07 * k[11].powi(3)) - 0.4).clamp(0., 1.),
                        if env > 0.0001 + 0.07 * k[11].powi(3) {
                            0.1
                        } else {
                            0.00015 / (0.04 + k[12])
                        },
                    );
                    x *= 1. + w[0] * (gate - 1.);
                }
                1 => {
                    let rms = p[34]
                        .lp(x * x, if x * x > p[34].0 { 0.003 } else { 0.00024 })
                        .sqrt();
                    x *= 1. + w[1] * ((1. + k[14] * 3.) / (1. + rms * k[13] * 13.).sqrt() - 1.);
                }
                2 | 3 => {
                    let mix = w[block];
                    if mix > 1e-6 {
                        let prev = if block == 2 { 11 } else { 12 };
                        let mut wet = 0.;
                        for step in 1..=4 {
                            let v = p[prev].0 + (x - p[prev].0) * (step as f32 * 0.25);
                            let mut z = if block == 2 {
                                let d = v - p[3].lp(v, 0.019) * 0.82;
                                p[4].lp(sat(d * (2. + 28. * k[15] * k[15])), 0.026 + 0.21 * k[16])
                                    * 0.74
                            } else {
                                p[5].lp(
                                    (v * (4. + 80. * k[17] * k[17])).clamp(-0.88, 1.),
                                    0.018 + 0.18 * k[18],
                                ) * 0.58
                            };
                            for j in 0..2 {
                                z = self.modes[16 + 2 * (block - 2) + j].low(
                                    z,
                                    0.303347,
                                    [1.84776, 0.76537][j],
                                )
                            }
                            wet = z;
                        }
                        p[prev].0 = x;
                        x += mix * (wet - x)
                    } else {
                        p[if block == 2 { 11 } else { 12 }].0 = x
                    }
                }
                7 => {
                    if !r.amp_on {
                        continue;
                    }
                    if r.neural {
                        let mut y = self.net.tick(x * (0.1 + 3.6 * k[0] * k[0]));
                        let f = &mut self.neural_eq;
                        y -= f[0].lp(y, 0.0026);
                        let low = f[1].lp(y, 0.033);
                        let high = y - f[2].lp(y, 0.19);
                        let air = y - f[3].lp(y, 0.48);
                        x = (y
                            + low * (k[1] - 0.5) * 1.6
                            + (y - low - high) * (k[2] - 0.5) * 1.6
                            + high * (k[3] - 0.5) * 1.6
                            + air * (k[4] - 0.5) * 1.4)
                            * k[5]
                            * 2.;
                        continue;
                    }
                    if r.a == 35 {
                        // Dry magnetic or piezo input plus soundhole, top and bridge modes.
                        let clean = x - p[31].lp(x, 0.008);
                        let mut body = 0.;
                        for (f, (g, q, level)) in self.body.iter_mut().zip([
                            (0.00654, 0.18, 0.84),
                            (0.0127, 0.13, 0.76),
                            (0.0188, 0.2, 0.42),
                            (0.029, 0.2, -0.39),
                            (0.057, 0.27, 0.32),
                            (0.149, 0.45, -0.28),
                        ]) {
                            body += f.band(clean, g, q) * level;
                        }
                        let low = p[14].lp(clean, 0.037);
                        let air = clean - p[15].lp(clean, 0.31);
                        let mid = clean - low - air;
                        let pick = air - p[16].lp(air, 0.59);
                        let out = clean
                            + body * (0.65 + 0.9 * k[0])
                            + low * (k[1] - 0.5) * 1.8
                            + mid * (k[2] - 0.5) * 1.4
                            + air * (k[3] * 2.1 - 0.44)
                            + pick * (k[4] * 2.4 - 0.24);
                        x = sat(out * (0.86 + 1.6 * k[0])) * k[5] * 3.1;
                        continue;
                    }
                    // Graphic boost before clipping, parametric mid contour after.
                    if matches!(r.a, 4 | 39) {
                        let mid = self.contour[0].band(x, 0.052, 0.76);
                        let upper = self.contour[1].band(x, 0.106, 0.81);
                        let bass = self.contour[2].band(x, 0.013, 0.79);
                        x += 0.68 * mid + 0.31 * upper - 0.22 * bass;
                    }
                    let gain = k[0] * k[0];
                    let direct = x;
                    let mut parallel = 0.;

                    // Voicing before distortion controls how much bass can drive the clipping stages.
                    let (tight, cut, boost, focus) = [
                        (0.008, 0.12, -0.23, 0.033),
                        (0.039, 0.42, 0.58, 0.112),
                        (0.025, 0.51, 0.31, 0.065),
                        (0.068, 0.87, 0.28, 0.091),
                        (0.038, 0.54, 1.15, 0.056),
                        (0.031, 0.47, 0.46, 0.071),
                        (0.030, 0.52, -0.15, 0.045),
                        (0.055, 0.77, 0.67, 0.089),
                        (0.011, 0.17, -0.16, 0.045),
                        (0.028, 0.52, 0.32, 0.063),
                        (0.027, 0.32, 0.22, 0.148),
                        (0.051, 0.66, 0.52, 0.110),
                    ][a];
                    // A low shelf before clipping reduces modulation of upper notes by
                    // the bass. Ease off on already tight heads and clean channels.
                    let trim = clarity * (0.10 + 0.68 * k[0]) * (1. - 0.45 * cut);
                    x -= trim * self.drive_low.lp(x, 0.022);
                    x -= p[30].lp(x, tight) * cut;
                    x += self.modes[3].band(x, focus * (1. + spread), 0.8) * boost;
                    x *= 1. + spread;
                    let solid = a == 4 || matches!(r.a, 10 | 37 | 38);
                    let mut y = 0.;
                    for j in 1..=4 {
                        let mut z = self.last + (x - self.last) * (j as f32 * 0.25);
                        if !solid {
                            z = self.circuit.triode(0, f.pre[0], z);
                        }
                        let tube = |v: f32, b: f32| sat(v + b) - sat(b);
                        z = match r.a {
                            0 => tube(z * (0.85 + 5.2 * gain), 0.065),
                            1 => {
                                let u = tube(z * (1.1 + 10. * gain), 0.28);
                                tube(u * 1.65, -0.19)
                            }
                            2 => {
                                let u = tube(z * (1.4 + 16. * gain), 0.12);
                                let u = u - 0.46 * p[6].lp(u, 0.011);
                                tube(u * 2.35, -0.34)
                            }
                            3 => {
                                let u = sat(z * (1.4 + 29. * gain));
                                let u = u - 0.68 * p[6].lp(u, 0.012);
                                sat(2.1 * tube(2.25 * u, 0.11))
                            }
                            // Solid-state two-sided limiter with a sharp knee and no supply sag.
                            4 => {
                                let u = z * (1.7 + 34. * gain);
                                let u = u / (1. + u.abs() * 0.32);
                                let u = u - 0.33 * p[6].lp(u, 0.015);
                                (u * 1.54).clamp(-0.88, 0.92)
                            }
                            // Blend bright and normal inputs into a softer phase inverter.
                            5 => {
                                let normal = p[6].lp(z, 0.024);
                                let attack = z - p[7].lp(z, 0.074);
                                let u = tube(
                                    (z * 1.36 - normal * 0.57 + attack * 0.28)
                                        * (0.94 + 11. * gain),
                                    0.21,
                                );
                                tube(u * 1.75, -0.14)
                            }
                            6 => {
                                let u = tube(z * (1.2 + 22. * gain), 0.19);
                                let u = p[6].lp(u, 0.16);
                                let v = tube(u * 2.4, -0.56);
                                tube((v - p[7].lp(v, 0.004) * 0.45) * 1.62, 0.09)
                            }
                            8 => {
                                let u = tube(z * (0.78 + 4.8 * gain), 0.075);
                                0.76 * u + 0.24 * z
                            }
                            9 => {
                                // Rack preamp, interstage bass shelving and asymmetric recovery.
                                let u = tube(z * (1.1 + 21. * gain), 0.11);
                                let u = p[9].lp(u, 0.238) - 0.37 * p[10].lp(u, 0.006);
                                let v = tube(2.44 * u, -0.32);
                                let bias = p[35].lp(v.abs(), 0.00028) * 0.16;
                                tube(1.54 * v + 0.15 * u, 0.06 + bias)
                            }
                            10 => {
                                let u = z * (0.82 + 3.1 * gain);
                                0.62 * u + 0.38 * tube(u, 0.035)
                            }
                            11 => {
                                let u = tube(z * (1.25 + 15. * gain), 0.175);
                                let v = tube((u - 0.42 * p[9].lp(u, 0.014)) * 2.02, -0.21);
                                0.78 * tube(v * 1.39, 0.095) + 0.22 * u
                            }
                            // Extra heads reuse the family tone stack and output stage,
                            // but have independent nonlinear paths at 192 kHz.
                            12 => {
                                let u = tube(z * (1.9 + 22. * gain), 0.23);
                                let tight = u - 0.8 * p[6].lp(u, 0.008);
                                tube(2.45 * tight, -0.41) * 0.84 + 0.16 * u
                            }
                            13 => {
                                let u = tube(z * (1.2 + 20. * gain), 0.19);
                                let v = tube((u - 0.43 * p[6].lp(u, 0.009)) * 2.2, -0.48);
                                tube(p[7].lp(v, 0.27) * 1.48, 0.13) * 0.81
                            }
                            14 => {
                                let u = tube(z * (1.7 + 24. * gain), 0.21);
                                let h = u - 0.62 * p[6].lp(u, 0.006);
                                let clip = (h * 2.7).clamp(-0.74, 0.84);
                                0.87 * p[7].lp(clip, 0.31) + 0.13 * h
                            }
                            15 => {
                                let u = tube(z * (1.5 + 17. * gain), 0.14);
                                let v = tube((u - 0.28 * p[6].lp(u, 0.005)) * 2.75, -0.52);
                                tube(1.75 * p[7].lp(v, 0.19) + 0.13 * u, 0.22)
                            }
                            16 => {
                                let u = sat(z * (1.6 + 27. * gain));
                                let v = tube((u - 0.5 * p[6].lp(u, 0.007)) * 2.18, -0.21);
                                sat(v * 1.8 - 0.51 * p[7].lp(v, 0.004)) * 0.92
                            }
                            17 => {
                                let bright = z + 0.69 * (z - p[6].lp(z, 0.065));
                                let u = tube(bright * (1.25 + 9.4 * gain), 0.13);
                                tube((u - 0.39 * p[7].lp(u, 0.009)) * 1.65, -0.24)
                            }
                            18 => {
                                let u = p[6].lp(z, 0.24);
                                0.82 * tube(u * (0.9 + 6.6 * gain), 0.31) + 0.26 * u
                            }
                            19 => {
                                let u = tube(z * (1.5 + 14. * gain), 0.14);
                                let bright = u + 0.28 * (u - p[6].lp(u, 0.043));
                                sat(bright * 1.72) + 0.11 * u
                            }
                            20 => {
                                let u = tube(z * (1.35 + 19. * gain), 0.16);
                                let v = tube(p[6].lp(u, 0.153) * 2.16, -0.33);
                                0.78 * tube(v * 1.52, 0.09) + 0.22 * u
                            }
                            21 => {
                                let u = z - 0.19 * p[6].lp(z, 0.011);
                                0.77 * tube(u * (1.29 + 6. * gain), 0.09) + 0.37 * z
                            }
                            22 => {
                                let u = tube(z * (1.4 + 19. * gain), 0.18);
                                let v = tube((u - 0.49 * p[6].lp(u, 0.01)) * 2.61, -0.22);
                                0.85 * tube(v * 1.64, 0.08) + 0.15 * u
                            }
                            23 => {
                                let h = z - 0.52 * p[6].lp(z, 0.006);
                                let u = sat(h * (1.3 + 31. * gain));
                                let v = tube((u - 0.65 * p[7].lp(u, 0.01)) * 2.54, -0.27);
                                sat(v * 1.87) * 0.89
                            }
                            24 => {
                                let u = tube(z * (1.6 + 22. * gain), 0.11);
                                let v = tube((u - 0.43 * p[6].lp(u, 0.008)) * 2.18, -0.45);
                                tube(p[7].lp(v, 0.26) * 2., 0.19)
                            }
                            25 => {
                                let low = p[6].lp(z, 0.004);
                                let h = sat((z - 0.76 * low) * (2. + 33. * gain));
                                0.78 * sat(2.9 * h) + 0.34 * sat(6. * low) + 0.09 * z
                            }
                            26 => {
                                let u =
                                    tube((z - 0.6 * p[6].lp(z, 0.009)) * (1.5 + 25. * gain), 0.27);
                                let v = tube(u * 2.4, -0.32);
                                let scoop = p[7].lp(v, 0.062) - p[8].lp(v, 0.012);
                                sat(v * 1.79) - 0.58 * scoop
                            }
                            27 => {
                                let soft = tube(z * (1.3 + 3.3 * gain), 0.05);
                                0.63 * z + 0.6 * soft + 0.44 * (z - p[6].lp(z, 0.076))
                            }
                            28 => {
                                let u = tube(z * (1.7 + 16. * gain), 0.16);
                                let v = tube((u - 0.41 * p[6].lp(u, 0.006)) * 2.46, -0.67);
                                tube(p[7].lp(v, 0.22) * 1.82, 0.22)
                            }
                            29 => {
                                let u = tube(z * (1.7 + 17. * gain), 0.29);
                                let v = tube((u - 0.32 * p[6].lp(u, 0.007)) * 1.93, -0.37);
                                0.61 * sat(1.86 * p[7].lp(v, 0.14)) + 0.29 * u
                            }
                            30 => {
                                let u = tube(z * (0.85 + 7. * gain), 0.32);
                                tube(1.48 * u + 0.22 * p[6].lp(u, 0.014), -0.22)
                            }
                            31 => {
                                let u = tube(z * (1.8 + 18. * gain), 0.22);
                                let v = u - 0.55 * p[6].lp(u, 0.013);
                                0.68 * tube(2.76 * v, -0.31) + 0.27 * (v * 1.87).clamp(-0.8, 0.93)
                            }
                            32 => {
                                let u = tube(z * (1.3 + 10. * gain), 0.41);
                                tube(p[6].lp(u, 0.165) * 1.79, -0.27)
                            }
                            33 => {
                                let u = tube(z * (1.2 + 12. * gain), 0.13);
                                tube(1.67 * u + 0.35 * p[6].lp(u, 0.009), -0.18)
                            }
                            34 => {
                                let bright = z - p[6].lp(z, 0.049);
                                let u = tube((z + bright * 0.38) * (0.91 + 8. * gain), 0.17);
                                tube(1.59 * u, -0.23)
                            }
                            36 => {
                                let u = tube(z * (1.1 + 11. * gain), 0.24);
                                tube(1.72 * p[6].lp(u, 0.19), -0.36)
                            }
                            37 => {
                                let soft = p[6].lp(z, 0.375);
                                0.76 * soft + 0.38 * sat(soft * (1.65 + 3.6 * gain))
                            }
                            38 => {
                                let u = z * (1.16 + 4.9 * gain);
                                u / (1. + 0.49 * u.abs())
                            }
                            39 => {
                                let u = z * (2.5 + 41. * gain);
                                let v = u - 0.42 * p[6].lp(u, 0.012);
                                0.79 * (1.27 * v).clamp(-0.88, 0.91) + 0.21 * sat(v)
                            }
                            _ => {
                                let u = tube(z * (1.8 + 28. * gain), 0.08);
                                let v = tube((u - p[6].lp(u, 0.009) * 0.54) * 2.65, -0.39);
                                let v = p[7].lp(v, 0.225);
                                tube((v - p[8].lp(v, 0.005) * 0.31) * 2.1, 0.14)
                            }
                        };
                        if !solid {
                            z = self.circuit.triode(1, f.pre[1], z);
                        }
                        // Sixth-order Butterworth at 18 kHz before 4:1 decimation.
                        for (filter, q) in self.modes[12..15]
                            .iter_mut()
                            .zip([1.931852, 1.414214, 0.517638])
                        {
                            z = filter.low(z, 0.303347, q)
                        }
                        y = z;
                    }
                    self.last = x;

                    y -= p[31].lp(y, 0.003);
                    // Restore weight from the driven signal without mixing in dry DI.
                    y += trim * 0.48 * self.restore_low.lp(y, 0.014);
                    // Post distortion EQ: frequency, bandwidth and depth differ per head.
                    let (bass, mid, q, depth, bite, edge, sag, level) = [
                        (0.021, 0.032, 0.94, -0.31, 0.205, 0.15, 0.26, 1.82),
                        (0.026, 0.083, 0.81, 0.19, 0.165, 0.42, 0.69, 1.02),
                        (0.031, 0.049, 0.83, 0.32, 0.15, 0.22, 0.39, 0.77),
                        (0.018, 0.033, 0.94, -0.23, 0.19, 0.33, 0.12, 0.75),
                        (0.026, 0.047, 1.14, -0.66, 0.247, 0.64, 0., 0.79),
                        (0.028, 0.055, 0.72, 0.33, 0.136, 0.13, 0.83, 0.69),
                        (0.024, 0.038, 0.95, -0.4, 0.154, 0.32, 0.6, 0.70),
                        (0.022, 0.092, 0.68, 0.42, 0.193, 0.28, 0.21, 0.69),
                        (0.029, 0.042, 0.92, -0.24, 0.18, 0.14, 0.20, 2.05),
                        (0.021, 0.058, 0.81, 0.10, 0.178, 0.28, 0.33, 0.535),
                        (0.023, 0.074, 0.92, 0.04, 0.226, 0.12, 0.07, 2.13),
                        (0.027, 0.084, 0.77, 0.25, 0.192, 0.16, 0.24, 0.81),
                    ][a];
                    // Coupling network and graphic-EQ contours preceding the power amp.
                    let coupling = p[33].lp(
                        y,
                        [
                            0.004, 0.008, 0.013, 0.009, 0.018, 0.024, 0.012, 0.007, 0.005, 0.008,
                            0.011, 0.014,
                        ][a],
                    );
                    y -= coupling;
                    let band = self.modes[11].band(
                        y,
                        [
                            0.026, 0.12, 0.055, 0.036, 0.029, 0.081, 0.052, 0.105, 0.048, 0.033,
                            0.14, 0.083,
                        ][a],
                        0.65,
                    );
                    y += band
                        * [
                            -0.22, 0.18, 0.15, -0.23, -0.52, 0.55, -0.19, 0.23, -0.16, -0.24, 0.19,
                            0.22,
                        ][a];
                    if matches!(r.a, 4 | 39) {
                        y -= self.contour[3].band(y, if r.a == 4 { 0.041 } else { 0.054 }, 0.58)
                            * 0.43;
                        y += self.contour[4].band(y, 0.207, 0.65) * 0.23;
                    }
                    let lo = p[14].lp(y, bass);
                    let hi = y - p[15].lp(y, bite);
                    let center = self.modes[4].band(y, mid, q);
                    y += lo * (k[1] - 0.5) * 1.65
                        + hi * (k[3] - 0.5) * 1.93
                        + center * (depth + 1.32 * (k[2] - 0.5)).max(-0.93);
                    y += self.modes[5].band(y, if a == 4 { 0.25 } else { 0.196 }, 0.58) * edge;
                    y += (y - p[16].lp(y, 0.39)) * (k[4] * 2. - 0.87);
                    if r.cab_on && self.ir.is_none() {
                        y = self.stage.load(y, a, r.c);
                    }
                    let power = p[17].lp(y.abs(), if y.abs() > p[17].0 { 0.0021 } else { 0.00019 });
                    let master = k[5]
                        * (if r.a == 17 {
                            3.35
                        } else if a == 5 {
                            4.35
                        } else {
                            2.72
                        });
                    // Reconstruct inter-sample peaks before the push-pull stage.
                    // Oversample this nonlinearity as well as the preamp to suppress foldback.
                    let headroom = if matches!(a, 8 | 10) { 2.4 } else { 1. };
                    let bias = (0.07 + 0.15 * power).min(0.29);

                    let (gain_t, offset, soft, level_t) =
                        feel::valve(if solid { 0 } else { f.tube });
                    let sag = if solid { 0. } else { sag * soft };
                    let bias = bias + offset + spread * 0.34;
                    let power = self.circuit.droop(y, power, f);
                    let voltage = gain_t * master / (headroom * (1. + sag * power));
                    let grid = self.stage.grid(y * voltage, sag);
                    let imbalance = 0.11 * sag + 0.075 * grid;
                    let voltage = voltage / (1. + 0.34 * grid);
                    let bias = bias - 0.16 * grid;
                    let target = y;
                    for sub in 1..=4 {
                        let input = p[13].0 + (target - p[13].0) * (sub as f32 * 0.25);
                        let drive = input * voltage;
                        let mut v = if a == 4 {
                            input * master * 0.74
                        } else {
                            let positive = sat(drive * (1. + spread) + bias);
                            let negative = sat(bias - drive * (1. - spread));
                            headroom
                                * 0.5
                                * (positive - negative
                                    + imbalance * (positive + negative - 2. * sat(bias)))
                        };
                        for (stage, q) in self.modes[22..25]
                            .iter_mut()
                            .zip([1.931852, 1.414214, 0.517638])
                        {
                            v = stage.low(v, 0.303347, q)
                        }
                        y = v * level;
                    }
                    p[13].0 = target;
                    y -= self.stage.dc.lp(y, 0.0013);
                    if !solid {
                        y = self.circuit.iron(y * level_t, f);
                    }
                    if a == 10 {
                        let piezo = direct - p[38].lp(direct, 0.025);
                        let sheen = piezo - p[39].lp(piezo, 0.31);
                        parallel = p[40].lp(piezo + 0.85 * sheen, 0.74) * master * (0.88 + gain);
                    }
                    x = if a == 10 {
                        0.73 * y + 0.43 * parallel
                    } else {
                        y
                    };
                }
                8 => {
                    if !r.cab_on {
                        continue;
                    }
                    let mut y = x;
                    // Speaker excursion and slower coil heating change compression on sustained chords.
                    let excursion = self.modes[15].band(
                        y,
                        [0.0076, 0.0065, 0.0056, 0.0072, 0.0052, 0.0062, 0.0071][r.c],
                        0.88,
                    );
                    let heat = p[36].lp(y * y, 0.000083);
                    let travel = p[37].lp(excursion.abs(), 0.004);
                    let motion = f.excursion as f32 * 0.021;
                    y = (y - 0.16 * motion * excursion * travel.min(1.))
                        / (1. + 0.19 * motion * heat);
                    if self.ir.is_none() {
                        y = self.circuit.speaker(y, travel, f);
                    }
                    let external = self.ir.is_some();
                    let mut top_cut = 1.;
                    let mut cone_band = 0.;
                    if let Some(cab) = &mut self.ir {
                        y = cab.process(y);
                    } else {
                        // Cabinet resonance, proximity, cone rolloff and off-axis attenuation.
                        let (low, top, body) = [
                            (0.014, 0.59, 0.28),
                            (0.011, 0.51, 0.48),
                            (0.009, 0.49, 0.59),
                            (0.011, 0.42, 0.44),
                            (0.009, 0.54, 0.60),
                            (0.012, 0.50, 0.42),
                            (0.007, 0.86, 0.51),
                        ][r.c];
                        y -= p[18].lp(y, low);
                        y += body * (p[19].lp(y, 0.026) - p[20].lp(y, 0.009)) * 1.8;
                        let (res, cone, notch) = [
                            (0.0076, 0.187, 0.103),
                            (0.0065, 0.143, 0.078),
                            (0.0056, 0.201, 0.092),
                            (0.0072, 0.119, 0.232),
                            (0.0052, 0.224, 0.078),
                            (0.0062, 0.261, 0.055),
                            (0.0071, 0.133, 0.053),
                        ][r.c];
                        y += self.modes[0].band(y, res, 0.73) * body;
                        y -= self.modes[1].band(y, notch, 0.51) * (0.43 - 0.23 * clarity);
                        // Ease the broad 200-350 Hz buildup and relax the stacked
                        // mic rolloffs while retaining each speaker's upper cutoff.
                        let mid = [0.020, 0.018, 0.016, 0.019, 0.015, 0.017, 0.018][r.c];
                        y -= self.cabinet_mid.band(y, mid, 0.94) * clarity * (0.31 + 0.28 * body);
                        top_cut = top + clarity * (1. - top) * 0.34;
                        cone_band = self.modes[2].band(y, cone, 0.61);
                        let (peak, dip, high) = [
                            (0.19, 0.28, 0.38),
                            (0.135, 0.238, 0.326),
                            (0.246, 0.301, 0.354),
                            (0.159, 0.204, 0.311),
                            (0.187, 0.27, 0.351),
                            (0.214, 0.342, 0.27),
                            (0.274, 0.221, 0.318),
                        ][r.c];
                        self.mics[0].peaks = [peak, dip, high];
                        self.mics[1].peaks = [peak, dip, high];
                    }
                    let a = self.mics[0].process(
                        y,
                        cone_band,
                        top_cut,
                        r.c,
                        external,
                        k[6],
                        r.distance * 0.01,
                        r.mic,
                    );
                    let blend = self.blend.lp(r.blend * 0.01, 0.003);
                    x = a;
                    if blend > 1e-6 {
                        let b = self.mics[1].process(
                            y,
                            cone_band,
                            top_cut,
                            r.c,
                            external,
                            r.edge_b * 0.01,
                            r.distance_b * 0.01,
                            r.mic_b,
                        );
                        x = a + blend * (if r.invert_b { -b } else { b } - a);
                    }
                    // Two-pole studio cuts and a dynamic upper-mid dip on hard transients.
                    let high_g = (r.hp * std::f32::consts::PI / 48000.).tan();
                    let low_g = (r.lp * std::f32::consts::PI / 48000.).tan();
                    let prev = self.modes[25].z2;
                    let band = self.modes[25].band(x, high_g, 1.414214);
                    x -= band + (self.modes[25].z2 + prev) * 0.5;
                    x = self.modes[26].low(x, low_g, 1.414214);
                    let harsh = self.modes[27].band(x, 0.259, 0.44);
                    let energy = p[42].lp(
                        harsh.abs(),
                        if harsh.abs() > p[42].0 {
                            0.012
                        } else {
                            0.00055
                        },
                    );
                    x -= harsh * ((energy - 0.085) * 1.5).clamp(0., 0.38);
                }
                4 => {
                    let y = x;
                    self.phase = (self.phase + (0.15 + 3. * k[19]) / 48000.).fract();
                    let modn = (self.phase * std::f32::consts::TAU).sin();
                    self.ch.push(y);
                    let wet = k[20] * w[4] * 0.55;
                    let left = self.ch.read(682. + 123. * modn);
                    let right = self.ch.read(835. - 107. * modn);
                    x += wet * ((if right_side { right } else { left }) - y);
                }
                5 => {
                    let mut y = x;
                    self.delay += 0.0005 * (4800. + 30000. * k[21] - self.delay);
                    let echo = p[24].lp(self.echo.read(self.delay), 0.38);
                    self.echo.push(y * w[5] + echo * (0.21 + 0.5 * k[22]));
                    y += echo * w[5] * k[22];
                    x = y;
                }
                6 => {
                    let y = x;
                    self.early.push(y);
                    let size = 0.36 + 1.6 * k[7];
                    let l = self.early.read(367. * size) - 0.55 * self.early.read(1121. * size);
                    let h = self.early.read(491. * size) - 0.62 * self.early.read(1441. * size);
                    // Four-line orthogonal feedback delay network.
                    let a: [f32; 4] = std::array::from_fn(|i| {
                        p[25 + if i == 3 { 4 } else { i }].lp(
                            self.tank[i].read([1493., 1789., 2039., 2357.][i] * size),
                            0.28,
                        )
                    });
                    let sum = a.iter().sum::<f32>() * 0.5;
                    for i in 0..4 {
                        self.tank[i].push(
                            (y + [l, h, -l, -h][i] * 0.42) * 0.31
                                + (sum - a[i]) * (0.42 + 0.49 * k[23]),
                        )
                    }
                    let room = w[6] * k[24];
                    let (early, late) = if right_side {
                        (h, a[1] + a[3])
                    } else {
                        (l, a[0] + a[2])
                    };
                    x += room * (early * (1. - 0.65 * k[8]) + late * (0.35 + 1.5 * k[8]));
                }
                9..=32 => {
                    let i = block - 9;
                    let c = &mut self.smooth[i];
                    for j in 0..2 {
                        c[j] += 0.003 * (r.controls[i][j] * 0.01 - c[j]);
                    }
                    x = self.fx[i].tick(block, x, c[0], c[1], r.extra[i], right_side)
                }
                _ => unreachable!(),
            }
        }
        0.88 * sat(
            ((1. - w[7]) * x * (1. - 0.34 * w[3] * (r.order.contains(&3) as u8 as f32))
                + w[7] * dry)
                * k[9]
                * 1.65,
        )
    }
}
pub struct Engine {
    channels: [Channel; 2],
}
impl Engine {
    pub fn new(r: Rig) -> Self {
        Self {
            channels: std::array::from_fn(|_| Channel::new(r)),
        }
    }
    pub fn test_signal(&mut self) -> f32 {
        self.channels[0].test_signal()
    }
    #[cfg(test)]
    pub fn tick(&mut self, x: f32, r: &Rig) -> [f32; 2] {
        [
            self.channels[0].tick(x, r, false),
            self.channels[1].tick(x, r, true),
        ]
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rack {
    pub feel: Feel,
    pub lanes: [Rig; 3],
}
impl Rack {
    pub fn new(first: Rig) -> Self {
        let mut b = preset(13);
        b.enabled = false;
        let mut c = preset(14);
        c.enabled = false;
        Self {
            feel: Default::default(),
            lanes: [first, b, c],
        }
    }
    pub fn sync(&mut self) {
        let [o, t] = [self.lanes[0].k[9], self.lanes[0].k[10]];
        for r in &mut self.lanes {
            r.k[9] = o;
            r.k[10] = t;
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Impulses {
    pub ir: [Option<std::sync::Arc<Vec<f32>>>; 3],
    pub models: [Option<std::sync::Arc<crate::nam::Model>>; 3],
}
impl std::ops::Index<usize> for Impulses {
    type Output = Option<std::sync::Arc<Vec<f32>>>;
    fn index(&self, i: usize) -> &Self::Output {
        &self.ir[i]
    }
}
impl std::ops::IndexMut<usize> for Impulses {
    fn index_mut(&mut self, i: usize) -> &mut Self::Output {
        &mut self.ir[i]
    }
}
pub struct Mixer {
    front: feel::Front,
    amps: [Engine; 3],
    vol: [[f32; 2]; 3],
    active: [f32; 3],
    current: [Rig; 3],
    transition: [f32; 3],
}
impl Mixer {
    pub fn new(r: Rack, irs: Impulses) -> Self {
        let amps = std::array::from_fn(|i| {
            let mut e = Engine::new(r.lanes[i]);
            for c in &mut e.channels {
                c.definition.0 = r.feel.definition as f32 * 0.01;
                if let Some(model) = &irs.models[i] {
                    c.net = crate::nam::Net::new(model.clone());
                }
                c.ir = irs[i].clone().map(crate::ir::Cab::new)
            }
            e
        });
        Self {
            front: feel::Front::new(r.feel),
            amps,
            vol: [[0.; 2]; 3],
            active: [0.; 3],
            current: r.lanes,
            transition: [1.; 3],
        }
    }
    pub fn test_signal(&mut self) -> f32 {
        self.amps[0].test_signal()
    }
    pub fn tick(&mut self, x: f32, r: &Rack) -> [f32; 2] {
        let mut out = [0.; 2];
        let inputs = self.front.tick(x, r.feel);
        let mut sum = 0f32;
        for (i, lane) in r.lanes.iter().enumerate() {
            let active = &mut self.active[i];
            *active += 0.005 * ((lane.enabled as u8 as f32) - *active);
            if !lane.enabled && *active < 0.0001 {
                *active = 0.;
                continue;
            }
            sum += *active;
            // Briefly fade only the edited lane across topology changes. Other paths keep ringing.
            let old = &mut self.current[i];
            let fade = &mut self.transition[i];
            let changed = lane.order != old.order
                || lane.a != old.a
                || lane.c != old.c
                || lane.amp_on != old.amp_on
                || lane.cab_on != old.cab_on
                || lane.mic != old.mic
                || lane.neural != old.neural
                || lane.mic_b != old.mic_b
                || lane.invert_b != old.invert_b;
            if changed {
                *fade = (*fade - 1. / 96.).max(0.);
                if *fade == 0. {
                    *old = *lane
                }
            } else {
                *fade = (*fade + 1. / 192.).min(1.);
                let hp = old.hp + 0.002 * (lane.hp - old.hp);
                let lp = old.lp + 0.002 * (lane.lp - old.lp);
                let distance = old.distance + 0.002 * (lane.distance - old.distance);
                let edge_b = old.edge_b + 0.002 * (lane.edge_b - old.edge_b);
                let distance_b = old.distance_b + 0.002 * (lane.distance_b - old.distance_b);
                *old = *lane;
                old.edge_b = edge_b;
                old.distance_b = distance_b;
                old.hp = hp;
                old.lp = lp;
                old.distance = distance;
            }
            let sample: [f32; 2] = std::array::from_fn(|side| {
                let ch = &mut self.amps[i].channels[side];
                ch.feel = r.feel;
                ch.variance = [[0.71, -0.43], [-0.95, 0.59], [0.31, -0.82]][i][side];
                ch.tick(if old.bypass { x } else { inputs[side] }, old, side == 1) * *fade
            });
            let pan = lane.pan * 0.02 - 1.;
            for side in 0..2 {
                let gain = lane.level * 0.01 * (1. + if side == 0 { -pan } else { pan }).min(1.);
                let v = &mut self.vol[i][side];
                *v += 0.005 * (gain - *v);
                out[side] += sample[side] * *v * *active;
            }
        }
        out.map(|v| v / sum.max(1.))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rigs() {
        let now = std::time::Instant::now();
        for i in 0..=PRE.len() {
            let mut r = preset(i);
            if i == PRE.len() {
                r.on = [true; 7];
                r.k = [100.; 25];
                r.a = 3
            }
            let mut d = Engine::new(r);
            let mut peak = 0f32;
            let mut stereo = 0f32;
            for _ in 0..96000 {
                let x = d.test_signal();
                let [l, h] = d.tick(x, &r);
                assert!(l.abs() <= 0.881 && h.abs() <= 0.881);
                peak = peak.max(l.abs());
                stereo = stereo.max((l - h).abs())
            }
            println!("rig {i} peak {peak} stereo {stereo}");
            assert!(peak > 0.001);
            if r.on[6] {
                assert!(stereo > 0.001)
            }
        }
        println!("34 seconds of plucks in {:?}", now.elapsed());
    }
    #[test]
    fn pedals() {
        for i in 0..7 {
            let mut r = preset(0);
            r.on = [false; 7];
            let mut f = r;
            f.on[i] = true;
            let mut d = Engine::new(r);
            let mut e = Engine::new(f);
            let mut delta = 0f32;
            for _ in 0..96000 {
                let x = d.test_signal();
                delta += (d.tick(x, &r)[0] - e.tick(x, &f)[0]).abs()
            }
            assert!(delta > 0.001, "pedal {i}");
        }
    }
}
#[test]
fn compare() {
    let mut samples = vec![];
    for i in 0..AMPS.len() + PRE.len() {
        let mut r = if i < AMPS.len() {
            preset(8)
        } else {
            preset(i - AMPS.len())
        };
        if i < AMPS.len() {
            r.a = i;
            r.on = [false; 7]
        }
        let mut e = Engine::new(r);
        for _ in 0..5000 {
            e.tick(0., &r);
        }
        let mut energy = 0.;
        for _ in 0..96000 {
            let x = e.test_signal();
            let pair = e.tick(x, &r);
            energy += pair[0] * pair[0];
            for v in pair {
                samples.extend(v.to_le_bytes());
            }
        }
        println!(
            "{} {:.1} dB",
            if i < AMPS.len() {
                AMPS[i]
            } else {
                PRE[i - AMPS.len()]
            },
            10. * (energy / 96000.).log10()
        );
    }
    if let Ok(path) = std::env::var("VOLT_COMPARE") {
        std::fs::write(path, samples).unwrap()
    }
}

#[test]
fn dynamics() {
    let mut samples = Vec::new();
    for i in 12..16 {
        let r = preset(i);
        let mut levels = vec![];
        for strength in [0.25, 1.0] {
            let mut engine = Engine::new(r);
            for _ in 0..8000 {
                engine.tick(0., &r);
            }
            let mut energy = 0f32;
            for n in 0..120000 {
                let x = if n < 72000 {
                    engine.test_signal() * strength
                } else {
                    0.
                };
                let pair = engine.tick(x, &r);
                if n < 24000 {
                    energy += pair[0] * pair[0]
                }
                for y in pair {
                    assert!(y.is_finite() && y.abs() < 0.881);
                    samples.extend(y.to_le_bytes());
                }
            }
            levels.push(10. * (energy / 24000.).log10());
        }
        println!(
            "{} soft and hard {:?} delta {:.2}",
            PRE[i],
            levels,
            levels[1] - levels[0]
        );
        assert!(levels[1] > levels[0]);
    }
    if let Ok(path) = std::env::var("VOLT_DEMO") {
        std::fs::write(path, samples).unwrap()
    }
}

#[test]
fn routing() {
    let mut rig = preset(13);
    rig.on[2] = true;
    rig.on[5] = true;
    let mut other = rig;
    other.order = [0, 1, 7, 5, 8, 2, 3, 4, 6];
    let mut a = Engine::new(rig);
    let mut b = Engine::new(other);
    let mut delta = 0.;
    for _ in 0..48000 {
        let x = a.test_signal();
        delta += (a.tick(x, &rig)[0] - b.tick(x, &other)[0]).abs();
    }
    assert!(delta > 10.);
    let mut rack = Rack::new(rig);
    rack.lanes[0].pan = 0.;
    let mut m = Mixer::new(rack, Default::default());
    for _ in 0..4800 {
        let x = m.test_signal();
        assert_eq!(m.tick(x, &rack)[1], 0.)
    }
    rack.lanes[1] = other;
    rack.lanes[2] = preset(14);
    rack.lanes[2].mic = 2;
    rack.lanes[2].pan = 100.;
    let start = std::time::Instant::now();
    let mut right = 0.;
    for _ in 0..192000 {
        let x = m.test_signal();
        let out = m.tick(x, &rack);
        assert!(out.iter().all(|v| v.is_finite() && v.abs() < 0.881));
        right += out[1].abs();
    }
    println!("4 seconds of 3 paths {:?}", start.elapsed());
    assert!(right > 10.);
}

#[test]
fn all_stomps() {
    for id in 9..stomps::NAMES.len() {
        let mut r = preset(6);
        r.on = [false; 7];
        r.install(6, id);
        let mut dry = r;
        dry.set(id, false);
        let mut a = Engine::new(r);
        let mut b = Engine::new(dry);
        let mut delta = 0.;
        for n in 0..60000 {
            let input = if n < 45000 { a.test_signal() } else { 0. };
            let x = a.tick(input, &r);
            let y = b.tick(input, &dry);
            assert!(x.iter().all(|v| v.is_finite() && v.abs() < 0.881));
            delta += (x[0] - y[0]).abs();
        }
        println!("{} {delta}", stomps::NAMES[id]);
        assert!(delta > 0.01, "{}", stomps::NAMES[id]);
    }
}

#[test]
fn brown_dynamics() {
    let mut samples = Vec::new();
    let r = preset(1);
    for amp in [0.2, 0.55, 1.] {
        let mut engine = Engine::new(r);
        for _ in 0..6000 {
            engine.tick(0., &r);
        }
        let mut energy = 0.;
        for n in 0..96000 {
            let input = if n < 68000 {
                engine.test_signal() * amp
            } else {
                0.
            };
            let out = engine.tick(input, &r);
            energy += out[0] * out[0];
            for y in out {
                assert!(y.is_finite() && y.abs() < 0.881);
                samples.extend(y.to_le_bytes());
            }
        }
        println!(
            "Brown 78 input {amp} output {} dB",
            10. * (energy / 96000.).log10()
        );
    }
    if let Ok(path) = std::env::var("VOLT_BROWN") {
        std::fs::write(path, samples).unwrap()
    }
}

#[test]
fn studio79_balance() {
    for id in [16, 17] {
        let rack = Rack::new(preset(id));
        let mut mixer = Mixer::new(rack, Default::default());
        let mut samples = Vec::new();
        let mut power = [0_f64; 2];
        let mut cross = 0.;
        for amp in [0.2, 0.55, 1.] {
            for n in 0..96000 {
                let x = mixer.test_signal() * amp;
                let y = mixer.tick(if n < 68000 { x } else { 0. }, &rack);
                for i in 0..2 {
                    assert!(y[i].is_finite() && y[i].abs() < 0.881);
                    samples.extend(y[i].to_le_bytes());
                    power[i] += (y[i] * y[i]) as f64;
                }
                cross += (y[0] * y[1]) as f64;
            }
        }
        let diff = 10. * (power[0] / power[1]).log10();
        let corr = cross / (power[0] * power[1]).sqrt();
        println!("Preset {id}: {diff} dB spread, correlation {corr}");
        if let Ok(path) = std::env::var("VOLT_STUDIO") {
            std::fs::write(format!("{path}{id}.raw"), samples).unwrap();
        }
        if id == 17 {
            assert!((12.0..14.0).contains(&diff) && (0.55..0.9).contains(&corr))
        } else {
            assert!(diff.abs() < 1.)
        }
    }
}
#[test]
fn bass_path() {
    let rig = preset(18);
    let mut e = Engine::new(rig);
    let mut raw = Vec::new();
    let mut energy = [0.; 2];
    let mut cross = [0.; 2];
    for n in 0..96000 {
        let p = n as f32 * std::f32::consts::TAU * 41.2035 / 48000.;
        let y = e.tick(0.13 * (2. * p).sin(), &rig)[0];
        if n > 24000 {
            for j in 0..2 {
                let t = p * (j + 1) as f32;
                energy[j] += y * t.sin();
                cross[j] += y * t.cos();
            }
        }
    }
    assert!(energy[0].hypot(cross[0]) > 10. * energy[1].hypot(cross[1]));
    if let Ok(path) = std::env::var("VOLT_BASS") {
        for sweep in [50., 0., 100.] {
            let mut r = rig;
            r.controls[23][0] = sweep;
            let mut engine = Engine::new(r);
            for _ in 0..96000 {
                let x = engine.test_signal();
                raw.extend(engine.tick(x, &r)[0].to_le_bytes());
            }
        }
        std::fs::write(path, raw).unwrap();
    }
}
#[test]
fn neural_mics() {
    let mut sample = Vec::new();
    let mut takes = vec![];
    let start = std::time::Instant::now();
    for blend in [0., 100., 32., 50.] {
        let mut r = preset(19);
        r.blend = blend;
        if blend == 50. {
            r.mic_b = r.mic;
            r.distance_b = r.distance;
            r.edge_b = r.k[6];
            r.invert_b = true;
        }
        let mut dsp = Engine::new(r);
        let mut take = Vec::new();
        for n in 0..96000 {
            let input = dsp.test_signal();
            let y = dsp.tick(if n < 70000 { input } else { 0. }, &r);
            assert!(y.iter().all(|v| v.is_finite() && v.abs() < 0.881));
            take.push(y[0]);
            if blend != 50. {
                for v in y {
                    sample.extend(v.to_le_bytes());
                }
            }
        }
        takes.push(take);
    }
    println!("8 s stereo neural + cab render {:?}", start.elapsed());
    assert!(takes[3].iter().all(|v| v.abs() < 1e-6));
    for (a, b) in [(0, 1), (1, 2), (0, 2)] {
        assert!(
            takes[a]
                .iter()
                .zip(&takes[b])
                .map(|(x, y)| (x - y).abs())
                .sum::<f32>()
                > 10.
        );
    }
    if let Ok(path) = std::env::var("VOLT_MICS") {
        std::fs::write(path, sample).unwrap();
    }
}

#[test]
fn acoustic_flight_time() {
    for d in [0., 0.5, 1.] {
        let mut air = AirPath::default();
        let data: Vec<_> = (0..200)
            .map(|i| air.tick(if i == 0 { 1. } else { 0. }, 3, 0.2, d))
            .collect();
        let peak = data.iter().position(|v| v.abs() > 0.45).unwrap();
        assert_eq!(peak, (d * 28.).round() as usize);
        assert!(data[peak + 12..].iter().any(|v| v.abs() > 0.01));
    }
}
#[test]
fn power_recovery() {
    let mut stage = OutputStage::default();
    assert_eq!(stage.grid(0.2, 0.83), 0.);
    for _ in 0..1000 {
        stage.grid(2., 0.83);
    }
    let loaded = stage.grid(0., 0.83);
    assert!(loaded > 0.9);
    for _ in 0..2640 {
        stage.grid(0., 0.83);
    }
    assert!((stage.grid(0., 0.83) / loaded - 0.3679).abs() < 0.01);
    assert_eq!(stage.grid(2., 0.), 0.);
}

#[test]
fn definition_separation() {
    // Non-harmonically related test tones. Project onto complete cycles after
    // filter settling so the bass harmonics do not leak into the upper bin.
    fn ratio(head: usize, definition: u8) -> f32 {
        let mut r = preset(8);
        r.a = head;
        r.on = [false; 7];
        r.extra.fill(false);
        r.k[0] = 62.;
        let mut rack = Rack::new(r);
        rack.feel.definition = definition;
        let mut m = Mixer::new(rack, Impulses::default());
        let mut bins = [[0f64; 2]; 2];
        for i in 0..14400 {
            let t = i as f64 * std::f64::consts::TAU / 48000.;
            let phases = [80. * t, 530. * t];
            let input = 0.095 * phases[0].sin() + 0.022 * phases[1].sin();
            let y = m.tick(input as f32, &rack)[0] as f64;
            if i >= 4800 {
                for (b, phase) in bins.iter_mut().zip(phases) {
                    b[0] += y * phase.cos();
                    b[1] += y * phase.sin();
                }
            }
        }
        let [lo, hi] = bins.map(|b| b[0].hypot(b[1]));
        (20. * (hi / lo).log10()) as f32
    }
    let mut changes = vec![];
    for head in [0, 2, 3, 4, 5, 6, 7, 11, 16, 23, 24, 25, 26, 29, 37] {
        let change = ratio(head, 62) - ratio(head, 0);
        println!("{} {change:.2} dB", AMPS[head]);
        assert!(change.is_finite());
        changes.push(change);
    }
    changes.sort_by(f32::total_cmp);
    assert!(changes[changes.len()/2] > 0.);
}
