#![cfg_attr(not(test), windows_subsystem = "windows")]
mod audio;
mod desk;
mod dsp;
mod finish;
mod ir;
mod mouth;
mod nam;
mod session;
mod studio;
mod tuner;
use audio::*;
use dsp::stomps::*;
use dsp::*;
use eframe::egui::*;
use std::{
    fs,
    sync::{atomic::Ordering::*, Arc},
    time::Duration,
};
use studio::{AMBER, INK};
const BG: Color32 = rgb(17, 19, 21);
const FG: Color32 = rgb(235, 233, 222);
const DIM: Color32 = rgb(159, 166, 171);
const HOT: Color32 = rgb(255, 131, 69);
const GREEN: Color32 = rgb(115, 224, 175);
const PLATE: Color32 = rgb(37, 40, 44);
const LINE: Color32 = rgb(62, 66, 70);
const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
struct Canvas<'a> {
    ui: &'a Ui,
    o: Pos2,
    s: f32,
}
impl Canvas<'_> {
    fn pt(&self, x: f32, y: f32) -> Pos2 {
        self.o + vec2(x, y) * self.s
    }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.pt(x, y), vec2(w, h) * self.s)
    }
    fn boxx(&self, x: f32, y: f32, w: f32, h: f32, r: u8, c: Color32) {
        self.ui.painter().rect_filled(self.rect(x, y, w, h), r, c);
    }
    fn dot(&self, x: f32, y: f32, r: f32, c: Color32) {
        self.ui
            .painter()
            .circle_filled(self.pt(x, y), r * self.s, c);
    }
    fn line(&self, x: f32, y: f32, a: f32, b: f32, w: f32, c: Color32) {
        self.ui
            .painter()
            .line_segment([self.pt(x, y), self.pt(a, b)], (w * self.s, c));
    }
    fn text(&self, x: f32, y: f32, t: &str, z: f32, c: Color32) {
        self.ui.painter().text(
            self.pt(x, y),
            Align2::CENTER_CENTER,
            t,
            FontId::proportional(z * self.s),
            c,
        );
    }
    fn btn(&self, x: f32, y: f32, w: f32, h: f32, t: &str, c: Color32) -> bool {
        let rect = self.rect(x, y, w, h);
        let res = self
            .ui
            .interact(rect, Id::unique((x as i32, y as i32)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let selected = c == HOT || c == GREEN || c == studio::AMBER || c == FG || c.g() > 145;
        self.ui.painter().rect_filled(
            rect.translate(vec2(0., self.s)),
            5,
            Color32::from_black_alpha(115),
        );
        self.ui.painter().rect_filled(
            rect,
            5,
            if selected {
                c
            } else if res.hovered() {
                DIM
            } else {
                rgb(58, 62, 69)
            },
        );
        self.ui.painter().rect_filled(
            rect.shrink(1.0 * self.s),
            4,
            if res.hovered() {
                if selected {
                    c.gamma_multiply(0.88)
                } else {
                    LINE
                }
            } else {
                c
            },
        );
        let cy = y + h / 2.;
        let icon =
            y == 12. && matches!(t, "Studio" | "Live" | "Test pluck" | "Audio I/O" | "Tuner");
        if icon {
            let cx = x + match t {
                "Studio" => 19.,
                "Live" => 31.,
                "Test pluck" => 14.,
                "Audio I/O" => 15.,
                _ => 21.,
            };
            match t {
                "Live" => {
                    self.ui.painter().add(Shape::convex_polygon(
                        vec![
                            self.pt(cx - 4., cy - 6.),
                            self.pt(cx + 6., cy),
                            self.pt(cx - 4., cy + 6.),
                        ],
                        GREEN,
                        Stroke::NONE,
                    ));
                }
                _ => match t {
                    "Test pluck" => {
                        for (i, h) in [2., 5., 8., 4., 2.].into_iter().enumerate() {
                            let xx = cx - 6. + i as f32 * 3.;
                            self.line(xx, cy - h, xx, cy + h, 1.6, studio::AMBER);
                        }
                    }
                    "Tuner" => {
                        for dx in [-4., 4.] {
                            self.line(cx + dx, cy - 7., cx + dx, cy + 1., 2., DIM);
                            self.line(cx + dx, cy + 1., cx, cy + 3., 2., DIM);
                        }
                        self.line(cx, cy + 3., cx, cy + 8., 2., DIM);
                    }
                    "Audio I/O" => {
                        for dy in [-3., 3.] {
                            self.line(cx - 7., cy + dy, cx + 7., cy + dy, 1.6, DIM);
                            self.dot(cx - dy, cy + dy, 2.4, FG);
                        }
                    }
                    _ => {
                        for dx in [-5., 0., 5.] {
                            self.line(cx + dx, cy - 7., cx + dx, cy + 7., 1.4, DIM);
                            self.dot(
                                cx + dx,
                                cy + if dx == 0. { 3. } else { -3. },
                                2.1,
                                studio::AMBER,
                            );
                        }
                    }
                },
            };
        }
        if x == 160. && y == 12. {
            for dx in [-4., 4.] {
                self.line(x + w - 16. + dx, cy - 2., x + w - 16., cy + 2., 1.6, DIM);
            }
        }
        self.bold(
            x + w / 2. + if icon { 10. } else { 0. },
            y + h / 2.,
            t,
            if w == 97. { 12. } else { 14. },
            if c == HOT || c == GREEN || c == FG || c.g() > 145 {
                BG
            } else {
                FG
            },
        );
        res.clicked()
    }
    fn knob(&self, x: f32, y: f32, r: f32, i: usize, k: &mut f32, name: &str, col: Color32) {
        let res = self
            .ui
            .interact(
                self.rect(x - r - 6., y - r - 6., 2. * r + 12., 2. * r + 16.),
                Id::unique(("dial", i)),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(CursorIcon::ResizeVertical);
        if res.double_clicked() {
            *k = 50.
        }
        if res.dragged() {
            *k -= res.drag_delta().y
                * self
                    .ui
                    .input(|i| if i.modifiers.shift { 0.12 } else { 0.68 })
        }
        if res.hovered() {
            *k += self.ui.input(|i| i.smooth_scroll_delta.y) * 0.09
        }
        *k = k.clamp(0., 100.);
        let polar = |n: f32, d: f32| {
            let a = (n - 0.5) * 4.72;
            (x + a.sin() * d, y - a.cos() * d)
        };
        let big = r > 24.;
        for j in 0..=24 {
            let f = j as f32 / 24.;
            let (a, b) = polar(f, r + 2.);
            let (u, v) = polar(f, r + if j % 6 == 0 { 7. } else { 5. });
            self.line(a, b, u, v, 1.6, if f <= *k / 100. { col } else { LINE });
        }
        self.dot(x, y + 2., r + 1., INK);
        self.material(4, x - r, y - r, 2. * r, 2. * r, Color32::WHITE);
        let (a, b) = polar(*k / 100., r - 2.);
        let (u, v) = polar(*k / 100., r * 0.48);
        self.line(a, b, u, v, 2.6, FG);
        let active = res.dragged() || res.hovered();
        let label = if active {
            format!("{:.0}", *k)
        } else {
            name.into()
        };
        self.text(
            x,
            y + r + if big { 19. } else { 14. },
            &label,
            if big { 14. } else { 12. },
            if active { col } else { FG },
        );
    }
}
fn path(slot: usize) -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("VoltAudio")
        .join(format!("rig{slot}.txt"))
}
fn encode(rack: Rack, irs: &Impulses) -> String {
    let mut data = String::new();
    for (i, r) in rack.lanes.into_iter().enumerate() {
        let mut s = format!("{} {}", r.a, r.c);
        for b in r.on {
            s += &format!(" {}", b as u8)
        }
        for k in r.k {
            s += &format!(" {}", k)
        }
        for b in r.order {
            s += &format!(" {}", b)
        }
        data += &format!(
            "{s} {} {} {} {} {} {} {} {} {} {}",
            r.enabled as u8,
            r.level,
            r.pan,
            r.amp_on as u8,
            r.cab_on as u8,
            r.distance,
            r.mic,
            r.bypass as u8,
            r.hp,
            r.lp
        );
        data += " FX7";
        for j in 0..r.extra.len() {
            data += &format!(
                " {} {} {}",
                r.extra[j] as u8, r.controls[j][0], r.controls[j][1]
            );
        }
        if let Some(taps) = &irs[i] {
            for v in taps.iter() {
                data += &format!(" {v}")
            }
        }
        data += &format!(
            "\t{} {} {} {} {} {}",
            r.neural as u8, r.mic_b, r.blend, r.edge_b, r.distance_b, r.invert_b as u8
        );
        if i == 0 {
            data += &rack.feel.encode();
        }
        if let Some(model) = &irs.models[i] {
            data.push('\t');
            data += &model.json;
        }
        data.push('\n');
    }
    data
}
fn save(slot: usize, r: Rack, irs: &Impulses) -> std::io::Result<()> {
    let file = path(slot).with_extension("v7");
    fs::create_dir_all(file.parent().unwrap())?;
    fs::write(file, encode(r, irs))
}
fn decode(data: &str) -> Option<(Rack, Impulses)> {
    let mut irs: Impulses = Default::default();
    let mut rack = legacy_rack(12);
    let mut count = 0;
    for (i, line) in data.lines().enumerate() {
        let r = rack.lanes.get_mut(i)?;
        let mut parts = line.splitn(3, '\t');
        let mut it = parts.next()?.split_whitespace();
        r.a = it.next()?.parse().ok()?;
        r.c = it.next()?.parse().ok()?;
        if r.a >= AMPS.len() || r.c >= CABS.len() {
            return None;
        }
        for b in &mut r.on {
            *b = it.next()? == "1"
        }
        for k in &mut r.k {
            *k = it.next()?.parse().ok()?;
            if !(0.0..=100.0).contains(k) {
                return None;
            }
        }
        if it.clone().next().is_some() {
            for b in &mut r.order {
                *b = it.next()?.parse().ok()?;
            }
            let mut sorted = r.order;
            sorted.sort();
            if sorted[8] >= NAMES.len()
                || !sorted.contains(&7)
                || !sorted.contains(&8)
                || sorted.windows(2).any(|w| w[0] == w[1])
            {
                return None;
            }
            r.enabled = it.next()? == "1";
            r.level = it.next()?.parse().ok()?;
            r.pan = it.next()?.parse().ok()?;
            r.amp_on = it.next()? == "1";
            r.cab_on = it.next()? == "1";
            r.distance = it.next()?.parse().ok()?;
            r.mic = it.next()?.parse().ok()?;
            r.bypass = it.next()? == "1";
            r.hp = it.next()?.parse().ok()?;
            r.lp = it.next()?.parse().ok()?;
            if !(20.0..=180.0).contains(&r.hp) || !(3000.0..=18000.0).contains(&r.lp) {
                return None;
            }
            if it.clone().next().is_some() {
                if matches!(it.clone().next(), Some("FX5" | "FX6" | "FX7")) {
                    if it.clone().next() == Some("FX7") {
                        let mut aux = parts.next()?.split_whitespace();
                        r.neural = aux.next()? == "1";
                        r.mic_b = aux.next()?.parse().ok()?;
                        r.blend = aux.next()?.parse().ok()?;
                        r.edge_b = aux.next()?.parse().ok()?;
                        r.distance_b = aux.next()?.parse().ok()?;
                        r.invert_b = aux.next()? == "1";
                        if r.mic_b > 2
                            || [r.blend, r.edge_b, r.distance_b]
                                .iter()
                                .any(|v| !(0.0..=100.0).contains(v))
                        {
                            return None;
                        }
                        if i == 0 && aux.clone().next().is_some() {
                            rack.feel = feel::Feel::read(aux)?;
                        }
                        if let Some(json) = parts.next() {
                            irs.models[i] = Some(nam::Model::parse(json).ok()?);
                        }
                    }
                    let count = if it.next()? == "FX5" {
                        23
                    } else {
                        r.extra.len()
                    };
                    for j in 0..count {
                        r.extra[j] = it.next()? == "1";
                        for v in &mut r.controls[j] {
                            *v = it.next()?.parse().ok()?;
                            if !(0.0..=100.0).contains(v) {
                                return None;
                            }
                        }
                    }
                }
            }
            if it.clone().next().is_some() {
                let taps: Vec<f32> = it
                    .take(2049)
                    .map(str::parse)
                    .collect::<Result<_, _>>()
                    .ok()?;
                if taps.len() != 2048
                    || !taps.iter().all(|v| v.is_finite())
                    || taps.iter().map(|v| v.abs()).sum::<f32>() > 5.01
                {
                    return None;
                }
                irs[i] = Some(Arc::new(taps));
            }
            if r.mic > 2
                || [r.level, r.pan, r.distance]
                    .iter()
                    .any(|k| !(0.0..=100.0).contains(k))
            {
                return None;
            }
        }
        count += 1
    }
    if count != 3 && count != 1 {
        return None;
    }
    rack.sync();
    Some((rack, irs))
}
fn load(slot: usize) -> Option<(Rack, Impulses)> {
    let file = path(slot);
    let data = fs::read_to_string(file.with_extension("v7"))
        .or_else(|_| fs::read_to_string(file.with_extension("v6")))
        .or_else(|_| fs::read_to_string(file.with_extension("v5")))
        .or_else(|_| fs::read_to_string(file.with_extension("rack")))
        .or_else(|_| fs::read_to_string(file))
        .ok()?;
    decode(&data)
}
struct Volt {
    panel: Option<std::thread::JoinHandle<Result<(), String>>>,
    drivers: Devices,
    driver: usize,
    buffer: usize,
    realism: bool,
    new_sets: bool,
    mouth: mouth::Mouth,
    desk: desk::Desk,
    undo: Option<(Rack, Impulses)>,
    focused: usize,
    tab: usize,
    search: String,
    page: usize,
    gear_drag: Option<usize>,
    tuning: bool,
    reference: i32,
    ir: Impulses,
    rack: Rack,
    selected: usize,
    drag: Option<(usize, usize)>,
    cab_window: bool,
    bus: Option<Arc<Bus>>,
    devices: [Devices; 2],
    sel: [usize; 2],
    ch: usize,
    settings: bool,
    fast: bool,
    demo: bool,
    m: [f32; 2],
    slot: usize,
    label: String,
    msg: String,
}
impl Volt {
    fn output_id(&self) -> String {
        if self.driver == 0 {
            self.devices[1][self.sel[1]].1.clone()
        } else {
            format!("{}/{}", self.drivers[self.driver].1, self.buffer)
        }
    }
    fn new() -> Self {
        let (rack, ir) = load(0).unwrap_or_else(|| (Rack::new(preset(12)), Default::default()));
        let devices = [list(true), list(false)];
        let saved = fs::read_to_string(path(0).with_file_name("io.json"))
            .ok()
            .and_then(|v| serde_json::from_str::<serde_json::Value>(&v).ok())
            .unwrap_or_default();
        let sel = std::array::from_fn(|i| {
            devices[i]
                .iter()
                .position(|v| Some(v.1.as_str()) == saved[i].as_str())
                .unwrap_or(0)
        });
        let mut drivers = vec![("WASAPI".to_string(), String::new())];
        drivers.extend(asio::drivers());
        let driver = drivers
            .iter()
            .position(|v| Some(v.1.as_str()) == saved[4].as_str())
            .unwrap_or(0);
        let buffer = saved[5]
            .as_u64()
            .filter(|v| matches!(v, 64 | 128 | 256 | 512))
            .unwrap_or(0) as usize;
        Self {
            panel: None,
            driver,
            drivers,
            buffer,
            realism: false,
            new_sets: true,
            mouth: Default::default(),
            desk: desk::Desk::new(),
            undo: None,
            focused: 7,
            tab: 1,
            search: String::new(),
            page: 0,
            gear_drag: None,
            ir,
            selected: 0,
            drag: None,
            cab_window: false,
            tuning: false,
            reference: 440,
            rack,
            bus: None,
            devices,
            sel,
            ch: saved[2].as_u64().unwrap_or(0).min(3) as usize,
            settings: false,
            fast: saved[3].as_bool().unwrap_or(false),
            demo: false,
            m: [0.; 2],
            slot: 1,
            label: if path(0).exists()
                || path(0).with_extension("rack").exists()
                || path(0).with_extension("v5").exists()
                || path(0).with_extension("v6").exists()
                || path(0).with_extension("v7").exists()
            {
                "Last session"
            } else {
                PRE[12]
            }
            .into(),
            msg: "Choose Audio I/O to connect a guitar".into(),
        }
    }
    fn stop(&mut self) {
        self.finish_take();
        if let Some(bus) = self.bus.take() {
            if !self.tuning {
                self.desk.pos = bus.session.position.load(Relaxed) as usize;
            }
            bus.stop.store(true, Release)
        }
        self.tuning = false;
        self.m = [0.; 2];
        self.msg = "Standby".into()
    }
    fn play(&mut self, demo: bool) {
        let toggle = self.bus.as_ref().is_some_and(|b| !b.session.monitor_only)
            && !self.tuning
            && demo == self.demo;
        self.stop();
        if !toggle {
            self.demo = demo;
            self.desk.c.reamp = false;
            self.bus = Some(Bus::start(
                self.rack,
                false,
                self.devices[0][self.sel[0]].1.clone(),
                self.output_id(),
                self.ch,
                demo,
                self.ir.clone(),
                self.fast,
                session::Session::new(self.desk.c.clone(), self.desk.pos, false, false),
            ))
        }
    }
}
impl Drop for Volt {
    fn drop(&mut self) {
        self.mouth.end();
        self.stop();
        self.desk.wait();
        if !cfg!(test) && std::env::var_os("EFRAME_SCREENSHOT_TO").is_none() {
            let _ = save(0, self.rack, &self.ir);
            let config = serde_json::json!([
                self.devices[0][self.sel[0]].1,
                self.devices[1][self.sel[1]].1,
                self.ch,
                self.fast,
                self.drivers[self.driver].1,
                self.buffer
            ]);
            let _ = fs::write(path(0).with_file_name("io.json"), config.to_string());
        }
    }
}
impl eframe::App for Volt {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui)
    }
}
impl Volt {
    fn draw(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if let Some(file) =
            ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()))
        {
            if self.desk.open
                && file
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("wav"))
            {
                self.open_track(file);
            } else if file
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("nam"))
            {
                match nam::Model::load(&file) {
                    Ok(model) => {
                        self.stop();
                        self.undo = Some((self.rack, self.ir.clone()));
                        self.label = model.name.clone();
                        self.ir.models[self.selected] = Some(model);
                        let lane = &mut self.rack.lanes[self.selected];
                        lane.neural = true;
                        lane.amp_on = true;
                        lane.k[..6].fill(50.);
                        self.focus(self.selected, 7);
                        self.msg = "NAM loaded  /  check cab for full-rig captures".into();
                    }
                    Err(e) => self.msg = format!("NAM error  /  {e}"),
                }
            } else {
                self.stop();
                match ir::load(&file) {
                    Ok(taps) => {
                        self.ir[self.selected] = Some(Arc::new(taps));
                        self.msg = format!(
                            "IR loaded: {}",
                            file.file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .chars()
                                .take(35)
                                .collect::<String>()
                        );
                    }
                    Err(()) => self.msg = "IR error: use a 44.1/48/96 kHz PCM or float WAV".into(),
                }
            }
        }
        let area = ui.available_rect_before_wrap();
        ui.painter().rect_filled(area, 0, BG);
        let s = (area.width() / 1280.).min(area.height() / 820.);
        let o = area.center() - vec2(640., 410.) * s;
        ui.painter().rect_filled(
            Rect::from_min_size(o + vec2(946., 62.) * s, vec2(334., 699.) * s),
            0,
            rgb(24, 25, 27),
        );
        if ui
            .place(
                Rect::from_min_size(o + vec2(962., 74.) * s, vec2(302., 33.) * s),
                TextEdit::singleline(&mut self.search)
                    .hint_text("Search gear or effect type")
                    .desired_width(302. * s)
                    .font(FontId::proportional(15. * s)),
            )
            .changed()
        {
            self.page = 0
        }
        let v = Canvas { ui, o, s };
        if let Some(b) = &self.bus {
            ctx.request_repaint_after(Duration::from_millis(40));
            for i in 0..2 {
                self.m[i] = (self.m[i] * 0.79).max(f32::from_bits(b.meters[i].swap(0, Relaxed)))
            }
            let stopped = b.stop.load(Acquire);
            self.msg = b.status.lock().unwrap().clone();
            if stopped {
                self.desk.c.click = 0.;
                self.finish_take();
                self.bus = None;
                self.tuning = false;
                self.m = [0.; 2]
            }
        }
        if std::env::var_os("EFRAME_SCREENSHOT_TO").is_some() {
            match std::env::var("VOLT_VIEW").as_deref() {
                Ok("feel") => self.realism = true,
                Ok("new") => {
                    self.rack = bank::tool();
                    self.label = PRE[80].into();
                    self.tab = 3;
                    self.search = "Tool".into();
                }
                Ok("mouth") => {
                    self.mouth.open = true;
                    self.mouth.select(0, 17);
                    self.rack.lanes[0].install(0, 17);
                    self.focus(0, 17);
                }
                Ok("artists") => {
                    self.tab = 3;
                    self.search = "Steve Vai".into();
                    self.rack = Rack::new(preset(59));
                    self.label = PRE[59].into();
                }
                Ok("heads") => {
                    self.tab = 1;
                    self.page = 1;
                    self.rack = Rack::new(preset(20));
                    self.label = PRE[20].into();
                }
                Ok("io") => self.settings = true,
                Ok("cab") => self.focus(0, 8),
                Ok("pedals") => self.focus(0, 1),
                _ => {}
            }
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.mouth.end();
            self.mouth.open = false;
        }
        self.shortcuts(&ctx);
        self.poll_desk(&ctx);
        let running = self.bus.is_some();
        let monitoring = self.bus.as_ref().is_some_and(|b| b.session.monitor_only);
        v.boxx(0., 0., 1280., 61., 0, rgb(26, 28, 32));
        v.bolt(33., 30., 1.12, AMBER);
        v.logo(94., 28., "VOLT", 29., FG);
        v.line(147., 14., 147., 46., 1., LINE);
        v.line(0., 60., 1280., 60., 1., LINE);
        if v.btn(160., 12., 205., 37., &self.label, BG) {
            self.tab = 3;
            self.search.clear();
            self.page = 0
        }
        if v.btn(
            375.,
            12.,
            88.,
            37.,
            &format!("Slot {}  >", self.slot),
            PLATE,
        ) {
            self.slot = self.slot % 4 + 1
        }
        if v.btn(470., 12., 68., 37., "Save", PLATE) {
            self.label = if save(self.slot, self.rack, &self.ir).is_ok() {
                format!("Saved {}", self.slot)
            } else {
                "Save failed".into()
            }
        }
        if v.btn(545., 12., 68., 37., "Load", PLATE) {
            if let Some((mut rack, irs)) = load(self.slot) {
                if running {
                    rack.lanes[0].k[9] = self.rack.lanes[0].k[9];
                    self.stop()
                }
                self.undo = None;
                self.rack = rack;
                self.ir = irs;
                self.focus(0, 7);
                self.label = format!("Slot {}", self.slot)
            } else {
                self.label = "Empty slot".into()
            }
        }
        if v.btn(
            654.,
            12.,
            94.,
            37.,
            if self.tuning { "Stop tuner" } else { "Tuner" },
            if self.tuning { HOT } else { BG },
        ) {
            let enable = !self.tuning;
            self.stop();
            if enable {
                self.tuning = true;
                self.demo = false;
                self.bus = Some(Bus::start(
                    self.rack,
                    true,
                    self.devices[0][self.sel[0]].1.clone(),
                    String::new(),
                    self.ch,
                    false,
                    Default::default(),
                    false,
                    session::Session::new(Default::default(), 0, false, false),
                ));
            }
        }

        if v.btn(755., 12., 107., 37., "Audio I/O", BG) {
            self.settings = true
        }
        if v.btn(
            869.,
            12.,
            111.,
            37.,
            if running && self.demo && !monitoring {
                "Stop test"
            } else {
                "Test pluck"
            },
            if running && self.demo && !monitoring {
                HOT
            } else {
                BG
            },
        ) {
            self.play(true)
        }
        if v.btn(
            987.,
            12.,
            107.,
            37.,
            if running && !self.demo && !self.tuning {
                "Stop live"
            } else {
                "Live"
            },
            if running && !self.demo && !self.tuning {
                GREEN
            } else {
                BG
            },
        ) {
            self.play(false)
        }
        if v.btn(
            1100.,
            12.,
            69.,
            37.,
            if self.mouth.running() {
                "Cam ON"
            } else {
                "Mouth"
            },
            if self.mouth.running() { GREEN } else { PLATE },
        ) {
            self.mouth.open = true;
            if !self.mouth.running() {
                self.mouth.select(self.selected, self.focused);
            }
        }
        if v.btn(
            1175.,
            12.,
            99.,
            37.,
            if self.desk.open && self.desk.recording {
                "REC  /  Back"
            } else if self.desk.recording {
                "REC Studio"
            } else if self.desk.open {
                "Back to gear"
            } else {
                "Studio"
            },
            if self.desk.recording {
                HOT
            } else if self.desk.open {
                AMBER
            } else {
                PLATE
            },
        ) {
            if self.tuning {
                self.stop();
                self.desk.open = true;
            } else {
                self.desk.open = !self.desk.open;
            }
        }
        let before = self.rack;
        let old_ir = self.ir.clone();
        self.library(&v);
        if self.tuning {
            v.boxx(0., 62., 946., 413., 0, BG);
            v.text(473., 154., "CHROMATIC TUNER", 26., FG);
            let v = Canvas {
                ui,
                o: o + vec2(13., 89.) * s,
                s: s * 0.84,
            };
            let hz = self
                .bus
                .as_ref()
                .map(|b| f32::from_bits(b.hz.load(Relaxed)))
                .unwrap_or_default();
            let (note, cents) = if hz > 0. {
                tuner::note(hz, self.reference as f32)
            } else {
                ("--".into(), 0.)
            };
            let col = if hz == 0. {
                DIM
            } else if cents.abs() <= 3. {
                GREEN
            } else {
                HOT
            };
            v.text(116., 193., &note, 37., col);
            v.text(116., 229., &format!("{hz:.2} Hz"), 15., DIM);
            v.text(
                514.,
                180.,
                &if hz == 0. {
                    "Play one open string".into()
                } else if cents.abs() <= 3. {
                    format!("In tune   {cents:+.1} cents")
                } else {
                    format!(
                        "{}   {cents:+.1} cents",
                        if cents < 0. {
                            "Flat   /   Tighten"
                        } else {
                            "Sharp   /   Loosen"
                        }
                    )
                },
                16.,
                col,
            );
            v.line(224., 211., 804., 211., 2., LINE);
            for i in -10i32..=10 {
                let x = 514. + 29. * i as f32;
                let h = if i % 5 == 0 { 10. } else { 5. };
                v.line(
                    x,
                    211. - h,
                    x,
                    211. + h,
                    2.,
                    if i == 0 { GREEN } else { DIM },
                )
            }
            if hz > 0. {
                v.dot(514. + cents * 5.8, 211., 7., col)
            }
            v.text(236., 234., "-50", 12., DIM);
            v.text(514., 234., "0", 12., GREEN);
            v.text(794., 234., "+50", 12., DIM);
            v.text(943., 182., "A4 REFERENCE", 12., DIM);
            if v.btn(858., 199., 36., 33., "-", PLATE) {
                self.reference = (self.reference - 1).max(420)
            }
            v.text(944., 215., &format!("{} Hz", self.reference), 17., FG);
            if v.btn(994., 199., 36., 33., "+", PLATE) {
                self.reference = (self.reference + 1).min(460)
            }
        } else if self.desk.open {
            self.draw_desk(&v);
        } else {
            self.gear(&v)
        }
        self.routes(&v);
        v.boxx(0., 763., 1280., 57., 0, PLATE);
        for i in 0..2 {
            let x = if i == 0 { 79. } else { 1044. };
            v.text(x + 82., 779., ["INPUT", "OUTPUT"][i], 11., DIM);
            for j in 0..28 {
                v.boxx(
                    x + 6. * j as f32,
                    792.,
                    4.,
                    12.,
                    1,
                    if 28. + 12. * self.m[i].log10() > j as f32 {
                        if j > 25 {
                            HOT
                        } else {
                            GREEN
                        }
                    } else {
                        BG
                    },
                )
            }
        }
        v.knob(
            40.,
            783.,
            13.,
            10,
            &mut self.rack.lanes[0].k[10],
            "Trim",
            HOT,
        );
        v.knob(
            1244.,
            783.,
            13.,
            9,
            &mut self.rack.lanes[0].k[9],
            "Out",
            HOT,
        );
        v.text(
            478.,
            792.,
            &self.msg,
            13.,
            if self.msg.contains("error") { HOT } else { FG },
        );
        if let Some(b) = self
            .bus
            .as_ref()
            .filter(|_| !self.demo && !self.tuning && !self.desk.c.reamp && !self.desk.recording)
        {
            let state = b.loop_mode.load(Relaxed);
            if v.btn(
                706.,
                774.,
                166.,
                34.,
                match state {
                    1 => "Finish / loop",
                    2 => "Looping dry input",
                    _ => "Record DI  /  8s",
                },
                match state {
                    1 => HOT,
                    2 => GREEN,
                    _ => BG,
                },
            ) && state < 2
            {
                b.loop_mode.store(state + 1, Relaxed)
            }
            if v.btn(886., 774., 123., 34., "Clear loop", BG) {
                b.loop_mode.store(0, Relaxed)
            }
        } else {
            v.text(
                859.,
                792.,
                if self.desk.recording {
                    "Recording   /   Open Studio to finish"
                } else if self.desk.open {
                    "Drop a WAV track in Studio"
                } else if self.ir[self.selected].is_some() {
                    "External IR active"
                } else {
                    "Drop .nam head or WAV cab IR"
                },
                13.,
                DIM,
            );
        }
        self.rack.sync();
        if self.rack != before || self.ir != old_ir {
            if self.rack.lanes[self.selected].order != before.lanes[self.selected].order
                || self.rack.lanes[self.selected].a != before.lanes[self.selected].a
                || self.rack.lanes[self.selected].c != before.lanes[self.selected].c
                || self.rack.lanes[self.selected].neural != before.lanes[self.selected].neural
                || self.ir != old_ir
            {
                self.undo = Some((before, old_ir));
            }
        }

        if self.cab_window {
            let row = self.selected;
            let lane = &mut self.rack.lanes[row];
            Window::new(format!(
                "Path {}  /  Cabinet and microphone",
                ["A", "B", "C"][row]
            ))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut self.cab_window)
            .show(&ctx, |ui| {
                ui.set_min_width(355.);
                ui.checkbox(&mut lane.cab_on, "Cabinet enabled");
                ui.add_enabled_ui(self.ir[row].is_none(), |ui| {
                    for j in 0..CABS.len().div_ceil(3) {
                        ui.horizontal(|ui| {
                            for i in j * 3..(j * 3 + 3).min(CABS.len()) {
                                ui.selectable_value(&mut lane.c, i, CABS[i]);
                            }
                        });
                    }
                });
                ui.separator();
                ui.label("Mic A");
                ui.horizontal(|ui| {
                    for (i, name) in ["Dynamic", "Ribbon", "Condenser"].iter().enumerate() {
                        ui.selectable_value(&mut lane.mic, i, *name);
                    }
                });
                ui.add(Slider::new(&mut lane.k[6], 0.0..=100.0).text("Center to edge"));
                ui.add(Slider::new(&mut lane.distance, 0.0..=100.0).text("Near to far"));
                ui.separator();
                ui.horizontal(|ui| {
                    ui.strong("Mic B");
                    ui.checkbox(&mut lane.invert_b, "Flip polarity");
                });
                ui.horizontal(|ui| {
                    for (i, name) in ["Dynamic", "Ribbon", "Condenser"].iter().enumerate() {
                        ui.selectable_value(&mut lane.mic_b, i, *name);
                    }
                });
                ui.add(Slider::new(&mut lane.edge_b, 0.0..=100.).text("B center to edge"));
                ui.add(Slider::new(&mut lane.distance_b, 0.0..=100.).text("B near to far"));
                ui.add(
                    Slider::new(&mut lane.blend, 0.0..=100.)
                        .suffix("%")
                        .text("Mic B blend"),
                );
                ui.horizontal(|ui| {
                    for (mix, label) in [(0., "Solo A"), (50., "Equal mix"), (100., "Solo B")] {
                        if ui.button(label).clicked() {
                            lane.blend = mix;
                        }
                    }
                });
                ui.separator();
                ui.label("Cabinet filters");
                ui.add(
                    Slider::new(&mut lane.hp, 20.0..=180.0)
                        .suffix(" Hz")
                        .text("Low cut"),
                );
                ui.add(
                    Slider::new(&mut lane.lp, 3000.0..=18000.0)
                        .suffix(" Hz")
                        .text("High cut"),
                );
                if ui.button("Reset microphone and filters").clicked() {
                    lane.blend = 0.;
                    lane.mic_b = 1;
                    lane.edge_b = 55.;
                    lane.distance_b = 18.;
                    lane.invert_b = false;
                    lane.hp = 48.;
                    lane.lp = 8900.;
                    lane.mic = 0;
                    lane.distance = 0.;
                    lane.k[6] = 38.;
                }
                ui.label("Drop a WAV cabinet IR onto the app for this path.");
            });
        }
        if let Some(b) = &self.bus {
            let mut live = self.rack;
            self.mouth.drive(&mut live);
            *b.rig.lock().unwrap() = live;
            *b.session.config.lock().unwrap() = self.desk.c.clone();
        }
        self.mouth.panel(&ctx, &self.rack);
        self.feel_panel(&ctx);
        if let Some(task) = &self.panel {
            ctx.request_repaint_after(Duration::from_millis(150));
            if task.is_finished() {
                self.msg = match self.panel.take().unwrap().join() {
                    Ok(Ok(())) => "Driver panel closed".into(),
                    Ok(Err(e)) => e,
                    _ => "Driver panel failed".into(),
                };
            }
        }
        if self.settings {
            let mut check = false;
            let mut stop = false;
            let running = self.bus.is_some();
            Window::new("Audio I/O")
                .fade_in(false)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .open(&mut self.settings)
                .show(&ctx, |ui| {
                    ui.label("Use wired headphones. Start with low output to avoid feedback.");
                    if running && ui.button("Stop audio to change devices").clicked() {
                        stop = true;
                    }
                    ui.separator();
                    ui.add_enabled_ui(!running, |ui| {
                        ui.label("Audio driver");
                        ComboBox::from_id_salt("driver").width(460.).selected_text(&self.drivers[self.driver].0).show_ui(ui,|ui|{
                            for (i,(name,_)) in self.drivers.iter().enumerate(){ui.selectable_value(&mut self.driver,i,name);}
                        });
                        if self.driver!=0 {
                            ui.horizontal(|ui|{
                                if ui.add_enabled(self.panel.is_none(),Button::new("Driver settings")).clicked(){
                                    self.panel=Some(asio::panel(self.drivers[self.driver].1.clone()));
                                    self.msg="ASIO settings open".into();
                                }
                                ui.label("48 kHz  /  Outputs 1 + 2  /  Driver routing");
                            });
                            ui.horizontal(|ui|{
                                ui.label("Frames");ui.selectable_value(&mut self.buffer,0,"Auto");
                                for frames in [64,128,256,512]{ui.selectable_value(&mut self.buffer,frames,frames.to_string());}
                            });
                            ui.small("Unsupported sizes use the driver preference. Tuner uses the WASAPI input.");
                        }
                        for i in 0..2 {
                            if self.driver!=0&&i==1{continue;}
                            ui.label(if self.driver!=0{"Tuner input only"}else{["Guitar input", "Playback device"][i]});
                            ComboBox::from_id_salt(i)
                                .width(460.)
                                .selected_text(&self.devices[i][self.sel[i]].0)
                                .show_ui(ui, |ui| {
                                    for (j, (name, _)) in self.devices[i].iter().enumerate() {
                                        ui.selectable_value(&mut self.sel[i], j, name);
                                    }
                                });
                        }
                        ui.horizontal(|ui| {
                            ui.label("Input channel");
                            for i in 0..4 {
                                ui.selectable_value(&mut self.ch, i, format!("{}", i + 1));
                            }
                        });
                        if self.driver==0{ui.checkbox(&mut self.fast, "Low latency WASAPI (experimental)");
                        ui.label("Unsupported devices use standard buffering.");}
                        ui.horizontal(|ui| {
                            if ui.button("Refresh devices").clicked() {
                                let devices = [list(true), list(false)];
                                self.sel = std::array::from_fn(|i| {
                                    devices[i]
                                        .iter()
                                        .position(|d| d.1 == self.devices[i][self.sel[i]].1)
                                        .unwrap_or(0)
                                });
                                self.devices = devices;
                                let keep=self.drivers[self.driver].1.clone();
                                self.drivers.truncate(1);self.drivers.extend(asio::drivers());
                                self.driver=self.drivers.iter().position(|d|d.1==keep).unwrap_or(0);
                            }
                            if ui.button("Use system defaults").clicked() {
                                self.driver=0;self.buffer=0;self.sel = [0; 2];
                                self.ch = 0;
                                self.fast = false;
                            }
                        });
                        ui.separator();
                        check = ui
                            .button(
                                RichText::new("Check output   /   L → R")
                                    .strong()
                                    .color(GREEN),
                            )
                            .clicked();
                        ui.label(
                            "Two quiet tones bypass the rig and Out knob. Guitar input stays off.",
                        );
                    });
                    ui.colored_label(if self.msg.contains("error") { HOT } else { FG }, &self.msg);
                    if !self.rack.lanes.iter().any(|r| r.enabled && r.level > 0.) {
                        ui.colored_label(HOT, "Enable a path and turn up its Level.");
                    }
                    if self.rack.lanes[0].k[9] == 0. {
                        ui.colored_label(HOT, "Rig output is muted. Turn up Out at bottom right.");
                    }
                });
            if stop {
                self.stop();
            }
            if check {
                self.demo = true;
                let mut session =
                    session::Session::new(Default::default(), self.desk.pos, false, false);
                session.speaker_check = true;
                self.bus = Some(Bus::start(
                    self.rack,
                    false,
                    String::new(),
                    self.output_id(),
                    0,
                    true,
                    Default::default(),
                    self.fast,
                    session,
                ));
                ctx.request_repaint();
            }
        }
    }
}
fn main() -> eframe::Result {
    let mut opt = eframe::NativeOptions::default();
    opt.viewport = ViewportBuilder::default()
        .with_inner_size(if std::env::var_os("VOLT_SMALL").is_some() {
            [960., 615.]
        } else {
            [1280., 820.]
        })
        .with_min_inner_size([960., 615.]);
    eframe::run_native(
        "Volt  /  Guitar Rig",
        opt,
        Box::new(|cc| {
            finish::setup(&cc.egui_ctx);
            Ok(Box::new(Volt::new()))
        }),
    )
}

