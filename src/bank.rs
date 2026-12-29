use super::*;
// Head, cabinet, six amp controls, mic edge, then [effect, control A, control B].
type Patch = ([u8; 9], &'static [[u8; 3]]);
const PATCHES: [Patch; PRE.len() - 20] = [
    // 20 Laiho / Lake Rack
    (
        [12, 2, 58, 45, 80, 61, 54, 54, 32],
        &[[0, 23, 22], [9, 29, 44]],
    ),
    // 21 Laiho / Ice Lead
    (
        [12, 3, 65, 47, 84, 58, 51, 59, 38],
        &[[9, 22, 47], [4, 19, 24], [5, 37, 19], [6, 41, 13]],
    ),
    // 22 Laiho / JVM Rhythm
    (
        [13, 2, 51, 68, 100, 59, 47, 56, 33],
        &[[0, 28, 16], [9, 19, 48]],
    ),
    // 23 Laiho / JVM Solo
    (
        [13, 3, 59, 61, 96, 58, 53, 62, 39],
        &[[9, 26, 45], [4, 14, 19], [5, 42, 21], [28, 49, 15]],
    ),
    // 24 Laiho / Drop B
    (
        [13, 5, 47, 55, 88, 61, 58, 65, 27],
        &[[0, 35, 13], [11, 12, 62]],
    ),
    // 25 Death / Early Stack
    (
        [2, 2, 72, 56, 39, 61, 53, 52, 37],
        &[[0, 18, 20], [12, 32, 46]],
    ),
    // 26 Death / Individual
    ([14, 2, 75, 68, 30, 55, 51, 57, 33], &[[0, 17, 26]]),
    // 27 Death / Symbolic
    ([14, 5, 69, 63, 42, 61, 48, 53, 40], &[[0, 23, 19]]),
    // 28 Death / Human Lead
    ([14, 3, 73, 59, 54, 53, 46, 59, 45], &[[5, 27, 12]]),
    // 29 Death / Last Control
    (
        [14, 2, 64, 58, 47, 67, 58, 55, 30],
        &[[0, 26, 15], [31, 54, 48]],
    ),
    // 30 Korn / Munky Rect
    ([15, 4, 58, 67, 32, 52, 45, 60, 46], &[[0, 18, 19]]),
    // 31 Korn / Head Rect
    (
        [15, 2, 62, 57, 39, 61, 56, 55, 32],
        &[[0, 23, 23], [9, 13, 52]],
    ),
    // 32 Korn / Iron Low
    ([16, 4, 56, 67, 46, 53, 42, 57, 40], &[[0, 25, 14]]),
    // 33 Korn / Requiem ABC
    ([15, 4, 53, 62, 40, 56, 46, 59, 42], &[[0, 19, 19]]),
    // 34 Korn / Clean Swirl
    (
        [8, 1, 32, 56, 48, 58, 48, 57, 42],
        &[[1, 45, 49], [19, 24, 48], [26, 34, 21], [6, 63, 23]],
    ),
    // 35 Korn / Filter Grind
    (
        [15, 4, 53, 60, 42, 58, 50, 54, 37],
        &[[16, 69, 73], [18, 31, 39], [5, 23, 13]],
    ),
    // 36 Yngwie / Mk II 50
    ([17, 3, 52, 41, 69, 65, 51, 74, 40], &[[12, 15, 58]]),
    // 37 Yngwie / Rising
    (
        [17, 3, 62, 42, 74, 62, 53, 78, 35],
        &[[12, 19, 53], [25, 31, 19], [6, 48, 15]],
    ),
    // 38 Yngwie / YJM Stack
    (
        [5, 2, 54, 44, 66, 64, 54, 78, 39],
        &[[0, 15, 25], [12, 18, 55], [5, 41, 13]],
    ),
    // 39 Yngwie / Concert
    (
        [17, 3, 56, 43, 70, 60, 55, 73, 36],
        &[[12, 21, 54], [4, 18, 16], [25, 41, 23], [28, 56, 17]],
    ),
    // 40 Lynch / Slow Neon
    (
        [18, 0, 42, 61, 48, 47, 34, 85, 58],
        &[[20, 42, 58], [27, 69, 39]],
    ),
    // 41 Lynch / BlueBob
    (
        [18, 1, 56, 64, 63, 39, 42, 41, 61],
        &[[3, 53, 35], [21, 31, 32], [24, 26, 31]],
    ),
    // 42 Lynch / Big Dream
    (
        [18, 1, 39, 55, 51, 49, 36, 53, 57],
        &[[15, 33, 47], [20, 34, 43], [25, 58, 44], [6, 82, 43]],
    ),
    // 43 Lynch / Black Lodge
    (
        [18, 0, 34, 56, 49, 43, 31, 66, 62],
        &[[32, 0, 46], [21, 22, 29], [26, 54, 38], [6, 92, 61]],
    ),
    // 44 Lynch / Night Radio
    (
        [18, 1, 52, 49, 68, 42, 39, 36, 59],
        &[[15, 56, 42], [30, 18, 14], [25, 49, 36], [28, 65, 37]],
    ),
    // 45 Vai / Crossroads
    ([19, 2, 61, 48, 65, 61, 51, 58, 33], &[[6, 43, 12]]),
    // 46 Vai / Blue Powder
    (
        [19, 1, 47, 47, 62, 57, 49, 61, 42],
        &[[1, 42, 43], [4, 21, 21], [5, 46, 22], [28, 58, 17]],
    ),
    // 47 Vai / Roth JMP
    (
        [31, 3, 60, 49, 64, 62, 58, 64, 32],
        &[[0, 15, 24], [6, 39, 14]],
    ),
    // 48 Vai / Whitesnake
    (
        [28, 2, 58, 52, 63, 60, 54, 56, 36],
        &[[9, 13, 47], [26, 37, 17], [6, 44, 12]],
    ),
    // 49 Vai / Pink Lead
    (
        [28, 3, 65, 47, 72, 55, 47, 58, 42],
        &[[5, 45, 24], [28, 55, 17]],
    ),
    // 50 Vai / Passion Rack
    (
        [31, 2, 51, 51, 70, 57, 50, 58, 40],
        &[[12, 13, 47], [4, 17, 18], [26, 47, 22], [6, 55, 17]],
    ),
    // 51 Vai / Universe
    (
        [31, 4, 54, 52, 60, 61, 53, 55, 35],
        &[[0, 22, 24], [12, 16, 53], [5, 38, 14]],
    ),
    // 52 Vai / Ecstasy
    (
        [29, 2, 62, 56, 66, 55, 48, 64, 46],
        &[[5, 41, 18], [6, 53, 16]],
    ),
    // 53 Vai / Fire Garden
    (
        [29, 3, 57, 48, 68, 62, 56, 62, 39],
        &[[9, 21, 46], [18, 32, 28], [28, 45, 16]],
    ),
    // 54 Vai / Legacy Clean
    (
        [0, 1, 35, 49, 57, 61, 47, 62, 38],
        &[[1, 33, 43], [4, 16, 35], [6, 59, 28]],
    ),
    // 55 Vai / Legacy I
    (
        [20, 2, 60, 49, 71, 56, 45, 60, 45],
        &[[5, 43, 21], [6, 54, 18]],
    ),
    // 56 Vai / Legacy III
    (
        [20, 5, 53, 53, 65, 60, 51, 58, 35],
        &[[12, 12, 52], [26, 39, 16], [28, 49, 16]],
    ),
    // 57 Vai / Jemini
    (
        [20, 2, 49, 48, 67, 59, 51, 55, 37],
        &[[12, 26, 49], [18, 29, 36], [5, 42, 18]],
    ),
    // 58 Vai / Synergy Blue
    (
        [21, 1, 37, 48, 51, 64, 52, 58, 32],
        &[[4, 17, 24], [26, 46, 23], [6, 55, 24]],
    ),
    // 59 Vai / Synergy Red
    (
        [22, 2, 61, 50, 66, 58, 49, 61, 39],
        &[[5, 45, 21], [6, 55, 19]],
    ),
    // 60 Vai / B-MAN
    (
        [30, 1, 47, 57, 57, 59, 46, 61, 46],
        &[[1, 29, 41], [27, 48, 22]],
    ),
    // 61 Vai / Inviolate
    (
        [22, 5, 58, 49, 67, 61, 52, 58, 34],
        &[[9, 13, 47], [4, 13, 18], [26, 48, 24], [6, 61, 20]],
    ),
    // 62 Vai / Hydra FX
    (
        [22, 2, 51, 47, 62, 60, 52, 56, 44],
        &[[12, 17, 51], [32, 100, 22], [19, 22, 21], [26, 51, 16]],
    ),
    // 63 Modern / Vector
    (
        [23, 5, 51, 47, 57, 62, 52, 68, 31],
        &[[0, 34, 12], [11, 8, 56]],
    ),
    // 64 Modern / Low F sharp
    (
        [25, 4, 46, 56, 58, 57, 48, 55, 34],
        &[[0, 31, 12], [9, 14, 44]],
    ),
    // 65 Modern / Drift 6L6
    (
        [24, 2, 54, 52, 57, 62, 49, 54, 38],
        &[[0, 27, 17], [11, 9, 54]],
    ),
    // 66 Modern / Atlas V
    ([26, 5, 57, 41, 48, 66, 54, 55, 39], &[[0, 22, 16]]),
    // 67 Modern / Glass Tap
    (
        [27, 0, 41, 41, 58, 66, 51, 63, 29],
        &[[1, 48, 49], [26, 38, 17], [28, 48, 22]],
    ),
    // 68 Modern / Wide Clean
    (
        [27, 1, 36, 51, 48, 59, 50, 37, 39],
        &[[1, 33, 55], [4, 18, 41], [26, 45, 32], [6, 77, 43]],
    ),
    // 69 Modern / Fluid Lead
    (
        [26, 2, 65, 47, 64, 59, 49, 61, 38],
        &[[9, 15, 53], [5, 44, 21], [6, 55, 18]],
    ),
    // 70 Zeppelin / Small Box
    (
        [32, 0, 59, 49, 59, 63, 54, 68, 42],
        &[[24, 15, 15], [6, 32, 13]],
    ),
    // 71 Zeppelin / Royal Hall
    ([33, 3, 62, 54, 65, 61, 48, 78, 38], &[[6, 54, 21]]),
    // 72 Zeppelin / Fuzz
    (
        [32, 1, 43, 48, 61, 54, 47, 57, 45],
        &[[3, 42, 46], [25, 24, 16]],
    ),
    // 73 Zeppelin / Echo
    (
        [5, 3, 47, 49, 61, 62, 57, 73, 38],
        &[[9, 19, 49], [25, 56, 41], [6, 62, 19]],
    ),
    // 74 Zeppelin / Twelve
    (
        [35, 1, 31, 51, 51, 66, 64, 61, 35],
        &[[1, 27, 38], [4, 19, 23], [28, 49, 19]],
    ),
    // 75 Hendrix / Wind
    (
        [34, 3, 36, 52, 54, 64, 48, 62, 51],
        &[[18, 19, 51], [27, 43, 18]],
    ),
    // 76 Hendrix / Fuzz
    (
        [34, 3, 57, 46, 62, 55, 54, 69, 44],
        &[[3, 49, 45], [6, 42, 13]],
    ),
    // 77 Hendrix / Wah
    (
        [34, 3, 54, 43, 64, 61, 52, 63, 42],
        &[[17, 38, 60], [3, 36, 44], [18, 26, 34]],
    ),
    // 78 Hendrix / Octave
    (
        [34, 3, 46, 44, 61, 60, 49, 65, 47],
        &[[14, 68, 45], [25, 27, 13]],
    ),
    // 79 Hendrix / Vibe
    (
        [34, 1, 41, 54, 56, 57, 46, 68, 51],
        &[[18, 28, 62], [21, 21, 24], [6, 49, 19]],
    ),
    // 80 Tool / Silver AB
    ([16, 2, 56, 56, 65, 54, 48, 59, 36], &[[0, 16, 24]]),
    // 81 Tool / Super Bass
    ([33, 3, 68, 60, 61, 56, 50, 71, 42], &[[9, 16, 48]]),
    // 82 Tool / Blue Drive
    (
        [16, 4, 57, 59, 65, 58, 47, 59, 35],
        &[[0, 21, 21], [6, 23, 10]],
    ),
    // 83 Tool / Delay
    (
        [16, 2, 43, 53, 62, 58, 47, 55, 44],
        &[[19, 18, 24], [5, 48, 32], [6, 49, 15]],
    ),
    // 84 Tool / Pitch
    (
        [16, 2, 51, 53, 63, 59, 48, 57, 38],
        &[[32, 50, 100], [5, 39, 15]],
    ),
    // 85 Acoustic / Spruce
    (
        [35, 0, 34, 48, 48, 66, 62, 67, 34],
        &[[1, 34, 43], [6, 46, 16]],
    ),
    // 86 Acoustic / Cedar
    (
        [35, 0, 42, 62, 54, 48, 44, 64, 41],
        &[[1, 22, 41], [28, 36, 14]],
    ),
    // 87 Acoustic / Piezo
    (
        [35, 0, 28, 42, 42, 62, 68, 70, 27],
        &[[31, 45, 63], [6, 35, 11]],
    ),
    // 88 Acoustic / Finger
    (
        [35, 0, 44, 53, 60, 58, 53, 68, 39],
        &[[1, 45, 49], [28, 47, 21]],
    ),
    // 89 Acoustic / Stage
    (
        [35, 0, 32, 42, 57, 62, 52, 64, 31],
        &[[1, 38, 46], [4, 18, 24], [26, 34, 14], [6, 55, 20]],
    ),
    // 90 Moore / Blues
    (
        [36, 2, 49, 50, 71, 55, 42, 67, 46],
        &[[12, 28, 43], [5, 42, 19], [28, 56, 18]],
    ),
    // 91 Moore / Paris
    (
        [36, 3, 62, 53, 64, 56, 48, 73, 41],
        &[[9, 24, 46], [5, 39, 18], [6, 51, 16]],
    ),
    // 92 Moore / Green
    ([36, 1, 33, 51, 65, 58, 43, 65, 54], &[[27, 40, 19]]),
    // 93 Moore / Rock
    (
        [31, 3, 62, 48, 66, 63, 54, 60, 38],
        &[[11, 19, 57], [26, 38, 14]],
    ),
    // 94 Moore / Sustain
    (
        [36, 2, 57, 49, 74, 52, 46, 64, 46],
        &[[1, 23, 32], [12, 24, 49], [5, 47, 23], [6, 44, 13]],
    ),
    // 95 Jazz / Archtop
    (
        [37, 0, 42, 62, 59, 36, 27, 62, 63],
        &[[1, 21, 36], [27, 36, 12]],
    ),
    // 96 Jazz / Club
    ([37, 1, 47, 57, 62, 45, 31, 66, 56], &[[6, 43, 19]]),
    // 97 Jazz / Chorus
    (
        [37, 1, 33, 53, 51, 58, 48, 66, 45],
        &[[4, 19, 42], [6, 47, 16]],
    ),
    // 98 Jazz / Fusion
    (
        [20, 1, 32, 49, 68, 48, 39, 56, 51],
        &[[1, 32, 41], [5, 41, 21], [28, 48, 17]],
    ),
    // 99 Jazz / Hollow
    (
        [37, 0, 36, 61, 66, 39, 32, 64, 65],
        &[[1, 26, 42], [24, 13, 14]],
    ),
    // 100 BB King / Lucille
    ([38, 1, 47, 55, 65, 58, 49, 61, 44], &[[27, 37, 15]]),
    // 101 BB King / Memphis
    ([38, 1, 58, 51, 68, 59, 53, 65, 40], &[[6, 37, 14]]),
    // 102 BB King / Twin
    ([0, 1, 49, 49, 61, 59, 51, 65, 43], &[[27, 42, 21]]),
    // 103 BB King / Regal
    (
        [30, 0, 45, 56, 67, 62, 50, 67, 40],
        &[[24, 14, 12], [6, 45, 18]],
    ),
    // 104 BB King / Late Set
    (
        [38, 1, 37, 59, 62, 49, 39, 65, 55],
        &[[1, 18, 35], [27, 33, 13]],
    ),
    // 105 Pantera / Cowboys
    ([4, 5, 56, 58, 30, 65, 56, 56, 36], &[[0, 24, 15]]),
    // 106 Pantera / Vulgar
    ([39, 5, 59, 63, 23, 64, 55, 55, 39], &[[0, 31, 12]]),
    // 107 Pantera / Far Beyond
    ([4, 4, 62, 64, 25, 61, 56, 54, 42], &[[0, 29, 14]]),
    // 108 Pantera / Squeal
    (
        [39, 5, 54, 58, 37, 64, 53, 56, 35],
        &[[0, 19, 17], [32, 50, 100], [5, 31, 14]],
    ),
    // 109 Pantera / Clean
    (
        [38, 1, 32, 52, 43, 66, 52, 66, 43],
        &[[1, 34, 43], [4, 19, 38], [26, 39, 17], [6, 54, 17]],
    ),
    // 110..114 Animals as Leaders inspired rigs
    ([24, 2, 60, 55, 74, 51, 40, 61, 38],
     &[[0, 17, 26], [28, 32, 5]]),
    ([25, 4, 53, 49, 73, 58, 48, 62, 33],
     &[[0, 27, 16]]),
    ([26, 3, 68, 51, 79, 52, 39, 57, 48],
     &[[1, 24, 39], [9, 9, 48], [5, 39, 16], [28, 57, 14]]),
    ([27, 1, 52, 39, 61, 65, 53, 65, 29],
     &[[1, 42, 51], [2, 13, 55], [6, 32, 8]]),
    ([29, 2, 62, 44, 68, 55, 42, 58, 42],
     &[[9, 14, 42], [4, 12, 14], [26, 48, 23], [28, 67, 19]]),
];
pub const AAL: std::ops::RangeInclusive<usize> = 110..=114;
pub const TOOL: usize = 80;
pub const STACK: usize = 33;
pub fn tags(i: usize) -> &'static str {
    match i {
        110..=114 => "Animals as Leaders Tosin Abasi Javier Reyes extended range 8 string prog djent silky",
        0 | 105..=109 => "Dimebag Darrell Pantera Randall",
        70..=74 => "Led Zeppelin Zepellin Jimmy Page",
        75..=79 => "Jimi Jimmy Hendrix",
        80..=84 => "Tool Adam Jones",
        85..=89 => "electric acoustic electro acoustic",
        90..=94 => "Gary Garry Moore",
        95..=99 => "jazz",
        100..=104 => "BB King B.B. King",
        20..=24 => "Alexi Laiho Children of Bodom COB",
        25..=29 => "Death Chuck Schuldiner",
        30..=35 => "Korn nu metal seven string",
        36..=39 => "Yngwie Malmsteen Malmsteem DOD neoclassical",
        40..=44 => "David Lynch cinematic experimental",
        45..=62 => "Steve Vai",
        63 => "Periphery Misha Mansoor djent",
        64 => "extended range djent 8 string",
        65 => "metalcore",
        66 | 69 => "Mesa Mark",
        67 | 68 => "ambient tapping",
        _ => "",
    }
}
pub fn info(i: usize) -> String {
    if i < 20 {
        return PRE[i].into();
    }
    let (a, fx) = PATCHES[i - 20];
    let chain = fx
        .iter()
        .map(|f| stomps::NAMES[f[0] as usize])
        .collect::<Vec<_>>()
        .join(" / ");
    format!(
        "{} · {} · {} · {}",
        AMPS[a[0] as usize], DESC[a[0] as usize], CABS[a[1] as usize], chain
    )
}
pub(super) fn build(i: usize) -> Rig {
    let (a, fx) = PATCHES[i - 20];
    let mut r = preset(6);
    r.mic = 0;
    r.distance = 0.;
    r.k[24] = 18.;
    r.a = a[0] as usize;
    r.c = a[1] as usize;
    for (k, v) in r.k.iter_mut().zip(&a[2..]) {
        *k = *v as f32;
    }
    r.on = [false; 7];
    let (mut pre, mut post) = (0, 6);
    for &[id, left, right] in fx {
        let id = id as usize;
        let slot = if matches!(id,4..=6|18..=30) {
            post += 1;
            post - 1
        } else {
            pre += 1;
            pre - 1
        };
        r.install(slot, id);
        *r.param(id, 0) = left as f32;
        *r.param(id, 1) = right as f32;
    }
    r.hp = match i {
        24 | 30..=35 | 43 | 64 => 38.,
        36..=39 => 86.,
        _ => 62.,
    };
    r.lp = match i {
        40..=44 => 6100.,
        25..=29 => 9600.,
        63..=66 => 8000.,
        _ => 8700.,
    };
    r.blend = match i {
        20..=24 => 13.,
        30..=35 => 29.,
        40..=44 => 47.,
        45..=62 => 22.,
        _ => 0.,
    };
    r.distance_b = 6.;
    if (40..=44).contains(&i) {
        r.mic = 1;
        r.mic_b = 2;
        r.distance = 27.;
        r.distance_b = 52.;
    }
    match i {
        110..=114 => {
            let (hp, lp, ribbon) = match i {
                110 => (43., 7100., 15.),
                111 => (38., 8200., 10.),
                112 => (59., 6550., 35.),
                113 => (53., 9800., 12.),
                _ => (74., 6700., 39.),
            };
            r.hp = hp;
            r.lp = lp;
            r.blend = ribbon;
            r.edge_b = 59.;
            r.distance_b = if i <= 112 { r.distance } else { 9. };
            r.k[24] = if i == 114 { 23. } else { 8. };
        }
        74 | 85..=89 => r.cab_on = false,
        75 | 77 | 79 => {
            let j = r.order.iter().position(|&id| id == 18).unwrap();
            r.order[j] = r.order[3];
            r.order[3] = 18;
        }
        80..=84 => {
            r.hp = 49.;
            r.blend = 21.;
        }
        90..=94 => {
            r.blend = 24.;
            r.lp = 7500.;
        }
        95..=99 => {
            r.mic = 1;
            r.lp = 6200.;
        }
        105..=108 => {
            r.hp = 57.;
            r.lp = 8300.;
            r.blend = 12.;
        }
        _ => {}
    }
    r
}
pub fn animals(i: usize) -> Rack {
    debug_assert!(AAL.contains(&i));
    let mut rack = Rack::new(build(i));
    // Match the five rigs using the same two-second test pluck, after effects.
    rack.lanes[0].level = [46., 54., 43., 39., 54.][i - 110];
    rack.sync();
    rack
}
pub fn tool() -> Rack {
    let mut rack = Rack::new(build(TOOL));
    rack.lanes[1] = build(81);
    rack.lanes[1].level = 85.;
    rack.lanes[0].pan = 46.;
    rack.lanes[1].pan = 54.;
    rack
}
pub fn stack() -> Rack {
    let mut a = build(STACK);
    let mut b = build(32);
    let mut c = build(47);
    a.level = 100.;
    b.level = 84.;
    c.level = 72.;
    b.pan = 40.;
    c.pan = 60.;
    c.set(6, false);
    Rack {
        feel: Default::default(),
        lanes: [a, b, c],
    }
}

