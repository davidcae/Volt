use super::*;
use crate::session::{self, Controls, Recorder, Session, Track, RATE};
use std::{
    path::PathBuf,
    thread::{self, JoinHandle},
    time::Instant,
};

type Snapshot = (Rack, Impulses, String);
#[derive(Default)]
pub(super) struct Desk {
    pub open: bool,
    pub c: Controls,
    pub pos: usize,
    pub recording: bool,
    frames: usize,
    lead: usize,
    count_in: bool,
    notice: String,
    last: Option<PathBuf>,
    job: Option<JoinHandle<Result<PathBuf, String>>>,
    loading: Option<JoinHandle<Result<Arc<Track>, String>>>,
    snaps: [Option<Snapshot>; 2],
    current: Option<usize>,
    tap: Option<Instant>,
    taps: Vec<f32>,
}
impl Desk {
    pub fn new() -> Self {
        let mut d = Self::default();
        if std::env::var_os("EFRAME_SCREENSHOT_TO").is_some() {
            if let Some(t) =
                std::env::var_os("VOLT_PREVIEW").and_then(|p| Track::load(&PathBuf::from(p)).ok())
            {
                d.open = true;
                d.c.end = t.samples.len();
                d.c.track = Some(t);
            }
        }
        d
    }
    pub fn wait(&mut self) {
        if let Some(h) = self.job.take() {
            let _ = h.join();
        }
    }
}
fn clock(n: usize) -> String {
    format!(
        "{:02}:{:02}.{}",
        n / RATE / 60,
        n / RATE % 60,
        n / (RATE / 10) % 10
    )
}
fn db(x: f32) -> String {
    if x <= 0.00001 {
        "-- dB".into()
    } else {
        format!("{:.1} dB", 20. * x.log10())
    }
}
fn short(t: &str, n: usize) -> String {
    t.chars().take(n).collect()
}
impl Volt {
    fn new_monitor(&mut self) {
        if self.bus.is_none() {
            self.demo = true;
            self.bus = Some(Bus::start(
                self.rack,
                false,
                String::new(),
                self.output_id(),
                0,
                true,
                self.ir.clone(),
                self.fast,
                Session::new(self.desk.c.clone(), self.desk.pos, false, true),
            ));
        }
    }
    fn seek_track(&mut self, p: usize) {
        self.desk.pos = p;
        if let Some(b) = &self.bus {
            b.session.seek.store(p as u32, Release);
        }
    }
    pub(super) fn open_track(&mut self, p: PathBuf) {
        if self.desk.recording {
            self.desk.notice = "Finish the current take before loading audio.".into();
            return;
        }
        self.desk.loading = Some(thread::spawn(move || Track::load(&p)));
        self.desk.notice = "Reading WAV...".into();
    }
    pub(super) fn finish_take(&mut self) {
        if !self.desk.recording {
            return;
        }
        self.desk.recording = false;
        self.desk.lead = 0;
        if let Some(rec) = self
            .bus
            .as_ref()
            .and_then(|b| b.session.record.lock().unwrap().take())
        {
            self.desk.frames = rec.frames;
            match rec.finish() {
                Ok(p) => {
                    self.desk.last = Some(p);
                    self.desk.notice =
                        "Saved DI and stereo rig WAVs. Last DI loads the dry take.".into();
                }
                Err(e) => self.desk.notice = e.to_string(),
            }
        }
    }
    pub(super) fn poll_desk(&mut self, ctx: &Context) {
        if self.desk.job.is_some() || self.desk.loading.is_some() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        if self.desk.loading.as_ref().is_some_and(|h| h.is_finished()) {
            match self.desk.loading.take().unwrap().join() {
                Ok(Ok(t)) => {
                    let di = t.name.to_ascii_lowercase().ends_with("-di.wav");
                    if di || self.demo || self.tuning {
                        self.stop();
                    }
                    if let Some(b) = &self.bus {
                        b.session.playing.store(false, Release);
                    }
                    self.desk.c.end = t.samples.len();
                    self.desk.c.start = 0;
                    self.desk.c.track = Some(t);
                    self.desk.c.reamp = di;
                    self.seek_track(0);
                    self.desk.notice = if di {
                        "DI loaded in Reamp. Choose a rig and press Play or Export WAV."
                    } else {
                        "Ready. Backing bypasses the rig. Reamp sends the file through it."
                    }
                    .into();
                }
                Ok(Err(e)) => self.desk.notice = e,
                Err(_) => self.desk.notice = "Cannot open track".into(),
            }
        }
        if self.desk.job.as_ref().is_some_and(|h| h.is_finished()) {
            self.desk.notice = match self.desk.job.take().unwrap().join() {
                Ok(Ok(p)) => format!(
                    "Saved {}",
                    p.file_name().unwrap_or_default().to_string_lossy()
                ),
                Ok(Err(e)) => e,
                Err(_) => "Export failed".into(),
            }
        }
        if self.desk.c.click == 0.
            && self
                .bus
                .as_ref()
                .is_some_and(|b| b.session.monitor_only && !b.session.playing.load(Acquire))
        {
            self.stop();
        }
        if let Some(b) = &self.bus {
            if !self.tuning {
                self.desk.pos = b.session.position.load(Acquire) as usize;
            }
            if self.desk.recording {
                let mut done = false;
                if let Ok(lock) = b.session.record.try_lock() {
                    if let Some(rec) = &*lock {
                        self.desk.frames = rec.frames;
                        self.desk.lead = rec.lead;
                        done = rec.failed || rec.frames >= 600 * RATE;
                    }
                }
                if done {
                    self.finish_take();
                }
            }
        }
    }
    pub(super) fn shortcuts(&mut self, ctx: &Context) {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.desk.c.click = 0.;
            self.stop();
            return;
        }
        if ctx.egui_wants_keyboard_input() || self.tuning || self.settings || self.cab_window {
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::F2)) {
            self.desk.open = !self.desk.open;
        }
        if ctx.input(|i| i.key_pressed(Key::F3)) {
            self.recall(0);
        }
        if ctx.input(|i| i.key_pressed(Key::F4)) {
            self.recall(1);
        }
        if self.desk.open && ctx.input(|i| i.key_pressed(Key::Space)) {
            self.transport();
        }
    }
    fn recall(&mut self, n: usize) {
        if let Some((mut rack, ir, name)) = self.desk.snaps[n].clone() {
            if self.ir != ir {
                self.stop();
                self.desk.notice = "Different model or cab file. Restart playback.".into();
            }
            rack.lanes[0].k[9] = self.rack.lanes[0].k[9];
            rack.sync();
            self.ir = ir;
            self.rack = rack;
            self.label = name;
            self.focused = 7;
            self.desk.current = Some(n)
        }
    }
    fn transport(&mut self) {
        let playing = self
            .bus
            .as_ref()
            .is_some_and(|b| b.session.playing.load(Acquire));
        let monitor = self.bus.as_ref().is_some_and(|b| b.session.monitor_only);
        let len = self.desk.c.end;
        if len > 0 {
            if self.bus.is_some() && self.demo && !monitor {
                self.stop();
            }
            if !playing && (self.desk.pos >= self.desk.c.end || self.desk.pos < self.desk.c.start) {
                self.seek_track(self.desk.c.start)
            }
            self.new_monitor();
            if let Some(b) = &self.bus {
                b.session.playing.store(!playing, Release);
            }
        } else {
            self.desk.notice = "Open a WAV or use Last DI to start playback.".into();
        }
    }
    pub(super) fn draw_desk(&mut self, v: &Canvas) {
        let cyan = rgb(115, 207, 234);
        let playing = self
            .bus
            .as_ref()
            .is_some_and(|b| b.session.playing.load(Acquire));
        let track = self.desk.c.track.clone();
        let len = track.as_ref().map_or(0, |t| t.samples.len());
        v.boxx(0., 62., 946., 413., 0, INK);
        v.panel(13., 74., 920., 200.);
        v.bold(85., 98., "01   /   TRACK", 14., cyan);
        v.text(
            320.,
            98.,
            &track
                .as_ref()
                .map_or("Drop a WAV here".into(), |t| short(&t.name, 32)),
            15.,
            FG,
        );
        v.text(
            638.,
            98.,
            &format!("{}  /  {}", clock(self.desk.pos), clock(len)),
            14.,
            DIM,
        );
        if len > 0 && v.btn(502., 83., 32., 30., "X", BG) {
            if self.desk.recording {
                self.desk.notice = "Finish recording before unloading.".into();
            } else {
                if let Some(b) = &self.bus {
                    b.session.playing.store(false, Release);
                }
                self.desk.c.track = None;
                self.desk.c.start = 0;
                self.desk.c.end = 0;
                self.desk.c.reamp = false;
                self.seek_track(0);
                self.desk.notice = "Track unloaded".into();
                return;
            }
        }
        if v.btn(744., 83., 85., 30., "Open WAV", BG) {
            if let Some(p) = rfd::FileDialog::new()
                .add_filter("Audio", &["wav"])
                .pick_file()
            {
                self.open_track(p)
            }
        }
        if v.btn(836., 83., 83., 30., "Last DI", BG) {
            if let Some(p) = self.desk.last.clone() {
                self.open_track(p)
            } else {
                self.desk.notice = "Record a take first or open a saved DI WAV.".into();
            }
        }
        v.boxx(28., 121., 890., 82., 5, BG);
        if let Some(t) = &track {
            let at = |n: usize| 28. + 890. * n as f32 / len as f32;
            v.boxx(
                at(self.desk.c.start),
                121.,
                at(self.desk.c.end) - at(self.desk.c.start),
                82.,
                0,
                rgb(27, 48, 57),
            );
            for j in 1..16 {
                let x = 28. + 890. * j as f32 / 16.;
                v.line(x, 121., x, 203., 1., rgb(43, 67, 76));
            }
            v.line(28., 162., 918., 162., 1., rgb(58, 92, 98));
            let peak = t.peaks.iter().copied().fold(0.001f32, f32::max);
            for (i, p) in t.peaks.iter().enumerate() {
                let x = 28. + (i as f32 + 0.5) * 890. / 400.;
                let h = (*p / peak * 36.).max(0.6);
                v.line(
                    x,
                    162. - h,
                    x,
                    162. + h,
                    1.4,
                    if x < at(self.desk.pos) { GREEN } else { cyan },
                )
            }
            for n in [self.desk.c.start, self.desk.c.end] {
                v.line(at(n), 121., at(n), 203., 2., AMBER);
            }
            v.line(at(self.desk.pos), 120., at(self.desk.pos), 204., 2., FG);
            let res = v.ui.interact(
                v.rect(28., 121., 890., 82.),
                Id::unique("seek"),
                Sense::click_and_drag(),
            );
            if res.clicked() || res.dragged() {
                if let Some(p) = res.interact_pointer_pos() {
                    self.seek_track(
                        (((p.x - res.rect.left()) / res.rect.width()).clamp(0., 1.) * len as f32)
                            as usize,
                    );
                }
            }
        } else {
            v.line(42., 162., 904., 162., 1., LINE);
            v.boxx(270., 140., 406., 45., 6, BG);
            v.text(
                473.,
                162.,
                "Open a backing track or record your first take",
                16.,
                DIM,
            );
        }
        if v.btn(
            28.,
            219.,
            78.,
            36.,
            if playing { "Pause" } else { "Play" },
            if playing || len > 0 { GREEN } else { BG },
        ) {
            self.transport();
        }
        if v.btn(112., 219., 73., 36., "Reset", BG) {
            self.seek_track(self.desk.c.start);
        }
        if v.btn(
            192.,
            219.,
            67.,
            36.,
            "Loop",
            if self.desk.c.repeat { GREEN } else { BG },
        ) {
            self.desk.c.repeat = !self.desk.c.repeat;
        }
        if v.btn(266., 219., 59., 36., "In", BG) && self.desk.pos + 480 <= self.desk.c.end {
            self.desk.c.start = self.desk.pos;
        }
        if v.btn(331., 219., 59., 36., "Out", BG)
            && self.desk.pos >= self.desk.c.start + 480
            && self.desk.pos <= len
        {
            self.desk.c.end = self.desk.pos;
        }
        if v.btn(396., 219., 62., 36., "Full", BG) {
            self.desk.c.start = 0;
            self.desk.c.end = len;
        }
        for (i, name) in ["Backing", "Reamp"].iter().enumerate() {
            if v.btn(
                473. + i as f32 * 87.,
                219.,
                82.,
                36.,
                name,
                if self.desk.c.reamp == (i == 1) {
                    AMBER
                } else {
                    BG
                },
            ) && len > 0
            {
                if self.desk.recording {
                    self.desk.notice = "Finish the take before changing source.".into();
                } else {
                    if i == 1 && self.bus.is_some() && !self.demo {
                        self.stop();
                        self.desk.notice =
                            "Live input stopped. Play the track through the selected rig.".into();
                    }
                    self.desk.c.reamp = i == 1;
                }
            }
        }
        if v.btn(
            658.,
            219.,
            128.,
            36.,
            if self.desk.job.is_some() {
                "Rendering..."
            } else {
                "Export WAV"
            },
            BG,
        ) && self.desk.job.is_none()
        {
            if len > 0 && self.desk.c.reamp {
                let (c, r, ir) = (self.desk.c.clone(), self.rack, self.ir.clone());
                self.desk.job = Some(thread::spawn(move || {
                    session::bounce(c, r, ir, &session::folder()).map_err(|e| e.to_string())
                }));
                self.desk.notice = "Reamping selection with the current rig...".into();
            } else {
                self.desk.notice =
                    "Load a dry WAV and choose Reamp to export the selection.".into();
            }
        }
        if self.desk.c.reamp {
            v.text(853., 237., "DI  >  RIG", 14., AMBER);
        } else {
            v.knob(
                850.,
                230.,
                14.,
                900,
                &mut self.desk.c.volume,
                "Backing",
                cyan,
            );
        }
        v.panel(13., 284., 321., 151.);
        v.bold(92., 305., "02   /   CAPTURE", 14., HOT);
        if v.btn(
            158.,
            292.,
            66.,
            26.,
            "1 bar",
            if self.desk.count_in { AMBER } else { INK },
        ) && !self.desk.recording
        {
            self.desk.count_in = !self.desk.count_in;
            self.desk.notice = if self.desk.count_in {
                "One-bar count-in enabled. A playing track waits for the downbeat."
            } else {
                "Recording starts immediately."
            }
            .into();
        }
        v.text(
            277.,
            305.,
            &if self.desk.lead > 0 {
                format!("-{}", clock(self.desk.lead))
            } else {
                clock(self.desk.frames)
            },
            14.,
            FG,
        );
        if v.btn(
            26.,
            325.,
            141.,
            34.,
            if self.desk.recording {
                "Finish take"
            } else {
                "Record take"
            },
            if self.desk.recording {
                HOT
            } else {
                rgb(114, 46, 48)
            },
        ) {
            if self.desk.recording {
                self.finish_take();
            } else if self
                .bus
                .as_ref()
                .is_some_and(|b| b.loop_mode.load(Relaxed) != 0)
            {
                self.desk.notice = "Clear the 8-second dry loop before recording.".into();
            } else if self.bus.is_none()
                || self.demo
                || self.desk.c.reamp
                || self.desk.loading.is_some()
            {
                self.desk.notice = "Choose Live with Backing selected, then Record take.".into();
            } else if let Some(bus) = &self.bus {
                match Recorder::start(&session::folder()) {
                    Ok(mut rec) => {
                        if self.desk.count_in {
                            rec.arm(self.desk.c.bpm, self.desk.c.beats);
                        }
                        *bus.session.record.lock().unwrap() = Some(rec);
                        self.desk.recording = true;
                        self.desk.frames = 0;
                        self.desk.notice =
                            "Recording guitar only   /   DI + stereo rig   /   10 min max".into();
                    }
                    Err(e) => self.desk.notice = e.to_string(),
                }
            }
        }
        if v.btn(177., 325., 143., 34., "Open takes", BG) {
            if fs::create_dir_all(session::folder())
                .and_then(|_| {
                    std::process::Command::new("explorer.exe")
                        .arg(session::folder())
                        .spawn()
                })
                .is_err()
            {
                self.desk.notice = "Could not open takes folder".into();
            }
        }
        let peak = self
            .bus
            .as_ref()
            .map_or(0., |b| f32::from_bits(b.session.peak.load(Relaxed)));
        v.text(
            102.,
            380.,
            &format!("Peak  {}", db(peak)),
            14.,
            if peak >= 0.99 { HOT } else { FG },
        );
        if v.btn(26., 396., 134., 27., "Reset peak", BG) {
            if let Some(b) = &self.bus {
                b.session.peak.store(0, Relaxed);
            }
        }
        if v.btn(177., 375., 143., 48., "Set trim", BG) {
            if peak >= 0.99 {
                self.desk.notice = "Input is clipping. Lower interface gain and reset peak.".into();
            } else if peak < 0.005 || self.demo || self.desk.c.reamp {
                self.desk.notice = "Play a strong chord in Live mode, then set trim.".into();
            } else {
                let trim = ((0.25 / peak - 0.25) / 3.).clamp(0., 1.).sqrt() * 100.;
                self.rack.lanes[0].k[10] = trim;
                self.desk.notice =
                    format!("Trim set to {trim:.0}% from the held peak. Target is -12 dBFS.");
            }
        }
        self.click_panel(v);
        v.panel(661., 284., 272., 151.);
        v.bold(739., 305., "04   /   COMPARE", 14., cyan);
        for i in 0..2 {
            let y = 324. + i as f32 * 52.;
            if v.btn(674., y, 83., 40., ["Store A", "Store B"][i], BG) {
                self.desk.snaps[i] = Some((self.rack, self.ir.clone(), self.label.clone()));
                self.desk.current = Some(i);
            }
            let name = self.desk.snaps[i]
                .as_ref()
                .map_or("Empty".into(), |s| short(&s.2, 17));
            if v.btn(
                765.,
                y,
                155.,
                40.,
                &name,
                if self.desk.current == Some(i) {
                    AMBER
                } else {
                    INK
                },
            ) {
                self.recall(i);
            }
        }
        let note = if self.desk.notice.is_empty() {
            "Space   Play / pause       F2   Studio       F3 / F4   Compare A / B       Esc   Stop all audio"
        } else {
            &self.desk.notice
        };
        v.text(473., 455., &short(note, 102), 14., FG);
    }
}
impl Volt {
    fn click_panel(&mut self, v: &Canvas) {
        v.panel(344., 284., 307., 151.);
        v.bold(417., 305., "03   /   TEMPO", 14., GREEN);
        let beat = self
            .bus
            .as_ref()
            .map_or(0, |b| b.session.beat.load(Relaxed));
        for n in 1..=self.desk.c.beats {
            v.dot(
                490. + n as f32 * 17.,
                305.,
                4.,
                if beat == n { GREEN } else { LINE },
            );
        }
        let active = self.desk.c.click > 0.;
        if v.btn(
            356.,
            324.,
            83.,
            32.,
            if active { "Click on" } else { "Click off" },
            if active { GREEN } else { BG },
        ) {
            self.desk.c.click = if active { 0. } else { 35. };
            if !active {
                self.new_monitor();
            }
        }
        let d = &mut self.desk;
        if v.btn(446., 324., 32., 32., "-", BG) {
            d.c.bpm = d.c.bpm.saturating_sub(1).max(30);
        }
        let speed =
            v.ui.interact(
                v.rect(481., 323., 76., 34.),
                Id::unique("tempo"),
                Sense::drag(),
            )
            .on_hover_cursor(CursorIcon::ResizeVertical);
        if speed.dragged() {
            d.c.bpm = (d.c.bpm as f32 - speed.drag_delta().y)
                .round()
                .clamp(30., 280.) as u32;
        }
        v.text(519., 340., &format!("{} bpm", d.c.bpm), 15., FG);
        if v.btn(559., 324., 32., 32., "+", BG) {
            d.c.bpm = (d.c.bpm + 1).min(280);
        }
        if v.btn(597., 324., 44., 32., "Tap", BG) {
            let now = Instant::now();
            if let Some(t) = d.tap {
                let dt = now.duration_since(t).as_secs_f32();
                if (0.214..=2.).contains(&dt) {
                    d.taps.push(dt);
                    if d.taps.len() > 4 {
                        d.taps.remove(0);
                    }
                    d.c.bpm = (60. * d.taps.len() as f32 / d.taps.iter().sum::<f32>())
                        .round()
                        .clamp(30., 280.) as u32;
                } else {
                    d.taps.clear();
                }
            }
            d.tap = Some(now)
        }
        if v.btn(356., 372., 81., 40., &format!("{} / 4", d.c.beats), BG) {
            d.c.beats = d.c.beats % 8 + 1;
        }
        if v.btn(445., 372., 108., 40., "Sync delay", BG) {
            let r = &mut self.rack.lanes[self.selected];
            let mut ms = 60000. / d.c.bpm as f32;
            while ms > 725. {
                ms *= 0.5;
            }
            if r.order.contains(&5) {
                r.k[21] = (ms - 100.) / 6.25;
                d.notice = format!("Delay set to {ms:.0} ms. Enable the Delay pedal to hear it.");
            } else {
                d.notice = "Add the standard Delay pedal to this path first.".into();
            }
        }
        v.knob(598., 385., 16., 901, &mut d.c.click, "Click", GREEN);
        if d.c.click > 0. && !active && self.bus.is_none() {
            self.new_monitor();
        }
    }
}
