use super::*;
const CAB_START: usize = NAMES.len() + AMPS.len();
const RIG_START: usize = CAB_START + CABS.len();
const AMP_END: usize = CAB_START - 1;
const CAB_END: usize = RIG_START - 1;
pub(super) const AMBER: Color32 = rgb(255, 172, 83);
const PANEL: Color32 = rgb(32, 33, 36);
pub(super) const INK: Color32 = rgb(13, 14, 16);
fn enamel(i: usize) -> Color32 {
    let c = COLORS[i];
    rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
pub(super) fn shade(c: Color32, t: f32) -> Color32 {
    rgb(
        (c.r() as f32 * t) as u8,
        (c.g() as f32 * t) as u8,
        (c.b() as f32 * t) as u8,
    )
}
fn trim(c: Color32) -> Color32 {
    if c.g() > 138 || c.r() > 215 && c.g() > 95 {
        INK
    } else {
        FG
    }
}
impl Canvas<'_> {
    fn bevel(&self, x: f32, y: f32, w: f32, h: f32, c: Color32) {
        self.boxx(x + 2., y + 4., w, h, 5, Color32::from_black_alpha(110));
        self.boxx(x, y, w, h, 5, shade(c, 0.54));
        self.boxx(x + 1., y + 1., w - 2., h - 5., 4, shade(c, 1.23));
        self.boxx(x + 2., y + 3., w - 4., h - 8., 3, c);
    }
    fn screw(&self, x: f32, y: f32, r: f32) {
        self.dot(x, y, r + 1., INK);
        self.dot(x, y, r, rgb(144, 144, 141));
        self.line(
            x - r * 0.68,
            y + r * 0.52,
            x + r * 0.68,
            y - r * 0.52,
            1.4,
            PLATE,
        )
    }
    fn mini(&self, x: f32, y: f32, i: usize, scale: f32) {
        let c = enamel(i);
        let v = Canvas {
            ui: self.ui,
            s: self.s * scale,
            o: self.pt(x, y),
        };
        v.bevel(-18., -26., 36., 52., c);
        v.material(6, -16., -23., 32., 44., c);
        if i % 3 == 1 {
            v.boxx(-12., -8., 24., 6., 1, shade(c, 0.68));
        }
        if i % 3 == 2 {
            for a in [-12., 11.] {
                v.line(a, -7., a, 18., 1., shade(c, 0.62));
            }
        }
        if i % 3 == 0 {
            v.boxx(-15., 2., 30., 17., 2, shade(c, 0.47))
        }
        for a in [-8., 8.] {
            v.material(4, a - 5.8, -19.8, 11.6, 11.6, FG);
            v.line(a, -14., a + 1.5, -18., 1.4, FG)
        }
        v.line(-10., -3., 10., -3., 1., trim(c));
        v.dot(0., 4., 2., rgb(240, 67, 39));
        v.dot(0., 14., 4.7, INK);
        v.material(5, -4., 9., 8., 8., FG);
    }
    fn floor(&self) {
        self.material(0, 0., 62., 946., 413., Color32::WHITE);
    }
    fn amp(&self, r: &mut Rig, model: &str) {
        let c = if r.neural {
            rgb(140, 193, 188)
        } else {
            finish::alloy(r.a)
        };
        let body = match r.a {
            1 | 5 => rgb(252, 207, 166),
            8 | 10 => rgb(217, 222, 235),
            _ => rgb(172, 174, 183),
        };
        let face = if r.neural {
            c
        } else if matches!(r.a, 3 | 4 | 7 | 9 | 11) {
            shade(c, 0.42)
        } else {
            c
        };
        let light = face.g() > 120;
        let ink = if light { rgb(31, 25, 19) } else { FG };
        for n in 0..14 {
            self.boxx(
                30. + n as f32,
                414. + n as f32,
                886. - n as f32 * 2.,
                38. - n as f32 * 1.6,
                18,
                Color32::from_black_alpha(32),
            );
        }
        for x in [103., 749.] {
            self.boxx(x, 410., 94., 31., 6, INK);
            self.line(x + 3., 434., x + 91., 434., 2., LINE);
        }
        self.boxx(346., 86., 254., 46., 16, INK);
        self.boxx(351., 88., 244., 21., 10, rgb(79, 75, 69));
        self.boxx(352., 90., 242., 18., 10, rgb(30, 28, 26));
        self.line(373., 93., 573., 93., 1., rgb(133, 118, 92));
        for x in [318., 565.] {
            self.bevel(x, 99., 64., 28., rgb(105, 103, 97));
        }
        self.boxx(41., 108., 866., 323., 18, rgb(7, 7, 9));
        self.boxx(43., 109., 860., 316., 15, rgb(118, 115, 113));
        self.boxx(44., 111., 858., 313., 14, rgb(33, 32, 32));
        self.material(3, 49., 116., 848., 301., body);
        for (x, dx) in [(46f32, 1.), (900., -1.)] {
            for (y, dy) in [(113f32, 1.), (420., -1.)] {
                self.boxx(
                    x.min(x + dx * 35.),
                    y.min(y + dy * 35.),
                    35.,
                    35.,
                    7,
                    rgb(27, 27, 28),
                );
                self.line(
                    x + 3. * dx,
                    y + 4. * dy,
                    x + 30. * dx,
                    y + 4. * dy,
                    1.,
                    rgb(110, 110, 110),
                );
                self.screw(x + 12. * dx, y + 12. * dy, 3.8);
            }
        }
        self.boxx(68., 132., 810., 267., 7, rgb(9, 8, 7));
        self.boxx(71., 134., 804., 261., 6, shade(c, 0.82));
        self.boxx(74., 137., 798., 255., 4, INK);
        self.material(
            1,
            77.,
            140.,
            792.,
            132.,
            if r.a == 1 {
                rgb(255, 221, 167)
            } else {
                rgb(197, 196, 192)
            },
        );
        for i in 0..10 {
            self.boxx(
                77.,
                140. + i as f32 * 2.,
                792.,
                2.,
                0,
                Color32::from_black_alpha(153 - i * 15),
            );
        }
        let title = if r.neural { model } else { AMPS[r.a] };
        let z = if title.chars().count() > 13 { 32. } else { 46. };
        self.logo(474., 203., title, z, rgb(6, 5, 4));
        self.logo(473., 200., title, z, shade(c, 0.73));
        self.logo(473., 198., title, z, rgb(255, 243, 213));
        self.bold(
            473.,
            239.,
            if r.neural {
                "NEURAL    /    LSTM    /    48 kHz"
            } else {
                DESC[r.a]
            },
            14.,
            rgb(218, 207, 189),
        );
        for x in [116., 728.] {
            for j in 0..4 {
                let xx = x + j as f32 * 29.;
                self.boxx(xx, 174., 17., 60., 6, Color32::from_black_alpha(156));
                self.line(xx + 1., 181., xx + 1., 228., 1., rgb(85, 81, 75));
                if r.amp_on {
                    for k in 0..5 {
                        self.boxx(
                            xx + 3. + k as f32,
                            183. + k as f32 * 3.,
                            11. - k as f32 * 2.,
                            43. - k as f32 * 5.,
                            4,
                            Color32::from_rgba_unmultiplied(255, 79 + k * 18, 16, 24 + k * 10),
                        );
                    }
                }
            }
        }
        self.material(2, 77., 279., 792., 110., face);
        self.line(77., 279., 869., 279., 2., shade(face, 1.34));
        self.line(77., 388., 869., 388., 2., shade(face, 0.57));
        for x in [87., 858.] {
            for y in [289., 378.] {
                self.screw(x, y, 3.3);
            }
        }
        self.boxx(106., 308., 29., 46., 4, INK);
        self.boxx(110., 312., 21., 38., 2, rgb(88, 19, 10));
        self.boxx(
            111.,
            if r.amp_on { 314. } else { 330. },
            19.,
            17.,
            2,
            if r.amp_on {
                rgb(255, 78, 27)
            } else {
                rgb(125, 40, 28)
            },
        );
        self.line(120., 316., 120., 323., 1.5, FG);
        self.dot(120., 342., 4., FG);
        self.dot(120., 342., 2.8, rgb(106, 32, 20));
        self.dot(149., 331., 6., INK);
        if r.amp_on {
            self.light(149., 331., 4.5, rgb(255, 50, 12));
        }
        self.bold(128., 374., "POWER", 12., ink);
        if self
            .ui
            .interact(
                self.rect(93., 298., 68., 88.),
                Id::unique("power"),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            r.amp_on = !r.amp_on;
        }
        for (i, n) in ["GAIN", "BASS", "MID", "TREBLE", "PRESENCE", "MASTER"]
            .iter()
            .enumerate()
        {
            self.dial(214. + 102. * i as f32, 327., i, &mut r.k[i], n, light);
        }
        self.dot(823., 329., 17., INK);
        self.material(5, 807., 313., 32., 32., FG);
        self.dot(823., 329., 10., INK);
        self.dot(823., 329., 8., LINE);
        self.dot(823., 329., 6., Color32::BLACK);
        self.bold(823., 374., "INPUT", 12., ink);
        self.bold(
            178.,
            453.,
            "Drop a .nam file to load a neural head",
            13.,
            DIM,
        );
        if self.btn(
            711.,
            438.,
            179.,
            29.,
            if r.neural {
                "Use stock head"
            } else {
                "Use neural head"
            },
            PLATE,
        ) {
            r.neural = !r.neural;
            r.amp_on = true;
        }
    }
    fn stomp(&self, x: f32, i: usize, r: &mut Rig, chosen: bool) -> bool {
        let c = enamel(i);
        let ink = trim(c);
        let top = 112.;
        for a in [x - 121., x + 98.] {
            self.boxx(a, 240., 24., 34., 2, LINE);
            self.boxx(a, 246., 24., 6., 1, DIM)
        }
        for n in 0..9 {
            let d = n as f32;
            self.boxx(
                x - 105. - d,
                top - d + 8.,
                210. + 2. * d,
                311. + 2. * d,
                9,
                Color32::from_black_alpha(22),
            )
        }
        if chosen {
            self.boxx(x - 110., top - 5., 220., 321., 11, AMBER)
        }
        self.bevel(x - 105., top, 210., 311., c);
        self.material(6, x - 102., top + 6., 204., 295., c);
        for j in 0..18 {
            self.boxx(
                x - 101.,
                top + 4. + j as f32 * 2.,
                202.,
                2.,
                1,
                Color32::from_white_alpha(36 - j * 2),
            )
        }
        for a in [-91., 91.] {
            for y in [127., 404.] {
                self.screw(x + a, y, 3.8)
            }
        }
        for n in 0..24 {
            let d = n as f32;
            self.boxx(
                x - 101.,
                365. + d * 2.,
                202.,
                2.,
                0,
                Color32::from_black_alpha(n * 3),
            );
        }
        match i % 4 {
            0 => {
                for n in 0..5 {
                    self.line(
                        x - 87.,
                        331. + n as f32 * 10.,
                        x - 39.,
                        331. + n as f32 * 10.,
                        2.,
                        shade(c, 0.65),
                    );
                    self.line(
                        x + 39.,
                        331. + n as f32 * 10.,
                        x + 87.,
                        331. + n as f32 * 10.,
                        2.,
                        shade(c, 0.65),
                    );
                }
            }
            1 => {
                for n in 0..4 {
                    let a = 42. + n as f32 * 11.;
                    self.line(x - a, 385., x - a - 16., 326., 3., shade(c, 0.77));
                    self.line(x + a, 385., x + a + 16., 326., 3., shade(c, 0.77));
                }
            }
            2 if i != 6 => {
                self.bevel(x - 77., 337., 154., 59., shade(c, 0.34));
                for n in 0..11 {
                    let a = 342. + n as f32 * 4.4;
                    self.line(x - 72., a, x + 72., a, 1.3, shade(c, 0.52))
                }
            }
            _ => {}
        }
        self.logo(x, 134., "VOLT", 17., ink);
        for j in 0..2 {
            let u = x - 46. + 92. * j as f32;
            self.boxx(u - 37., 154., 74., 86., 7, rgb(34, 34, 32));
            self.knob(
                u,
                188.,
                25.,
                100 + i * 4 + j,
                r.param(i, j),
                LABELS[i][j],
                FG,
            )
        }
        self.logo(
            x,
            265.,
            &NAMES[i].to_uppercase(),
            if NAMES[i].len() > 10 { 18. } else { 23. },
            ink,
        );
        self.line(x - 78., 285., x + 78., 285., 1.5, ink);
        if i == 6 {
            for j in 0..2 {
                let a = x - 62. + j as f32 * 124.;
                self.boxx(a - 25., 294., 50., 63., 4, INK);
                self.knob(
                    a,
                    316.,
                    15.,
                    7 + j,
                    &mut r.k[7 + j],
                    ["Size", "Diffuse"][j],
                    FG,
                )
            }
        } else {
            if i == 32 {
                let knobs = &mut r.controls[23];
                self.text(
                    x,
                    302.,
                    &format!(
                        "{:+.1} st    /    {:.0}% wet",
                        knobs[0] * 0.24 - 12.,
                        knobs[1]
                    ),
                    14.,
                    ink,
                );
                if self.btn(x - 92., 345., 56., 32., "Bass", INK) {
                    *knobs = [0., 100.];
                }
                if self.btn(x + 36., 345., 56., 32., "+12", INK) {
                    knobs[0] = 100.;
                }
            } else {
                self.text(x, 302., &GROUPS[i].to_uppercase(), 12., ink)
            }
        }
        let on = r.active(i);
        self.dot(x, 323., 7., INK);
        if on {
            self.dot(
                x,
                323.,
                12.,
                Color32::from_rgba_unmultiplied(255, 59, 18, 55),
            );
            self.dot(x, 323., 5., rgb(255, 66, 32));
            self.dot(x - 1., 321., 2., FG)
        }
        for (rad, clr) in [
            (23., INK),
            (21., DIM),
            (18., FG),
            (15., LINE),
            (13., DIM),
            (10., FG),
        ] {
            self.dot(x, 368., rad, clr)
        }
        self.material(5, x - 17., 351., 34., 34., FG);
        let press = self
            .ui
            .interact(
                self.rect(x - 31., 338., 62., 62.),
                Id::unique(("foot", i)),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand);
        if press.clicked() {
            r.set(i, !on)
        }
        self.text(x, 404., if on { "ENGAGED" } else { "BYPASS" }, 10., ink);
        self.ui
            .interact(
                self.rect(x - 99., 244., 198., 43.),
                Id::unique(("focus", i)),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
            || press.clicked()
    }
    fn speaker(&self, r: &mut Rig, ir: bool) {
        self.bevel(104., 87., 435., 363., rgb(52, 50, 48));
        self.material(3, 110., 92., 423., 349., FG);
        self.boxx(117., 99., 409., 333., 4, AMBER);
        self.boxx(119., 101., 405., 329., 4, INK);
        let cols = if r.c == 0 { 1 } else { 2 };
        let rows = if r.c > 1 { 2 } else { 1 };
        for j in 0..rows {
            for i in 0..cols {
                let x = 321. + (i as f32 - (cols - 1) as f32 * 0.5) * 188.;
                let y = 265. + (j as f32 - (rows - 1) as f32 * 0.5) * 160.;
                for k in (1..=76).rev() {
                    let t = if k > 68 {
                        43
                    } else if k < 25 {
                        49
                    } else {
                        18 + k / 3
                    };
                    self.dot(x, y, k as f32, rgb(t, t, t))
                }
            }
        }
        self.material(7, 120., 102., 403., 327., rgb(213, 199, 178));
        self.logo(321., 265., "VOLT", 28., FG);
        let y = if rows == 1 { 270. } else { 346. };
        for i in 0..2 {
            if i == 1 && r.blend <= 0. {
                continue;
            }
            let origin = if cols == 1 {
                321.
            } else if i == 0 {
                227.
            } else {
                415.
            };
            let side = if i == 0 { 1. } else { -1. };
            let (edge, dist) = if i == 0 {
                (&mut r.k[6], &mut r.distance)
            } else {
                (&mut r.edge_b, &mut r.distance_b)
            };
            let x = origin + side * *edge * 0.65;
            let yy = y - *dist * 0.92 - if i == 1 { 34. } else { 0. };
            let drag = self
                .ui
                .interact(
                    self.rect(x - 23., yy - 22., 46., 96.),
                    Id::unique(("mic-drag", i)),
                    Sense::drag(),
                )
                .on_hover_cursor(CursorIcon::Grab)
                .on_hover_text("Drag across the cone and up for distance");
            if drag.dragged() {
                *edge = (*edge + side * drag.drag_delta().x / self.s / 0.65).clamp(0., 100.);
                *dist = (*dist - drag.drag_delta().y / self.s / 0.92).clamp(0., 100.);
            }
            self.line(x, yy + 43., x + side * 62., 459., 10., INK);
            self.line(x + 2., yy + 43., x + side * 62. + 2., 459., 2., LINE);
            self.bevel(x - 14., yy + 5., 28., 68., rgb(52, 54, 58));
            self.boxx(x - 17., yy - 19., 34., 40., 6, INK);
            self.material(1, x - 14., yy - 16., 28., 31., FG);
            self.boxx(
                x - 16.,
                yy + 16.,
                32.,
                5.,
                1,
                if i == 0 { AMBER } else { GREEN },
            );
            self.bold(x, yy + 40., if i == 0 { "A" } else { "B" }, 15., FG);
        }
        self.bold(733., 452., "Drag microphones to position them", 13., DIM);
        self.bevel(574., 103., 318., 328., PLATE);
        self.text(
            733.,
            137.,
            if ir { "External WAV IR" } else { CABS[r.c] },
            23.,
            FG,
        );
        self.text(
            733.,
            169.,
            &format!(
                "MIC A   {:.0}%     /     MIC B   {:.0}%",
                100. - r.blend,
                r.blend
            ),
            12.,
            DIM,
        );
        for (i, n) in ["Dynamic", "Ribbon", "Condenser"].iter().enumerate() {
            if self.btn(
                588. + i as f32 * 98.,
                187.,
                94.,
                33.,
                n,
                if r.mic == i { AMBER } else { INK },
            ) {
                r.mic = i
            }
        }
        self.knob(663., 284., 35., 6, &mut r.k[6], "Edge", AMBER);
        self.knob(802., 284., 35., 47, &mut r.distance, "Distance", AMBER);
    }
}

impl Volt {
    pub(super) fn focus(&mut self, row: usize, id: usize) {
        self.selected = row;
        self.focused = id;
        let tab = match id {
            7 => 1,
            8 => 2,
            _ => 0,
        };
        if tab != self.tab {
            self.search.clear();
            self.page = 0;
            self.tab = tab;
        }
    }
    fn choose(&mut self, row: usize, col: usize, id: usize) {
        let lane = &mut self.rack.lanes[row];
        if id < 33 {
            if !is_pedal(lane.order[col]) {
                return;
            }
            lane.install(col, id);
            self.focus(row, id);
        } else if id < CAB_START {
            lane.neural = false;
            lane.a = id - 33;
            lane.amp_on = true;
            self.focus(row, 7)
        } else if id < RIG_START {
            if self.ir[row].take().is_some() {
                self.stop()
            }
            self.rack.lanes[row].c = id - CAB_START;
            self.rack.lanes[row].cab_on = true;
            self.focus(row, 8)
        } else {
            if matches!(id - RIG_START, bank::STACK | bank::TOOL) || bank::AAL.contains(&(id - RIG_START)) {
                let io = [self.rack.lanes[0].k[9], self.rack.lanes[0].k[10]];
                self.undo = Some((self.rack, self.ir.clone()));
                if self.ir != Impulses::default() {
                    self.stop();
                    self.ir = Impulses::default();
                }
                let feel = self.rack.feel;
                self.rack = if bank::AAL.contains(&(id - RIG_START)) {
                    bank::animals(id - RIG_START)
                } else if id - RIG_START == bank::TOOL {
                    bank::tool()
                } else {
                    bank::stack()
                };
                self.rack.feel = feel;
                self.rack.lanes[0].k[9..11].copy_from_slice(&io);
                self.rack.sync();
                self.selected = 0;
                self.focused = 7;
                self.label = PRE[id - RIG_START].into();
                return;
            }
            let mut new = preset(id - RIG_START);
            new.enabled = lane.enabled;
            if !matches!(id - RIG_START, 16 | 17) && !(lane.c == 6 && lane.pan == preset(17).pan) {
                new.pan = lane.pan;
            }
            new.level = lane.level;
            new.k[9] = lane.k[9];
            new.k[10] = lane.k[10];
            *lane = new;
            if new.neural && self.ir.models[row].take().is_some() {
                self.stop();
            }
            if (new.c == 6 || id - RIG_START >= 20) && self.ir[row].take().is_some() {
                self.stop();
            }
            self.focused = if new.active(32) { 32 } else { 7 };
            self.selected = row;
            self.label = PRE[id - RIG_START].into();
            return;
        }
        self.label = "Custom rig".into();
    }
    pub(super) fn library(&mut self, v: &Canvas) {
        let ctx = v.ui.ctx();
        let row = self.selected;
        for (j, t) in ["Pedals", "Amps", "Cabs", "Presets"].iter().enumerate() {
            if v.btn(
                959. + 78. * j as f32,
                116.,
                74.,
                33.,
                t,
                if self.tab == j { AMBER } else { PLATE },
            ) {
                self.tab = j;
                if j != 3 {
                    self.desk.open = false;
                }
                self.search.clear();
                self.page = 0;
                self.focused = match j {
                    0 => {
                        if is_pedal(self.focused) {
                            self.focused
                        } else {
                            self.rack.lanes[row]
                                .order
                                .into_iter()
                                .find(|&id| is_pedal(id) && self.rack.lanes[row].active(id))
                                .unwrap_or_else(|| {
                                    self.rack.lanes[row]
                                        .order
                                        .into_iter()
                                        .find(|&id| is_pedal(id))
                                        .unwrap()
                                })
                        }
                    }
                    1 => 7,
                    2 => 8,
                    _ => self.focused,
                };
            }
        }
        let q = self.search.to_lowercase();
        let list: Vec<_> = (0..RIG_START + PRE.len())
            .filter(|&id| {
                let name = match id {
                    32 => "pitch lift whammy bass octave sweep".to_owned(),
                    0..=31 => format!("{} {}", NAMES[id], GROUPS[id]),
                    33..=AMP_END => format!("{} {}", AMPS[id - 33], DESC[id - 33]),
                    CAB_START..=CAB_END => CABS[id - CAB_START].into(),
                    _ => {
                        let i = id - RIG_START;
                        format!("{} {} {}", PRE[i], bank::tags(i), bank::info(i))
                    }
                };
                (match self.tab {
                    0 => id < 33 && is_pedal(id),
                    1 => (33..CAB_START).contains(&id),
                    2 => (CAB_START..RIG_START).contains(&id),
                    _ => id >= RIG_START,
                }) && {
                    let lowered = name.to_lowercase();
                    if self.tab == 3
                        && matches!(
                            q.as_str(),
                            "tool"
                                | "bb king"
                                | "acoustic"
                                | "zeppelin"
                                | "hendrix"
                                | "moore"
                                | "jazz"
                                | "pantera"
                        )
                    {
                        let index = id - RIG_START;
                        PRE[index].to_lowercase().contains(&q)
                    } else if q == "modern /" {
                        lowered.starts_with("modern /")
                    } else {
                        q.split_whitespace().all(|word| lowered.contains(word))
                    }
                }
            })
            .collect();
        let page_size = [15, 12, 8, 10][self.tab];
        let max = list.len().saturating_sub(1) / page_size;
        let sc = ctx.input(|i| {
            i.raw
                .events
                .iter()
                .find_map(|e| {
                    if let Event::MouseWheel { delta, .. } = e {
                        Some(delta.y)
                    } else {
                        None
                    }
                })
                .unwrap_or_default()
        });
        if ctx
            .pointer_hover_pos()
            .is_some_and(|p| v.rect(950., 160., 325., 524.).contains(p))
            && sc.abs() > 1.
        {
            if sc < 0. {
                self.page += 1
            } else {
                self.page = self.page.saturating_sub(1)
            }
        }
        self.page = self.page.min(max);
        if self.tab == 3 {
            for (j, name) in ["New sets", "Artists", "All"].iter().enumerate() {
                if v.btn(
                    961. + j as f32 * 78.,
                    158.,
                    73.,
                    28.,
                    name,
                    if j < 2 && (j == 0) == self.new_sets {
                        AMBER
                    } else {
                        PLATE
                    },
                ) {
                    if j < 2 {
                        self.new_sets = j == 0;
                    }
                    self.search.clear();
                    self.page = 0;
                }
            }
            v.text(1224., 172., &format!("{} rigs", list.len()), 12., DIM);
        } else {
            v.text(
                1112.,
                174.,
                &format!(
                    "{}  /  {}",
                    ["STOMPBOXES", "AMPLIFIERS", "CABINETS", "FACTORY RIGS"][self.tab],
                    list.len()
                ),
                13.,
                DIM,
            );
        }
        if list.is_empty() {
            v.text(1112., 339., "No matches", 16., DIM)
        }
        for (j, &id) in list
            .iter()
            .skip(self.page * page_size)
            .take(page_size)
            .enumerate()
        {
            let lane = &self.rack.lanes[row];
            let (name, selected) = match id {
                0..=32 => (NAMES[id], id == self.focused),
                33..=AMP_END => (AMPS[id - 33], !lane.neural && lane.a == id - 33),
                CAB_START..=CAB_END => (
                    CABS[id - CAB_START],
                    self.ir[row].is_none() && lane.c == id - CAB_START,
                ),
                _ => (PRE[id - RIG_START], self.label == PRE[id - RIG_START]),
            };
            let preset = id >= RIG_START;
            let (x, y, w, h) = if preset {
                (964., 194. + j as f32 * 47., 299., 41.)
            } else if id >= 33 {
                let step = if id < CAB_START { 79. } else { 118. };
                (
                    961. + 156. * (j % 2) as f32,
                    194. + step * (j / 2) as f32,
                    149.,
                    step - 6.,
                )
            } else {
                (
                    961. + 104. * (j % 3) as f32,
                    194. + 95. * (j / 3) as f32,
                    99.,
                    89.,
                )
            };
            let rect = v.rect(x, y, w, h);
            let res =
                v.ui.interact(rect, Id::unique(("catalog", id)), Sense::click_and_drag())
                    .on_hover_cursor(CursorIcon::Grab);
            v.boxx(
                x,
                y,
                w,
                h,
                6,
                if selected {
                    AMBER
                } else if res.hovered() {
                    DIM
                } else {
                    rgb(50, 53, 59)
                },
            );
            v.boxx(
                x + 1.,
                y + 1.,
                w - 2.,
                h - 2.,
                5,
                if selected {
                    rgb(60, 47, 34)
                } else if res.hovered() {
                    rgb(46, 50, 56)
                } else {
                    PANEL
                },
            );
            if selected {
                v.boxx(x + 1., y + 8., 2., h - 16., 1, AMBER);
            }
            if preset {
                let index = id - RIG_START;
                let rig = crate::dsp::preset(index);
                v.hardware(x + 35., y + 18., 7, rig.a, 0.65);
                let subtitle = if bank::AAL.contains(&index) {
                    format!("{} / resets B + C", AMPS[rig.a])
                } else if index == bank::TOOL {
                    "Loads A + B, resets C".to_owned()
                } else if index == bank::STACK {
                    "Replaces A + B + C".to_owned()
                } else {
                    format!(
                        "{}  /  {}",
                        if rig.neural {
                            "Neural"
                        } else if !rig.amp_on {
                            "Direct"
                        } else {
                            AMPS[rig.a]
                        },
                        if rig.cab_on { CABS[rig.c] } else { "No cab" }
                    )
                };
                v.bold(
                    x + 171.,
                    y + 12.,
                    name,
                    14.,
                    if selected { AMBER } else { FG },
                );
                v.text(
                    x + 171.,
                    y + 29.,
                    &subtitle,
                    11.,
                    if matches!(index, bank::STACK | bank::TOOL) || bank::AAL.contains(&index) {
                        AMBER
                    } else {
                        DIM
                    },
                );
            } else if id >= 33 {
                let amp = id < CAB_START;
                v.hardware(
                    x + 74.5,
                    y + if amp { 29. } else { 45. },
                    if amp { 7 } else { 8 },
                    if amp { id - 33 } else { id - CAB_START },
                    if amp { 1.08 } else { 1.62 },
                );
                v.bold(
                    x + 74.5,
                    y + h - 14.,
                    name,
                    14.,
                    if selected { AMBER } else { FG },
                );
            } else {
                v.mini(x + 49., y + 35., id, 1.);
                v.text(
                    x + 49.,
                    y + 75.,
                    name,
                    if name.len() > 11 { 11. } else { 12.5 },
                    if selected { AMBER } else { FG },
                );
                if id < 33 && lane.order.contains(&id) {
                    v.dot(
                        x + 87.,
                        y + 11.,
                        3.,
                        if lane.active(id) { GREEN } else { DIM },
                    )
                }
            }
            let res = if preset {
                let i = id - RIG_START;
                res.on_hover_text(if bank::AAL.contains(&i) {format!("{}. Replaces all paths. Undo gear swap restores the previous rack.", bank::info(i))}else if i==bank::TOOL {"Iron D + Bass 100. Replaces all paths. Undo gear swap restores the previous rack.".to_owned()}else if i==bank::STACK {"Loads all three paths. Titan 150 + Iron D + Mod JMP. Undo restores the previous rack.".to_owned()}else{bank::info(i)})
            } else if (33..CAB_START).contains(&id) {
                res.on_hover_text(DESC[id - 33])
            } else {
                res
            };
            if res.drag_started() {
                self.gear_drag = Some(id)
            }
            if res.clicked() {
                let col = lane
                    .order
                    .iter()
                    .position(|&b| b == self.focused && is_pedal(b))
                    .or_else(|| {
                        lane.order
                            .iter()
                            .position(|&b| is_pedal(b) && !lane.active(b))
                    })
                    .unwrap_or_else(|| lane.order.iter().position(|&b| is_pedal(b)).unwrap());
                if id < 33 && lane.order.contains(&id) {
                    self.focus(row, id);
                    self.rack.lanes[row].set(id, true)
                } else {
                    self.choose(row, col, id)
                }
            }
        }
        if max == 0 {
            v.line(962., 672., 1263., 672., 1., LINE);
            v.bold(1112., 696., "Hold Shift for fine knob control", 13., FG);
        } else {
            if v.btn(963., 680., 43., 30., "<", PLATE) {
                self.page = self.page.saturating_sub(1)
            }
            v.text(
                1112.,
                695.,
                &format!("{}  /  {}", self.page + 1, max + 1),
                14.,
                FG,
            );
            if v.btn(1220., 680., 43., 30., ">", PLATE) {
                self.page = (self.page + 1).min(max)
            }
        }
        if self.tab == 3 {
            let filters = if self.new_sets {
                [
                    ("Zep", "Zeppelin"),
                    ("Hendrix", "Hendrix"),
                    ("Tool", "Tool"),
                    ("Pantera", "Pantera"),
                    ("Acoustic", "Acoustic"),
                    ("Moore", "Moore"),
                    ("Jazz", "Jazz"),
                    ("BB King", "BB King"),
                ]
            } else {
                [
                    ("Laiho", "Laiho"),
                    ("Death", "Death"),
                    ("Korn", "Korn"),
                    ("Yngwie", "Yngwie"),
                    ("Lynch", "Lynch"),
                    ("Vai", "Steve Vai"),
                    ("Modern", "Modern /"),
                    ("AAL", "AAL /"),
                ]
            };
            for (j, (title, tag)) in filters.into_iter().enumerate() {
                if v.btn(
                    961. + 77. * (j % 4) as f32,
                    715. + 23. * (j / 4) as f32,
                    73.,
                    21.,
                    title,
                    if self.search == tag { AMBER } else { PLATE },
                ) {
                    self.search = tag.into();
                    self.page = 0;
                }
            }
            return;
        }
        v.text(
            1112.,
            733.,
            if self.tab == 0 {
                "Drag onto a pedal slot to replace"
            } else {
                "Click gear to load on selected path"
            },
            13.,
            DIM,
        );
    }
    pub(super) fn gear(&mut self, v: &Canvas) {
        v.floor();
        let row = self.selected;
        let r = &mut self.rack.lanes[row];
        let id = self.focused;
        if id == 7 {
            if v.btn(396., 438., 154., 29., "Realism", AMBER) {
                self.realism = true;
            }
            v.amp(
                r,
                self.ir.models[row]
                    .as_ref()
                    .map_or("Copper Bloom", |m| m.name.as_str()),
            )
        } else if id == 8 {
            v.speaker(r, self.ir[row].is_some());
            if v.btn(599., 365., 128., 38., "Mics + filters", INK) {
                self.cab_window = true
            }
            if v.btn(
                737.,
                365.,
                129.,
                38.,
                if self.ir[row].is_some() {
                    "Remove IR"
                } else {
                    "Next cab"
                },
                INK,
            ) {
                if self.ir[row].take().is_some() {
                    self.stop()
                } else {
                    r.c = (r.c + 1) % CABS.len()
                }
            }
        } else {
            let ids: Vec<_> = r.order.into_iter().filter(|&i| is_pedal(i)).collect();
            let idx = ids.iter().position(|&b| b == id).unwrap_or(0);
            let start = idx.saturating_sub(1).min(4);
            for j in 0..3 {
                let x = 198. + 275. * j as f32;
                let b = ids[start + j];
                v.line(x - 144., 256., x + 144., 256., 15., INK);
                v.line(x - 144., 253., x + 144., 253., 2., LINE);
                if matches!(b, 17 | 32) && v.btn(x - 75., 69., 150., 28., "Mouth control", PLATE) {
                    self.mouth.select(row, b);
                    self.mouth.open = true;
                }
                if v.stomp(x, b, r, b == id) {
                    self.focused = b
                }
                if v.btn(
                    x - 105.,
                    433.,
                    210.,
                    30.,
                    NAMES[b],
                    if b == id { AMBER } else { INK },
                ) {
                    self.focused = b
                }
            }
            if v.btn(15., 239., 49., 55., "<", PLATE) {
                self.focused = ids[(idx + 6) % 7]
            }
            if v.btn(881., 239., 49., 55., ">", PLATE) {
                self.focused = ids[(idx + 1) % 7]
            }
        }
    }
    pub(super) fn routes(&mut self, v: &Canvas) {
        let ctx = v.ui.ctx();
        let colors = [AMBER, rgb(93, 200, 234), rgb(189, 153, 242)];
        v.boxx(0., 476., 946., 287., 0, INK);
        for (j, t) in ["Pedalboard", "Amplifier", "Cabinet"].iter().enumerate() {
            if v.btn(
                15. + 119. * j as f32,
                486.,
                113.,
                32.,
                t,
                if j == match self.focused {
                    7 => 1,
                    8 => 2,
                    _ => 0,
                } {
                    AMBER
                } else {
                    PLATE
                },
            ) {
                let id = match j {
                    1 => 7,
                    2 => 8,
                    _ => self.rack.lanes[self.selected]
                        .order
                        .into_iter()
                        .find(|&b| is_pedal(b) && self.rack.lanes[self.selected].active(b))
                        .unwrap_or_else(|| {
                            self.rack.lanes[self.selected]
                                .order
                                .into_iter()
                                .find(|&b| is_pedal(b))
                                .unwrap()
                        }),
                };
                self.desk.open = false;
                self.focus(self.selected, id);
                self.tab = j;
            }
        }
        let lane = &mut self.rack.lanes[self.selected];
        let id = self.focused;
        if v.btn(
            380.,
            486.,
            103.,
            32.,
            if lane.active(id) {
                "Enabled"
            } else {
                "Bypassed"
            },
            if lane.active(id) { GREEN } else { PLATE },
        ) {
            lane.set(id, !lane.active(id))
        }
        if v.btn(
            491.,
            486.,
            84.,
            32.,
            "Dry",
            if lane.bypass { HOT } else { PLATE },
        ) {
            lane.bypass = !lane.bypass
        }
        if self.undo.is_some() {
            if v.btn(588., 486., 159., 32., "Undo gear swap", PLATE) {
                let (r, ir) = self.undo.take().unwrap();
                if ir != self.ir {
                    self.stop()
                }
                let vol = self.rack.lanes[0].k[9];
                self.rack = r;
                self.rack.lanes[0].k[9] = vol;
                self.rack.sync();
                self.ir = ir;
                self.focus(self.selected, 7);
                self.label = "Restored".into();
            }
        }
        if self.undo.is_none() {
            v.text(663., 502., "Right-click to bypass", 12., DIM);
        }
        v.text(786., 502., "LEVEL", 11., DIM);
        v.text(842., 502., "PAN", 11., DIM);
        v.text(903., 502., "PATH", 11., DIM);
        let mut focus = None;
        let mut drop = None;
        for row in 0..3 {
            let y = 531. + 76. * row as f32;
            let color = colors[row];
            let r = &mut self.rack.lanes[row];
            let active = self.selected == row;
            v.boxx(
                8.,
                y - 3.,
                929.,
                71.,
                5,
                if active {
                    rgb(40, 40, 41)
                } else {
                    rgb(24, 25, 27)
                },
            );
            if v.btn(
                16.,
                y + 13.,
                36.,
                39.,
                ["A", "B", "C"][row],
                if active { color } else { PLATE },
            ) {
                focus = Some((row, 7))
            }
            v.line(
                53.,
                y + 24.,
                701.,
                y + 24.,
                2.,
                if r.enabled { color } else { LINE },
            );
            for col in 0..9 {
                let x = 60. + 76.5 * col as f32;
                let id = r.order[col];
                let on = r.active(id);
                let rect = v.rect(x, y, 73., 64.);
                let res =
                    v.ui.interact(
                        rect,
                        Id::unique(("route", row, col)),
                        Sense::click_and_drag(),
                    )
                    .on_hover_cursor(CursorIcon::Grab);
                if res.clicked() {
                    focus = Some((row, id))
                }
                if res.secondary_clicked() {
                    r.set(id, !on)
                }
                if res.drag_started() {
                    self.drag = Some((row, col))
                }
                let target = (self.drag.is_some_and(|(r, _)| r == row)
                    || self.gear_drag.is_some_and(|g| g >= 33 || is_pedal(id)))
                    && ctx
                        .pointer_hover_pos()
                        .is_some_and(|p| rect.expand(1.).contains(p));
                if target && ctx.input(|i| i.pointer.any_released()) {
                    drop = Some((row, col))
                }
                if target || res.hovered() || active && id == self.focused {
                    v.boxx(
                        x,
                        y,
                        73.,
                        64.,
                        4,
                        if target { LINE } else { rgb(57, 55, 50) },
                    );
                    v.boxx(x, y + 62., 73., 2., 1, color)
                }
                if id == 7 || id == 8 {
                    v.hardware(x + 36., y + 23., id, if id == 7 { r.a } else { r.c }, 0.78);
                } else {
                    v.mini(x + 36., y + 23., id, 0.75);
                }
                if !on {
                    v.boxx(x + 4., y, 65., 46., 3, Color32::from_black_alpha(152))
                }
                v.dot(x + 62., y + 9., 2.8, if on { GREEN } else { LINE });
                let t = match id {
                    7 if r.neural => "Neural",
                    7 => AMPS[r.a],
                    8 => {
                        if self.ir[row].is_some() {
                            "User IR"
                        } else {
                            [
                                "Open",
                                "Vintage",
                                "Sealed",
                                "Brit 25",
                                "Oversize",
                                "Razor",
                                "Studio 79",
                            ][r.c]
                        }
                    }
                    _ => NAMES[id],
                };
                v.text(
                    x + 36.,
                    y + 54.,
                    t,
                    if t.len() > 10 { 10. } else { 11.5 },
                    if on { FG } else { DIM },
                )
            }
            for j in 0..2 {
                let x = 787. + 55. * j as f32;
                v.knob(
                    x,
                    y + 25.,
                    14.,
                    500 + row * 2 + j,
                    if j == 0 { &mut r.level } else { &mut r.pan },
                    if j == 0 { "Level" } else { "Pan" },
                    color,
                );
            }
            if v.btn(
                877.,
                y + 15.,
                52.,
                34.,
                if r.enabled { "ON" } else { "OFF" },
                if r.enabled { GREEN } else { PLATE },
            ) {
                r.enabled = !r.enabled;
                focus = Some((row, 7))
            }
        }
        if let Some((r, id)) = focus {
            self.focus(r, id);
            self.label = AMPS[self.rack.lanes[r].a].into()
        }
        if let Some((row, col)) = drop {
            if let Some(id) = self.gear_drag {
                self.choose(row, col, id)
            } else if let Some((_, from)) = self.drag {
                let order = &mut self.rack.lanes[row].order;
                if from < col {
                    order[from..=col].rotate_left(1)
                } else {
                    order[col..=from].rotate_right(1)
                }
                let id = order[col];
                self.focus(row, id);
            }
        }
        if !ctx.input(|i| i.pointer.primary_down()) {
            self.drag = None;
            self.gear_drag = None
        }
        if let Some(id) = self
            .gear_drag
            .or_else(|| self.drag.map(|(r, c)| self.rack.lanes[r].order[c]))
        {
            if let Some(p) = ctx.pointer_hover_pos() {
                let t = match id {
                    0..=32 => NAMES[id],
                    33..=AMP_END => AMPS[id - 33],
                    CAB_START..=CAB_END => CABS[id - CAB_START],
                    _ => PRE[id - RIG_START],
                };
                let painter =
                    ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("gear drag")));
                painter.rect_filled(
                    Rect::from_center_size(p - vec2(0., 28.), vec2(145., 28.)),
                    4,
                    AMBER,
                );
                painter.text(
                    p - vec2(0., 28.),
                    Align2::CENTER_CENTER,
                    t,
                    FontId::proportional(14.),
                    INK,
                );
            }
        }
    }
}