#[test]
fn audition() {
    let mut buffer = Vec::new();
    for index in [
        70, 71, 76, 77, 80, 83, 85, 86, 90, 95, 97, 100, 105, 106, 108, 109,
    ] {
        let rack = if index == TOOL {
            tool()
        } else if index == STACK {
            stack()
        } else {
            Rack::new(build(index))
        };
        let mut mix = Mixer::new(rack, Impulses::default());
        let mut power = 0.;
        for n in 0..96000 {
            let signal = mix.test_signal();
            for y in mix.tick(signal, &rack) {
                assert!(y.is_finite() && y.abs() < 0.89);
                power += y * y;
                let fade = (n.min(95999 - n) as f32 / 960.).min(1.);
                buffer.extend(((y * fade * 32767.).round() as i16).to_le_bytes());
            }
        }
        assert!(power > 0.1);
        println!("{} {:.1} dB", PRE[index], 10. * (power / 192000.).log10());
    }
    if let Ok(path) = std::env::var("VOLT_ARTISTS") {
        std::fs::write(path, buffer).unwrap();
    }
}

#[test]
fn animals_playback() {
    let mut buffer = Vec::new();
    for i in AAL {
        let rack = animals(i);
        assert!(rack.lanes[0].enabled);
        assert!(!rack.lanes[1].enabled);
        assert!(!rack.lanes[2].enabled);
        let mut mix = Mixer::new(rack, Impulses::default());
        let mut power = 0.;
        let mut peak = 0f32;
        for n in 0..96000 {
            let signal = mix.test_signal();
            for y in mix.tick(signal, &rack) {
                assert!(y.is_finite() && y.abs() < 0.89);
                power += y * y;
                peak = peak.max(y.abs());
                let fade = (n.min(95999 - n) as f32 / 480.).min(1.);
                buffer.extend(((y * fade * 32767.).round() as i16).to_le_bytes());
            }
        }
        assert!(power > 0.1);
        println!("{} {:.1} dB RMS, peak {:.3}", PRE[i], 10. * (power / 192000.).log10(), peak);
    }
    if let Ok(path) = std::env::var("VOLT_AAL_PREVIEW") {
        std::fs::write(path, buffer).unwrap();
    }
}
