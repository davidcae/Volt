use crate::dsp::{Impulses, Mixer, Rack};
use std::{
    fs::{self, File},
    io::{self, BufWriter, Read, Seek, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::*},
        mpsc::{sync_channel, SyncSender},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
};
pub const RATE: usize = 48000;
pub fn folder() -> PathBuf {
    super::path(0).with_file_name("Takes")
}
fn output(dir: &Path, suffix: &str, ch: u16) -> io::Result<(PathBuf, Wav)> {
    fs::create_dir_all(dir)?;
    let p = dir.join(format!("{suffix}.wav"));
    let mut f = BufWriter::with_capacity(65536, File::create_new(&p)?);
    f.write_all(&[0; 44])?;
    Ok((p, Wav { f, ch, frames: 0 }))
}
fn stamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}
struct Wav {
    f: BufWriter<File>,
    ch: u16,
    frames: u32,
}
impl Wav {
    fn push(&mut self, s: &[f32]) -> io::Result<()> {
        debug_assert_eq!(s.len(), self.ch as usize);
        for x in s {
            self.f.write_all(&x.to_le_bytes())?;
        }
        self.frames += 1;
        Ok(())
    }
    fn finish(mut self) -> io::Result<()> {
        let bytes = self.frames * self.ch as u32 * 4;
        let f = &mut self.f;
        f.rewind()?;
        f.write_all(b"RIFF")?;
        f.write_all(&(36 + bytes).to_le_bytes())?;
        f.write_all(b"WAVEfmt \x10\0\0\0\x03\0")?;
        f.write_all(&self.ch.to_le_bytes())?;
        f.write_all(&48000u32.to_le_bytes())?;
        f.write_all(&(192000 * self.ch as u32).to_le_bytes())?;
        f.write_all(&(self.ch * 4).to_le_bytes())?;
        f.write_all(b"\x20\0data")?;
        f.write_all(&bytes.to_le_bytes())?;
        f.flush()
    }
}
const BLOCK: usize = 256;
type Block = ([[f32; 3]; BLOCK], usize);
pub struct Recorder {
    tx: Option<SyncSender<Block>>,
    pending: Block,
    worker: Option<JoinHandle<io::Result<()>>>,
    pub frames: usize,
    pub lead: usize,
    pub lead_bpm: u32,
    pub lead_beats: u32,
    pub lead_clock: Player,
    pub failed: bool,
    pub path: PathBuf,
}
impl Recorder {
    pub fn start(dir: &Path) -> io::Result<Self> {
        let id = stamp();
        let (path, mut dry) = output(dir, &format!("Take-{id}-DI"), 1)?;
        let (_, mut wet) = output(dir, &format!("Take-{id}-Rig"), 2)?;
        let (tx, rx) = sync_channel::<Block>(256);
        let worker = thread::spawn(move || {
            while let Ok((buf, n)) = rx.recv() {
                for row in &buf[..n] {
                    dry.push(&row[..1])?;
                    wet.push(&row[1..])?;
                }
            }
            let a = dry.finish();
            let b = wet.finish();
            a.and(b)
        });
        Ok(Self {
            tx: Some(tx),
            worker: Some(worker),
            pending: ([[0.; 3]; BLOCK], 0),
            frames: 0,
            lead: 0,
            lead_bpm: 120,
            lead_beats: 4,
            lead_clock: Player::default(),
            failed: false,
            path,
        })
    }
    pub fn arm(&mut self, bpm: u32, beats: u32) {
        self.lead_bpm = bpm;
        self.lead_beats = beats;
        self.lead = (beats as usize * 2880000).div_ceil(bpm as usize);
    }
    pub fn cue(&mut self, level: f32) -> Option<f32> {
        if self.lead == 0 {
            return None;
        }
        self.lead -= 1;
        Some(self.lead_clock.pulse(
            self.lead_bpm,
            self.lead_beats,
            if level > 0. { level } else { 35. },
        ))
    }
    pub fn push(&mut self, x: f32, y: [f32; 2]) {
        if self.failed || self.frames >= RATE * 600 {
            return;
        }
        self.pending.0[self.pending.1] = [x, y[0], y[1]];
        self.pending.1 += 1;
        self.frames += 1;
        if self.pending.1 == BLOCK {
            self.failed = self.tx.as_ref().unwrap().try_send(self.pending).is_err();
            self.pending.1 = 0;
        }
    }
    pub fn finish(mut self) -> io::Result<PathBuf> {
        let tx = self.tx.take().unwrap();
        if self.pending.1 > 0 {
            let _ = tx.send(self.pending);
        }
        drop(tx);
        self.worker
            .take()
            .unwrap()
            .join()
            .map_err(|_| io::Error::other("Writer stopped"))??;
        if self.failed {
            return Err(io::Error::other("Disk too slow, saved partial take"));
        }
        if self.frames == 0 {
            return Err(io::Error::other("No audio received"));
        }
        Ok(self.path)
    }
}
pub struct Track {
    pub name: String,
    pub samples: Vec<[f32; 2]>,
    pub peaks: Vec<f32>,
}
impl Track {
    pub fn load(p: &Path) -> Result<Arc<Self>, String> {
        let f = File::open(p).map_err(|e| e.to_string())?;
        let mut b = Vec::new();
        f.take(256 * 1024 * 1024 + 1)
            .read_to_end(&mut b)
            .map_err(|e| e.to_string())?;
        if b.len() > 256 * 1024 * 1024 {
            return Err("WAV exceeds 256 MiB".into());
        }
        let w = crate::ir::wav(&b).ok_or("Use a mono or stereo WAV at 44.1, 48 or 96 kHz")?;
        let len = w.len() * RATE / w.rate as usize;
        if !(480..=RATE * 600).contains(&len) {
            return Err("Use a WAV between 10 ms and 10 minutes".into());
        }
        let mut samples = Vec::with_capacity(len);
        for n in 0..len {
            let pos = n * w.rate as usize;
            let i = pos / RATE;
            let t = (pos % RATE) as f32 / RATE as f32;
            let read = |c| {
                let x = w.sample(i, c);
                if w.rate == 96000 {
                    0.25 * w.sample(i.saturating_sub(1), c)
                        + 0.5 * x
                        + 0.25 * w.sample((i + 1).min(w.len() - 1), c)
                } else {
                    x + t * (w.sample((i + 1).min(w.len() - 1), c) - x)
                }
            };
            let pair = [read(0), read(w.ch - 1)];
            if pair.iter().any(|v| !v.is_finite() || v.abs() > 8.) {
                return Err("Invalid audio samples".into());
            }
            samples.push(pair);
        }
        let peaks = (0..400)
            .map(|i| {
                samples[i * len / 400..(i + 1) * len / 400]
                    .iter()
                    .flatten()
                    .fold(0f32, |a, x| a.max(x.abs()))
            })
            .collect();
        Ok(Arc::new(Self {
            name: p.file_name().unwrap_or_default().to_string_lossy().into(),
            samples,
            peaks,
        }))
    }
}
#[derive(Clone)]
pub struct Controls {
    pub track: Option<Arc<Track>>,
    pub reamp: bool,
    pub volume: f32,
    pub repeat: bool,
    pub start: usize,
    pub end: usize,
    pub bpm: u32,
    pub beats: u32,
    pub click: f32,
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            track: None,
            reamp: false,
            volume: 35.,
            repeat: false,
            start: 0,
            end: 0,
            bpm: 110,
            beats: 4,
            click: 0.,
        }
    }
}
pub struct Session {
    pub config: Mutex<Controls>,
    pub record: Mutex<Option<Recorder>>,
    pub position: AtomicU32,
    pub seek: AtomicU32,
    pub playing: AtomicBool,
    pub beat: AtomicU32,
    pub peak: AtomicU32,
    pub monitor_only: bool,
    pub speaker_check: bool,
}
impl Session {
    pub fn new(c: Controls, pos: usize, play: bool, monitor_only: bool) -> Self {
        Self {
            config: Mutex::new(c),
            record: Mutex::new(None),
            position: AtomicU32::new(pos as u32),
            seek: AtomicU32::new(pos as u32),
            playing: AtomicBool::new(play),
            beat: AtomicU32::new(0),
            peak: AtomicU32::new(0),
            monitor_only,
            speaker_check: false,
        }
    }
}
#[derive(Default)]
pub struct Player {
    pos: usize,
    phase: u32,
    index: u32,
    age: u32,
    clicking: bool,
    accent: bool,
    playing: bool,
}
impl Player {
    pub fn begin(&mut self, s: &Session) {
        let seek = s.seek.swap(u32::MAX, AcqRel);
        if seek != u32::MAX {
            self.pos = seek as usize;
        }
        self.playing = s.playing.load(Acquire);
    }
    pub fn end(&self, s: &Session) {
        s.position.store(self.pos as u32, Relaxed);
        s.beat.store(
            if self.clicking && self.age < 4800 {
                self.index + 1
            } else {
                0
            },
            Relaxed,
        );
    }
    pub fn track(&mut self, c: &Controls, s: &Session) -> [f32; 2] {
        let Some(t) = &c.track else { return [0.; 2] };
        if !self.playing {
            return [0.; 2];
        }
        if self.pos >= c.end || self.pos < c.start {
            if self.pos >= c.end && !c.repeat {
                self.playing = false;
                s.playing.store(false, Release);
                return [0.; 2];
            }
            self.pos = c.start;
        }
        let sample = t.samples[self.pos];
        let fade = ((self.pos - c.start).min(c.end - 1 - self.pos) as f32 / 96.).min(1.);
        self.pos += 1;
        sample.map(|x| x * fade)
    }
    pub fn click(&mut self, c: &Controls) -> f32 {
        self.pulse(c.bpm, c.beats, c.click)
    }
    pub fn restart_beat(&mut self) {
        self.clicking = false;
    }
    fn pulse(&mut self, bpm: u32, beats: u32, level: f32) -> f32 {
        if level <= 0. {
            self.clicking = false;
            return 0.;
        }
        if !self.clicking || self.phase >= 2880000 {
            if self.clicking {
                self.phase -= 2880000;
                self.index = (self.index + 1) % beats;
            } else {
                self.phase = 0;
                self.index = 0;
            }
            self.accent = self.index == 0;
            self.clicking = true;
            self.age = 0;
        }
        self.phase += bpm;
        self.age += 1;
        if self.age > 1920 {
            return 0.;
        }
        let t = self.age as f32;
        let hz = if self.accent { 1660. } else { 1040. };
        (std::f32::consts::TAU * hz * t / 48000.).sin() * (-t / 290.).exp() * level * 0.0025
    }
}
pub fn bounce(c: Controls, r: Rack, irs: Impulses, dir: &Path) -> io::Result<PathBuf> {
    let t = c.track.ok_or(io::Error::other("Load a DI first"))?;
    let (path, mut f) = output(dir, &format!("Reamp-{}", stamp()), 2)?;
    let mut engine = Mixer::new(r, irs);
    for _ in 0..1024 {
        engine.tick(0., &r);
    }
    for pair in &t.samples[c.start..c.end] {
        f.push(&engine.tick((pair[0] + pair[1]) * 0.5, &r))?;
    }
    for i in 0..RATE * 2 {
        let fade = ((RATE * 2 - i) as f32 / 2400.).min(1.);
        f.push(&engine.tick(0., &r).map(|v| v * fade))?;
    }
    f.finish()?;
    Ok(path)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::preset;
    #[test]
    fn record_import_reamp() {
        let dir =
            std::env::temp_dir().join(format!("volt-check-{}-{}", std::process::id(), stamp()));
        let mut rec = Recorder::start(&dir).unwrap();
        rec.arm(137, 3);
        let mut count = 0;
        while rec.cue(0.).is_some() {
            count += 1;
        }
        assert_eq!(count, (3 * 2880000usize).div_ceil(137));
        assert_eq!(rec.frames, 0);
        let r = Rack::new(preset(1));
        let mut m = Mixer::new(r, Default::default());
        let mut data = Vec::new();
        for _ in 0..48121 {
            let x = m.test_signal();
            let y = m.tick(x, &r);
            data.push((x, y));
            rec.push(x, y);
        }
        let di = rec.finish().unwrap();
        let rig = di.with_file_name(
            di.file_name()
                .unwrap()
                .to_string_lossy()
                .replace("-DI", "-Rig"),
        );
        let dry = Track::load(&di).unwrap();
        let wet = Track::load(&rig).unwrap();
        assert_eq!(dry.samples.len(), data.len());
        assert_eq!(wet.samples.len(), data.len());
        for (i, (x, y)) in data.into_iter().enumerate() {
            assert_eq!(dry.samples[i], [x, x]);
            assert_eq!(wet.samples[i], y);
        }
        let c = Controls {
            track: Some(dry),
            start: 123,
            end: 24123,
            ..Default::default()
        };
        let out = bounce(c, Rack::new(preset(19)), Default::default(), &dir).unwrap();
        let new = Track::load(&out).unwrap();
        assert_eq!(new.samples.len(), 120000);
        assert!(new.peaks.iter().any(|&v| v > 0.01));
        assert_ne!(new.samples[4000], wet.samples[4123]);
        for p in [di, rig, out] {
            fs::remove_file(p).unwrap();
        }
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn metronome_clock() {
        for bpm in [30, 110, 137, 280] {
            let c = Controls {
                click: 40.,
                bpm,
                ..Default::default()
            };
            let mut player = Player::default();
            let mut k = 0;
            for n in 0..480000 {
                let v = player.click(&c);
                assert!(v.is_finite() && v.abs() <= 0.101);
                if player.age == 1 {
                    assert_eq!(n, (k * 2880000u32).div_ceil(bpm));
                    assert_eq!(player.accent, k % 4 == 0);
                    k += 1;
                }
            }
            assert!(k >= 5);
            assert_eq!(player.click(&Controls::default()), 0.);
        }
    }
    #[test]
    fn seek_loop_pause() {
        let mut c = Controls {
            track: Some(Arc::new(Track {
                name: "pulse".into(),
                samples: vec![[0.25, -0.5]; 5000],
                peaks: vec![],
            })),
            repeat: true,
            start: 300,
            end: 1600,
            ..Default::default()
        };
        let session = Session::new(c.clone(), 300, true, true);
        let mut p = Player::default();
        p.begin(&session);
        for _ in 0..1300 {
            p.track(&c, &session);
        }
        assert_eq!(p.track(&c, &session), [0.; 2]);
        assert_eq!(p.pos, 301);
        session.seek.store(900, Release);
        p.begin(&session);
        assert_eq!(p.track(&c, &session), [0.25, -0.5]);
        session.playing.store(false, Release);
        p.begin(&session);
        assert_eq!(p.track(&c, &session), [0.; 2]);
        assert_eq!(p.pos, 901);
        c.repeat = false;
        session.playing.store(true, Release);
        p.begin(&session);
        for _ in 0..800 {
            p.track(&c, &session);
        }
        assert!(!session.playing.load(Acquire));
    }
}