#[test]
fn rack_roundtrip() {
    let mut r = Rack::new(preset(15));
    r.lanes[1].enabled = true;
    r.lanes[1].order.rotate_right(3);
    r.lanes[1].install(0, 29);
    r.lanes[1].controls[20] = [61., 85.];
    r.lanes[1].mic = 2;
    r.lanes[1].pan = 8.;
    r.lanes[2].lp = 4500.;
    r.sync();
    let mut irs: Impulses = Default::default();
    irs[1] = Some(Arc::new(vec![0.00015; 2048]));
    let text = encode(r, &irs);
    assert_eq!(decode(&text), Some((r, irs)));
    let legacy = text
        .split_whitespace()
        .take(34)
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(decode(&legacy).unwrap().0.lanes[0].a, r.lanes[0].a);
    assert!(decode("0 1").is_none());
}

#[test]
fn editor() {
    let ctx = Context::default();
    finish::setup(&ctx);
    let mut app = Volt::new();
    app.rack = Rack::new(preset(12));
    app.focus(0, 1);
    fn frame(app: &mut Volt, ctx: &Context, events: Vec<Event>) {
        let _ = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 820.))),
                events,
                ..Default::default()
            },
            |ui| app.draw(ui),
        );
    }
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    frame(&mut app, &ctx, vec![]);
    let a = pos2(249., 553.);
    let b = pos2(631., 553.);
    frame(
        &mut app,
        &ctx,
        vec![Event::PointerMoved(a), button(a, true)],
    );
    frame(&mut app, &ctx, vec![Event::PointerMoved(b)]);
    frame(&mut app, &ctx, vec![button(b, false)]);
    assert_eq!(app.rack.lanes[0].order, [0, 1, 3, 7, 8, 4, 5, 2, 6]);
    frame(&mut app, &ctx, vec![]);
    let from = pos2(1218., 505.);
    let to = pos2(631., 553.);
    frame(
        &mut app,
        &ctx,
        vec![Event::PointerMoved(from), button(from, true)],
    );
    frame(&mut app, &ctx, vec![Event::PointerMoved(to)]);
    frame(&mut app, &ctx, vec![button(to, false)]);
    assert_eq!(app.rack.lanes[0].order[7], 13);
    assert!(app.rack.lanes[0].active(13));
    let click = |app: &mut Volt, p| {
        frame(app, &ctx, vec![Event::PointerMoved(p), button(p, true)]);
        frame(app, &ctx, vec![button(p, false)]);
    };
    click(&mut app, pos2(903., 636.));
    assert!(app.rack.lanes[1].enabled);
    assert_eq!(app.selected, 1);
    click(&mut app, pos2(302., 502.));
    frame(&mut app, &ctx, vec![]);
    click(&mut app, pos2(651., 385.));
    assert!(app.cab_window);
    app.cab_window = false;
    app.tab = 3;
    app.search = "Octave Bass".into();
    frame(&mut app, &ctx, vec![]);
    click(&mut app, pos2(1090., 215.));
    assert_eq!(app.focused, 32);
    let row = app.selected;
    assert_eq!(app.rack.lanes[row].order[0], 32);
    frame(&mut app, &ctx, vec![]);
    click(&mut app, pos2(260., 360.));
    assert_eq!(app.rack.lanes[row].controls[23], [100., 100.]);
    click(&mut app, pos2(136., 360.));
    assert_eq!(app.rack.lanes[row].controls[23], [0., 100.]);
    click(&mut app, pos2(1180., 30.));
    assert!(app.desk.open);
    frame(&mut app, &ctx, vec![]);
    let first = app.rack;
    click(&mut app, pos2(714., 345.));
    app.rack.lanes[0].k[0] = 14.;
    click(&mut app, pos2(714., 395.));
    click(&mut app, pos2(823., 346.));
    assert_eq!(app.rack, first);
    click(&mut app, pos2(833., 396.));
    assert_eq!(app.rack.lanes[0].k[0], 14.);
    click(&mut app, pos2(579., 340.));
    assert_eq!(app.desk.c.bpm, 111);
    app.desk.open = false;
    app.tab = 3;
    app.search.clear();
    app.page = 0;
    frame(&mut app, &ctx, vec![]);
    app.new_sets = true;
    frame(&mut app, &ctx, vec![]);
    click(&mut app, pos2(1146., 725.));
    assert_eq!(app.search, "Tool");
    frame(&mut app, &ctx, vec![]);
    click(&mut app, pos2(1075., 214.));
    assert_eq!(app.rack.lanes[0].a, 16);
    assert_eq!(app.rack.lanes[1].a, 33);
    assert!(app.rack.lanes[1].enabled && !app.rack.lanes[2].enabled);
    app.new_sets = false;
    frame(&mut app, &ctx, vec![]);
    click(&mut app, pos2(1146., 725.));
    assert_eq!(app.search, "Korn");
    frame(&mut app, &ctx, vec![]);
    let original_rack = app.rack;
    click(&mut app, pos2(1088., 355.));
    assert_eq!(app.rack.lanes.map(|r| r.a), [15, 16, 31]);
    assert!(app.rack.lanes.iter().all(|r| r.enabled));
    frame(&mut app, &ctx, vec![]);
    click(&mut app, pos2(654., 500.));
    assert_eq!(app.rack, original_rack);
    app.tab = 1;
    app.search.clear();
    app.page = 2;
    frame(&mut app, &ctx, vec![]);
    click(&mut app, pos2(1178., 458.));
    assert_eq!(app.rack.lanes[app.selected].a, 31);
    app.tab = 2;
    frame(&mut app, &ctx, vec![]);
    click(&mut app, pos2(1011., 589.));
    assert_eq!(app.rack.lanes[app.selected].c, 6);
    app.focus(0, 7);
    frame(&mut app, &ctx, vec![]);
    click(&mut app, pos2(466., 451.));
    assert!(app.realism);
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    app.realism = false;
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    click(&mut app, pos2(803., 30.));
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    assert!(app.settings);
    let out = ctx.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280., 820.))),
            ..Default::default()
        },
        |ui| app.draw(ui),
    );
    let check = out
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text().contains("Check output") => Some(t.pos),
            _ => None,
        })
        .expect("speaker check visible in Audio I/O");
    assert!(check.x > 0. && check.y > 0. && check.x < 1200. && check.y < 800.);
}

