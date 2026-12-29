use super::*;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::time::Instant;
use windows::{
    core::{Error, Result as WinResult, HRESULT},
    Graphics::Imaging::*,
    Media::{
        Capture::{Frames::*, *},
        FaceAnalysis::FaceDetector,
        MediaProperties::MediaEncodingSubtypes,
    },
    Storage::Streams::{Buffer, DataReader},
    Win32::System::WinRT::*,
};

struct Frame {
    pixels: Vec<u8>,
    w: usize,
    h: usize,
    face: Option<BitmapBounds>,
}
type Message = Result<Frame, String>;
fn fail() -> Error {
    Error::new(HRESULT(0x80004005u32 as i32), "Camera unavailable")
}
fn capture(tx: &SyncSender<Message>, stop: &std::sync::atomic::AtomicBool) -> WinResult<()> {
    let settings = MediaCaptureInitializationSettings::new()?;
    settings.SetStreamingCaptureMode(StreamingCaptureMode::Video)?;
    settings.SetMemoryPreference(MediaCaptureMemoryPreference::Cpu)?;
    settings.SetSharingMode(MediaCaptureSharingMode::SharedReadOnly)?;
    let cam = MediaCapture::new()?;
    cam.InitializeWithSettingsAsync(&settings)?.join()?;
    let sources = cam.FrameSources()?;
    let mut color = None;
    for item in &sources {
        let s = item.Value()?;
        if s.Info()?.SourceKind()? == MediaFrameSourceKind::Color {
            let preview = s.Info()?.MediaStreamType()? == MediaStreamType::VideoPreview;
            color = Some(s);
            if preview {
                break;
            }
        }
    }
    let source = color.ok_or_else(fail)?;
    let vf = source.CurrentFormat()?.VideoFormat()?;
    let size = BitmapSize {
        Width: 320,
        Height: ((320 * vf.Height()? / vf.Width()?.max(1)).clamp(120, 480)) & !1,
    };
    let reader = cam
        .CreateFrameReaderWithSubtypeAndSizeAsync(&source, &MediaEncodingSubtypes::Bgra8()?, size)
        .and_then(|op| op.join())
        .or_else(|_| cam.CreateFrameReaderAsync(&source)?.join())?;
    if reader.StartAsync()?.join()? != MediaFrameReaderStartStatus::Success {
        return Err(fail());
    }
    let detector = FaceDetector::CreateAsync().and_then(|op| op.join()).ok();
    let mut last = Instant::now();
    while !stop.load(Acquire) {
        std::thread::sleep(Duration::from_millis(28));
        let Ok(frame) = reader.TryAcquireLatestFrame() else {
            if last.elapsed() > Duration::from_secs(4) {
                return Err(fail());
            }
            continue;
        };
        let raw = frame.VideoMediaFrame()?.SoftwareBitmap()?;
        let gray = SoftwareBitmap::Convert(&raw, BitmapPixelFormat::Gray8)?;
        let w = gray.PixelWidth()? as usize;
        let h = gray.PixelHeight()? as usize;
        if w < 40 || h < 40 || w > 8192 || h > 8192 {
            return Err(fail());
        }
        let buf = Buffer::Create((w * h) as u32)?;
        gray.CopyToBuffer(&buf)?;
        let mut pixels = vec![0; w * h];
        DataReader::FromBuffer(&buf)?.ReadBytes(&mut pixels)?;
        let face = detector.as_ref().and_then(|d| {
            let faces = d.DetectFacesAsync(&gray).ok()?.join().ok()?;
            if faces.Size().ok()? != 1 {
                return None;
            }
            faces.GetAt(0).ok()?.FaceBox().ok()
        });
        frame.Close()?;
        last = Instant::now();
        if let Err(std::sync::mpsc::TrySendError::Disconnected(_)) =
            tx.try_send(Ok(Frame { pixels, w, h, face }))
        {
            break;
        }
    }
    reader.StopAsync()?.join()?;
    reader.Close()?;
    cam.Close()
}
#[derive(Default)]
pub struct Mouth {
    pub open: bool,
    rx: Option<Receiver<Message>>,
    stop: Arc<std::sync::atomic::AtomicBool>,
    texture: Option<TextureHandle>,
    anchor: Option<Pos2>,
    width: f32,
    region: Option<Rect>,
    sample: Option<f32>,
    closed: Option<f32>,
    wide: Option<f32>,
    value: f32,
    last: Option<Instant>,
    status: String,
    row: usize,
    wah: bool,
    pitch: bool,
    down: bool,
}
impl Drop for Mouth {
    fn drop(&mut self) {
        self.stop.store(true, Release);
    }
}
impl Mouth {
    pub fn select(&mut self, row: usize, id: usize) {
        self.row = row;
        self.pitch = id == 32;
        self.wah = !self.pitch;
    }
    pub fn running(&self) -> bool {
        self.rx.is_some()
    }
    fn start(&mut self) {
        let (tx, rx) = sync_channel(1);
        self.stop = Default::default();
        let stop = self.stop.clone();
        self.rx = Some(rx);
        self.status = "Opening Windows camera...".into();
        self.width = 0.16;
        std::thread::spawn(move || {
            let result = unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.and_then(|_| {
                let r = capture(&tx, &stop);
                unsafe {
                    RoUninitialize();
                }
                r
            });
            if let Err(e) = result {
                let _ = tx.send(Err(format!(
                    "Camera unavailable ({:?}). Check permissions and other apps.",
                    e.code()
                )));
            }
        });
    }
    pub fn end(&mut self) {
        self.stop.store(true, Release);
        self.rx = None;
        self.last = None;
        self.texture = None;
        self.anchor = None;
        self.region = None;
        self.reset();
        self.status.clear();
    }
    fn reset(&mut self) {
        self.closed = None;
        self.wide = None;
        self.value = 0.;
        self.sample = None;
    }
    fn poll(&mut self, ctx: &Context) {
        let Some(rx) = &self.rx else {
            return;
        };
        ctx.request_repaint_after(Duration::from_millis(24));
        let frame = match rx.try_recv() {
            Ok(Ok(f)) => f,
            Ok(Err(e)) => {
                self.end();
                self.status = e;
                return;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.end();
                self.status = "Camera disconnected".into();
                return;
            }
            _ => {
                if self
                    .last
                    .is_some_and(|s| s.elapsed() > Duration::from_millis(350))
                {
                    self.sample = None;
                    self.value = 0.;
                }
                return;
            }
        };
        self.last = Some(Instant::now());
        let w = frame.w as f32;
        let h = frame.h as f32;
        if self.open {
            let image = ColorImage::from_gray([frame.w, frame.h], &frame.pixels);
            if let Some(t) = &mut self.texture {
                t.set(image, TextureOptions::LINEAR);
            } else {
                self.texture =
                    Some(ctx.load_texture("local camera", image, TextureOptions::LINEAR));
            }
        }
        let roi = self.anchor.map(|p| (p, self.width)).or_else(|| {
            frame.face.map(|f| {
                (
                    pos2(
                        (f.X as f32 + 0.5 * f.Width as f32) / w,
                        (f.Y as f32 + 0.76 * f.Height as f32) / h,
                    ),
                    0.50 * f.Width as f32 / w,
                )
            })
        });
        self.region =
            roi.map(|(p, width)| Rect::from_center_size(p, vec2(width, width * 0.68 * w / h)));
        self.sample = self.region.and_then(|r| measure(&frame, r));
        self.status = if self.sample.is_none() {
            "Face lost or too dark. Click the lips to set a fixed box."
        } else if self.anchor.is_some() {
            "Fixed mouth box"
        } else {
            "Following one face"
        }
        .into();
        let target = self.mapped().unwrap_or(0.);
        self.value += 0.44 * (target - self.value);
    }
    fn mapped(&self) -> Option<f32> {
        let span = self.wide? - self.closed?;
        if span < 0.018 {
            return None;
        }
        Some(((self.sample? - self.closed?) / span).clamp(0., 1.))
    }
    pub fn drive(&self, rack: &mut Rack) {
        if !self.running() || self.mapped().is_none() {
            return;
        }
        let r = &mut rack.lanes[self.row];
        if self.wah && r.order.contains(&17) && r.active(17) {
            r.controls[8][0] = self.value * 100.;
        }
        if self.pitch && r.order.contains(&32) && r.active(32) {
            r.controls[23][0] = 50. + self.value * if self.down { -50. } else { 50. };
        }
    }
}
// Fraction of dark oral cavity relative to the brightness of nearby skin.
// Restrict to central columns, ignoring the outer lip corners.
fn measure(f: &Frame, r: Rect) -> Option<f32> {
    if r.min.x < 0. || r.min.y < 0. || r.max.x > 1. || r.max.y > 1. {
        return None;
    }
    let x = (r.min.x * f.w as f32) as usize;
    let y = (r.min.y * f.h as f32) as usize;
    let w = (r.width() * f.w as f32) as usize;
    let h = (r.height() * f.h as f32) as usize;
    if w < 8 || h < 6 || x + w > f.w || y + h > f.h {
        return None;
    }
    let mut hist = [0usize; 256];
    for j in y..y + h {
        for &v in &f.pixels[j * f.w + x..j * f.w + x + w] {
            hist[v as usize] += 1;
        }
    }
    let mut total = 0;
    let skin = hist.iter().position(|v| {
        total += v;
        total * 5 >= 4 * w * h
    })? as f32;
    if skin < 34. {
        return None;
    }
    let mut dark = 0.;
    for j in y..y + h {
        for &v in &f.pixels[j * f.w + x + w / 5..j * f.w + x + w - w / 5] {
            dark += ((0.66 - v as f32 / skin) * 4.).clamp(0., 1.);
        }
    }
    Some(dark / ((w - 2 * (w / 5)) * h) as f32)
}
impl Mouth {
    pub fn panel(&mut self, ctx: &Context, rack: &Rack) {
        self.poll(ctx);
        if !self.open {
            return;
        }
        let mut visible = true;
        Window::new("Mouth expression")
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .resizable(false)
            .collapsible(false)
            .open(&mut visible)
            .show(ctx, |ui| {
                ui.set_width(403.);
                ui.label("Default webcam · Local video only · No recording");
                ui.horizontal(|ui| {
                    ui.label("Path");
                    for j in 0..3 {
                        ui.selectable_value(&mut self.row, j, ["A", "B", "C"][j]);
                    }
                    ui.checkbox(&mut self.wah, "Wah");
                    ui.checkbox(&mut self.pitch, "Pitch Lift");
                    if self.pitch {
                        ui.checkbox(&mut self.down, "Down");
                    }
                });
                let r = &rack.lanes[self.row];
                if !self.wah && !self.pitch {
                    ui.label("Choose a pedal above.");
                }
                for (id, on) in [(17, self.wah), (32, self.pitch)] {
                    if on && (!r.order.contains(&id) || !r.active(id) || !r.enabled) {
                        ui.colored_label(
                            HOT,
                            format!(
                                "Enable path {} and add or engage {}.",
                                ["A", "B", "C"][self.row],
                                NAMES[id]
                            ),
                        );
                    }
                }
                ui.separator();
                if !self.running() {
                    if ui.button("Start camera").clicked() {
                        self.start();
                    }
                    ui.label(
                        "Face the camera. If tracking misses, click your mouth in the preview.",
                    );
                } else {
                    if let Some(t) = &self.texture {
                        let size = t.resolution_vec2();
                        let sz = size * (396. / size.x).min(225. / size.y);
                        let res = ui.add(Image::new((t.id(), sz)).sense(Sense::click()));
                        if let Some(r) = self.region {
                            let p = res.rect.min + r.min.to_vec2() * sz;
                            ui.painter().rect_stroke(
                                Rect::from_min_size(p, r.size() * sz),
                                2,
                                (1.5, GREEN),
                                StrokeKind::Inside,
                            );
                        }
                        if res.clicked() {
                            if let Some(p) = res.interact_pointer_pos() {
                                self.anchor = Some(((p - res.rect.min) / sz).to_pos2());
                                self.reset();
                            }
                        }
                    }
                    if self.anchor.is_some() {
                        ui.horizontal(|ui| {
                            if ui.button("Auto face").clicked() {
                                self.anchor = None;
                                self.reset();
                            }
                            if ui
                                .add(Slider::new(&mut self.width, 0.06..=0.45).text("Box"))
                                .changed()
                            {
                                self.reset();
                            }
                        });
                    }
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(self.sample.is_some(), Button::new("1   Lips closed"))
                            .clicked()
                        {
                            self.closed = self.sample;
                            self.wide = None;
                        }
                        if ui
                            .add_enabled(
                                self.sample.is_some() && self.closed.is_some(),
                                Button::new("2   Mouth open"),
                            )
                            .clicked()
                        {
                            self.wide = self.sample;
                        }
                        if ui.button("Reset").clicked() {
                            self.reset();
                        }
                    });
                    if self.wide.is_some() && self.sample.is_some() && self.mapped().is_none() {
                        ui.colored_label(
                            HOT,
                            "Too little movement. Recalibrate with a wider opening.",
                        );
                    }
                    ui.add(ProgressBar::new(self.value).show_percentage());
                    ui.horizontal(|ui| {
                        if ui.button("Stop camera").clicked() {
                            self.end();
                        }
                        if ui
                            .add_enabled(self.mapped().is_some(), Button::new("Hide and play"))
                            .clicked()
                        {
                            self.open = false;
                        }
                        ui.label("Esc stops camera and audio.");
                    });
                }
                ui.label(&self.status);
            });
        if !visible {
            self.open = false;
            self.end();
        }
    }
}
#[test]
fn expression() {
    let mut f = Frame {
        pixels: vec![154; 10000],
        w: 100,
        h: 100,
        face: None,
    };
    let area = Rect::from_min_max(pos2(0.25, 0.25), pos2(0.75, 0.75));
    let mut m = Mouth::default();
    m.closed = measure(&f, area);
    for j in 42..58 {
        f.pixels[j * 100 + 36..j * 100 + 64].fill(15);
    }
    m.wide = measure(&f, area);
    m.sample = m.wide;
    assert_eq!(m.mapped(), Some(1.));
    m.wah = true;
    m.pitch = true;
    m.rx = Some(sync_channel(1).1);
    m.value = 0.75;
    let mut r = Rack::new(preset(0));
    r.lanes[0].install(0, 17);
    r.lanes[0].install(1, 32);
    m.drive(&mut r);
    assert_eq!(r.lanes[0].controls[8][0], 75.);
    assert_eq!(r.lanes[0].controls[23][0], 87.5);
    m.down = true;
    m.drive(&mut r);
    assert_eq!(r.lanes[0].controls[23][0], 12.5);
    m.sample = None;
    let old = r;
    m.value = 0.;
    m.drive(&mut r);
    assert_eq!(old, r);
    f.pixels.fill(0);
    assert!(measure(&f, area).is_none());
}

#[test]
fn camera_pipeline_without_camera() {
    unsafe {
        RoInitialize(RO_INIT_MULTITHREADED).unwrap();
    }
    {
        let raw = SoftwareBitmap::Create(BitmapPixelFormat::Bgra8, 320, 180).unwrap();
        let gray = SoftwareBitmap::Convert(&raw, BitmapPixelFormat::Gray8).unwrap();
        let buf = Buffer::Create(320 * 180).unwrap();
        gray.CopyToBuffer(&buf).unwrap();
        let mut pixels = vec![0; 320 * 180];
        DataReader::FromBuffer(&buf)
            .unwrap()
            .ReadBytes(&mut pixels)
            .unwrap();
        if let Ok(d) = FaceDetector::CreateAsync().and_then(|op| op.join()) {
            let faces = d.DetectFacesAsync(&gray).unwrap().join().unwrap();
            assert_eq!(faces.Size().unwrap(), 0);
            println!("Windows face detector accepted Gray8");
        } else {
            println!("Only fixed-box mode available");
        }
    }
    unsafe {
        RoUninitialize();
    }
}