#[test]
fn pitch_rig_versions() {
    let mut rack = legacy_rack(1);
    rack.sync();
    let mut irs: Impulses = Default::default();
    irs[0] = Some(Arc::new(vec![0.00015; 2048]));
    let old = encode(rack, &irs)
        .lines()
        .map(|line| {
            let mut words = line
                .split('\t')
                .next()
                .unwrap()
                .split_whitespace()
                .collect::<Vec<_>>();
            let i = words.iter().position(|v| *v == "FX7").unwrap();
            words[i] = "FX5";
            words.drain(i + 70..i + 73);
            words.join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(decode(&old), Some((rack, irs.clone())));
    rack.lanes[0].install(0, 32);
    rack.lanes[0].controls[23] = [82., 43.];
    assert_eq!(decode(&encode(rack, &irs)), Some((rack, irs)));
}
#[test]
fn neural_slot() {
    let mut rack = Rack::new(preset(19));
    rack.sync();
    rack.lanes[0].invert_b = true;
    let mut files = Impulses::default();
    files.models[0] = Some(nam::Model::parse(include_str!("copper.nam")).unwrap());
    files[0] = Some(Arc::new(vec![0.00015; 2048]));
    let saved = encode(rack, &files);
    assert_eq!(decode(&saved), Some((rack, files)));
    assert!(decode(&saved.replace("LSTM", "WaveNet")).is_none());
    let last = encode(Rack::new(preset(1)), &Impulses::default())
        .lines()
        .map(|line| line.split('\t').next().unwrap().replace("FX7", "FX6"))
        .collect::<Vec<_>>()
        .join("\n");
    let r = decode(&last).unwrap().0;
    assert!(!r.lanes[0].neural && r.lanes[0].blend == 0.);
}

#[test]
fn expanded_rigs() {
    for i in 20..PRE.len() {
        let mut rack = if bank::AAL.contains(&i) {
            bank::animals(i)
        } else if i == bank::TOOL {
            bank::tool()
        } else if i == bank::STACK {
            bank::stack()
        } else {
            Rack::new(preset(i))
        };
        rack.sync();
        assert_eq!(
            decode(&encode(rack, &Impulses::default())).unwrap().0,
            rack,
            "{}",
            PRE[i]
        );
        for r in rack.lanes {
            let mut ids = r.order;
            ids.sort();
            assert!(ids.windows(2).all(|pair| pair[0] != pair[1]));
            assert!(ids.contains(&7) && ids.contains(&8));
        }
    }
}
impl Volt {
    fn feel_panel(&mut self, ctx: &Context) {
        if !self.realism {
            return;
        }
        let f = &mut self.rack.feel;
        Window::new("Realism   /   All paths")
            .open(&mut self.realism)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.set_width(493.);
                ui.spacing_mut().slider_width = 195.;
                ui.colored_label(AMBER, "01    PICKUP  /  CABLE");
                ui.horizontal(|ui| {
                    for (i, t) in [
                        "Original",
                        "Single coil",
                        "Humbucker",
                        "Hot humbucker",
                        "P-90",
                    ]
                    .iter()
                    .enumerate()
                    {
                        ui.selectable_value(&mut f.pickup, i as u8, *t);
                    }
                });
                ui.add_enabled_ui(f.pickup != 0, |ui| {
                    ui.add(
                        Slider::new(&mut f.load, 47..=2200)
                            .logarithmic(true)
                            .suffix(" kΩ")
                            .text("Input impedance"),
                    );
                    ui.add(
                        Slider::new(&mut f.cable, 100..=1200)
                            .suffix(" pF")
                            .text("Cable capacitance"),
                    );
                });
                ui.separator();
                ui.colored_label(AMBER, "02    TUBES  /  POWER  /  SPEAKER");
                ui.add(Slider::new(&mut f.definition, 0..=100).suffix("%").text("Definition"))
                    .on_hover_text("0% restores the original response. Raise for tighter drive, clearer mids and more pick detail.");
                ui.horizontal(|ui| {
                    for j in 0..2 {
                        ui.label(if j == 0 { "V1 input" } else { "V2 recovery" });
                        let types = ["Stock", "12AX7", "12AT7", "12AU7"];
                        ComboBox::from_id_salt(("triode", j))
                            .selected_text(types[f.pre[j] as usize])
                            .show_ui(ui, |ui| {
                                for (i, t) in types.iter().enumerate() {
                                    ui.selectable_value(&mut f.pre[j], i as u8, *t);
                                }
                            });
                    }
                });
                ui.horizontal(|ui| {
                    for (i, t) in ["Stock", "EL34", "6L6", "EL84", "KT88"].iter().enumerate() {
                        ui.selectable_value(&mut f.tube, i as u8, *t);
                    }
                });
                ui.small("Tube and transformer controls affect modeled tube heads only.");
                for (v, t) in [
                    (&mut f.iron, "Transformer saturation"),
                    (&mut f.sag, "Supply sag"),
                    (&mut f.breakup, "Cone breakup · built-in cabinets"),
                    (&mut f.excursion, "Speaker excursion"),
                    (&mut f.drift, "Component variation"),
                ] {
                    ui.add(Slider::new(v, 0..=100).suffix("%").text(t));
                }
                ui.separator();
                ui.colored_label(AMBER, "03    STEREO  /  ANALOG");
                ui.add(
                    Slider::new(&mut f.spread, 0..=100)
                        .suffix("%")
                        .text("Auto double tracking"),
                );
                ui.add_enabled(
                    f.spread > 0,
                    Slider::new(&mut f.timing, 8..=34)
                        .suffix(" ms")
                        .text("Right take delay"),
                );
                ui.add(Slider::new(&mut f.hiss, 0..=100).suffix("%").text("Hiss"));
                ui.horizontal(|ui| {
                    ui.add(Slider::new(&mut f.hum, 0..=100).suffix("%").text("Hum"));
                    ui.selectable_value(&mut f.mains, 50, "50 Hz");
                    ui.selectable_value(&mut f.mains, 60, "60 Hz");
                });
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Reset").clicked() {
                        *f = Default::default();
                    }
                    if ui.button("Warm combo").clicked() {
                        *f = feel::Feel {
                            pickup: 1,
                            tube: 3,
                            iron: 63,
                            sag: 78,
                            drift: 32,
                            ..Default::default()
                        };
                    }
                    if ui.button("Tight rhythm").clicked() {
                        *f = feel::Feel {
                            pickup: 2,
                            tube: 2,
                            iron: 26,
                            sag: 21,
                            breakup: 27,
                            spread: 88,
                            drift: 25,
                            ..Default::default()
                        };
                    }
                    if ui.button("Noise off").clicked() {
                        f.hum = 0;
                        f.hiss = 0;
                    }
                });
            });
    }
}
#[test]
fn feel_roundtrip() {
    let mut r = Rack::new(preset(12));
    r.sync();
    r.feel = feel::Feel {
        pickup: 3,
        tube: 2,
        drift: 44,
        definition: 73,
        pre: [1, 3],
        spread: 90,
        hum: 12,
        ..Default::default()
    };
    let s = encode(r, &Default::default());
    assert_eq!(decode(&s).unwrap().0, r);
    assert_eq!(
        decode(&s.replace(&r.feel.encode(), "")).unwrap().0.feel,
        Default::default()
    );
    let saved = r.feel.encode();
    let old = saved.strip_suffix(" 73").unwrap();
    assert_eq!(decode(&s.replace(&saved, old)).unwrap().0.feel.definition, 0);
    assert!(decode(&s.replace(&saved, &format!("{old} 101"))).is_none());
    assert!(decode(&s.replace(" R1 3 ", " R1 9 ")).is_none());
}
