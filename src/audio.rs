#[path = "asio.rs"]
pub mod asio;
use super::dsp::*;
use std::{
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::*},
        Arc, Mutex,
    },
    thread,
    time::Duration,
};
use windows::{
    core::*,
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Media::Audio::*,
        System::Com::{StructuredStorage::*, *},
    },
};
#[link(name = "winmm")]
extern "system" {
    fn timeBeginPeriod(ms: u32) -> u32;
    fn timeEndPeriod(ms: u32) -> u32;
}
struct Timer;
impl Drop for Timer {
    fn drop(&mut self) {
        unsafe {
            timeEndPeriod(1);
        }
    }
}
unsafe fn api() -> Result<IMMDeviceEnumerator> {
    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
}
unsafe fn string(v: PWSTR) -> String {
    let s = v.to_string().unwrap_or_default();
    CoTaskMemFree(Some(v.0.cast()));
    s
}
pub type Devices = Vec<(String, String)>;
pub fn list(input: bool) -> Devices {
    thread::spawn(move || unsafe {
        let mut v = vec![("System default".into(), String::new())];
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() {
            let _ = (|| -> Result<()> {
                let d = api()?.EnumAudioEndpoints(
                    if input { eCapture } else { eRender },
                    DEVICE_STATE_ACTIVE,
                )?;
                let default = api()?
                    .GetDefaultAudioEndpoint(if input { eCapture } else { eRender }, eConsole)
                    .and_then(|d| d.GetId())
                    .map(|id| string(id))
                    .unwrap_or_default();
                for i in 0..d.GetCount()? {
                    let dev = d.Item(i)?;
                    let mut desc = dev
                        .OpenPropertyStore(STGM_READ)?
                        .GetValue(&PKEY_Device_FriendlyName)?;
                    let name = string(PropVariantToStringAlloc(&desc)?);
                    let _ = PropVariantClear(&mut desc);
                    let id = string(dev.GetId()?);
                    if id == default {
                        v[0].0 = format!("Default  /  {name}");
                    }
                    v.push((name, id))
                }
                Ok(())
            })();
            CoUninitialize();
        }
        v
    })
    .join()
    .unwrap()
}
pub struct Bus {
    pub session: crate::session::Session,
    pub hz: AtomicU32,
    pub loop_mode: AtomicU32,
    pub rig: Mutex<Rack>,
    pub stop: AtomicBool,
    pub meters: [AtomicU32; 2],
    pub status: Mutex<String>,
    pub skips: AtomicU32,
}
impl Bus {
    pub fn start(
        r: Rack,
        tuning: bool,
        input: String,
        output: String,
        channel: usize,
        demo: bool,
        ir: Impulses,
        fast: bool,
        session: crate::session::Session,
    ) -> Arc<Self> {
        let b = Arc::new(Self {
            session,
            rig: Mutex::new(r),
            hz: AtomicU32::new(0),
            loop_mode: AtomicU32::new(0),
            stop: AtomicBool::new(false),
            meters: Default::default(),
            status: Mutex::new("Opening device…".into()),
            skips: AtomicU32::new(0),
        });
        let a = b.clone();
        thread::spawn(move || unsafe {
            if let Some(id) = output.strip_prefix("asio:") {
                if let Err(e) = asio::run(&a, id, channel, demo, ir) {
                    *a.status.lock().unwrap() = format!("ASIO error  /  {e}");
                }
                a.stop.store(true, Release);
                return;
            }
            let res = CoInitializeEx(None, COINIT_MULTITHREADED)
                .ok()
                .and_then(|_| {
                    let res = if a.session.speaker_check {
                        check_output(&a, output, fast, 0.045)
                    } else if tuning {
                        listen(&a, input, channel)
                    } else {
                        run(&a, input, output, channel, demo, ir, fast)
                    };
                    CoUninitialize();
                    res
                });
            if let Err(e) = res {
                *a.status.lock().unwrap() = format!(
                    "Audio error  /  {}  /  {:?}",
                    if tuning {
                        "Tuner"
                    } else if e.message() == "Input" {
                        "Input"
                    } else if demo || e.message() == "Output" {
                        "Output"
                    } else {
                        "Live"
                    },
                    e.code()
                );
                a.stop.store(true, Release)
            }
        });
        b
    }
}
unsafe fn open(id: String, capture: bool, fast: bool) -> Result<(IAudioClient, usize, u32)> {
    let api = api()?;
    let device = if id.is_empty() {
        api.GetDefaultAudioEndpoint(if capture { eCapture } else { eRender }, eConsole)?
    } else {
        api.GetDevice(&HSTRING::from(id.as_str()))?
    };
    let cl: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
    let mix = cl.GetMixFormat()?;
    let channels = (*mix).nChannels;
    let float = (*mix).wBitsPerSample == 32
        && ((*mix).wFormatTag == 3
            || ((*mix).wFormatTag == 65534 && (*mix).cbSize >= 22 && {
                let tag = (*mix.cast::<WAVEFORMATEXTENSIBLE>()).SubFormat;
                tag == GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71)
            }));
    let nc = if capture { channels } else { 2 };
    let fmt = WAVEFORMATEX {
        wFormatTag: 3,
        nChannels: nc,
        nSamplesPerSec: 48000,
        nAvgBytesPerSec: 192000 * nc as u32,
        nBlockAlign: 4 * nc,
        wBitsPerSample: 32,
        cbSize: 0,
    };
    if fast {
        let native = float && (*mix).nSamplesPerSec == 48000;
        let format = if native {
            mix as *const WAVEFORMATEX
        } else {
            &fmt
        };
        if let Ok(v3) = cl.cast::<IAudioClient3>() {
            let (mut normal, mut quantum, mut min, mut max) = (0, 0, 0, 0);
            let supported =
                v3.GetSharedModeEnginePeriod(format, &mut normal, &mut quantum, &mut min, &mut max);
            #[cfg(test)]
            println!("Native format {native}, periods {min}..{max} default {normal}, quantum {quantum} {supported:?}");
            if supported.is_ok() && quantum > 0 && max >= min {
                let period = (144u32.div_ceil(quantum) * quantum).clamp(min, max);
                if period < normal
                    && v3
                        .InitializeSharedAudioStream(0, period, format, None)
                        .is_ok()
                {
                    CoTaskMemFree(Some(mix.cast()));
                    return Ok((cl, if native { channels } else { nc } as usize, period));
                }
            }
        }
        CoTaskMemFree(Some(mix.cast()));
        return open(id, capture, false);
    }
    // Keep the driver's exact channel mask (including surround headsets).
    // Only the rate is converted by Windows. Fall back on a fresh client.
    if float && channels > 0 {
        let flags = if (*mix).nSamplesPerSec == 48000 {
            0
        } else {
            (*mix).nSamplesPerSec = 48000;
            (*mix).nAvgBytesPerSec = 48000 * (*mix).nBlockAlign as u32;
            AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY
        };
        let ok = cl
            .Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 300000, 0, mix, None)
            .is_ok();
        CoTaskMemFree(Some(mix.cast()));
        if ok {
            return Ok((cl, channels as usize, 0));
        }
    } else {
        CoTaskMemFree(Some(mix.cast()));
    }
    let cl: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
    cl.Initialize(
        AUDCLNT_SHAREMODE_SHARED,
        AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
        300000,
        0,
        &fmt,
        None,
    )?;
    Ok((cl, nc as usize, 0))
}
fn route(frame: &mut [f32], left: f32, right: f32) {
    if frame.len() == 1 {
        frame[0] = (left + right) * 0.5;
    } else {
        frame[0] = left;
        frame[1] = right;
        frame[2..].fill(0.);
    }
}
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
unsafe fn endpoint(id: &str) -> Result<IAudioEndpointVolume> {
    let d = if id.is_empty() {
        api()?.GetDefaultAudioEndpoint(eRender, eConsole)?
    } else {
        api()?.GetDevice(&HSTRING::from(id))?
    };
    d.Activate(CLSCTX_ALL, None)
}
unsafe fn device_muted(v: Option<&IAudioEndpointVolume>) -> bool {
    v.is_some_and(|v| {
        v.GetMute().unwrap_or_default().as_bool()
            || v.GetMasterVolumeLevelScalar().unwrap_or(1.) == 0.
    })
}
unsafe fn muted(volume: Option<&ISimpleAudioVolume>) -> bool {
    volume.is_some_and(|v| {
        v.GetMute().unwrap_or_default().as_bool() || v.GetMasterVolume().unwrap_or(1.) == 0.
    })
}
fn pulse(i: u32) -> [f32; 2] {
    let n = i % 28800;
    let env = (n.min(19200u32.saturating_sub(n)) as f32 / 960.).min(1.);
    let mut frame = [0.; 2];
    frame[(i / 28800).min(1) as usize] =
        env * (n as f32 * std::f32::consts::TAU * 440. / 48000.).sin();
    frame
}
// A short left/right check independent of the guitar, effects and Studio transport.
unsafe fn check_output(bus: &Bus, output: String, fast: bool, gain: f32) -> Result<()> {
    let device = endpoint(&output).ok();
    let (out, channels, _) = open(output, false, fast)?;
    let render: IAudioRenderClient = out.GetService()?;
    let size = out.GetBufferSize()?;
    let volume = out.GetService::<ISimpleAudioVolume>().ok();
    let mut sent = 0;
    let start = std::time::Instant::now();
    *bus.status.lock().unwrap() = "Checking output  /  Left then right".into();
    while !bus.stop.load(Acquire) {
        let pad = out.GetCurrentPadding()?;
        if sent == 57600 && pad == 0 {
            break;
        }
        if start.elapsed() > Duration::from_secs(4) {
            return Err(Error::new(HRESULT(0x800705B4u32 as i32), "Output stalled"));
        }
        let n = size.saturating_sub(pad).min(57600 - sent);
        if n > 0 {
            let ptr = render.GetBuffer(n)?.cast::<f32>();
            std::ptr::write_bytes(ptr, 0, n as usize * channels);
            for i in 0..n {
                let [l, r] = pulse(sent + i);
                route(
                    std::slice::from_raw_parts_mut(ptr.add(i as usize * channels), channels),
                    gain * l,
                    gain * r,
                );
            }
            render.ReleaseBuffer(n, 0)?;
            if sent == 0 {
                out.Start()?;
            }
            sent += n;
        }
        thread::sleep(Duration::from_millis(1));
    }
    out.Stop()?;
    *bus.status.lock().unwrap() = if device_muted(device.as_ref()) {
        "Playback device muted or at zero in Windows".into()
    } else if muted(volume.as_ref()) {
        "Muted in Windows  /  Check Volume mixer".into()
    } else {
        format!("Windows played {sent} frames  /  {channels} channels")
    };
    bus.stop.store(true, Release);
    Ok(())
}
struct Stream {
    r: Rack,
    dsp: Mixer,
    looper: Looper,
    player: crate::session::Player,
    controls: crate::session::Controls,
}
impl Stream {
    fn new(a: &Bus, ir: Impulses) -> Self {
        let r = *a.rig.lock().unwrap();
        Self {
            r,
            dsp: Mixer::new(r, ir),
            looper: Looper::new(),
            player: Default::default(),
            controls: a.session.config.lock().unwrap().clone(),
        }
    }
    fn process(
        &mut self,
        a: &Bus,
        demo: bool,
        count: u32,
        mut input: impl FnMut(usize) -> f32,
        mut output: impl FnMut(usize, f32, f32),
    ) -> [f32; 2] {
        let Self {
            r,
            dsp,
            looper,
            player,
            controls,
        } = self;
        let session = &a.session;
        if let Ok(v) = a.rig.try_lock() {
            *r = *v
        }
        if let Ok(c) = session.config.try_lock() {
            *controls = c.clone();
        }
        player.begin(session);
        let mut recording = session.record.lock().unwrap();
        let mut pk = [0f32; 2];
        for i in 0..count as usize {
            let x = if session.monitor_only {
                0.
            } else if demo {
                dsp.test_signal()
            } else {
                input(i)
            };
            let cue = recording.as_mut().and_then(|rec| rec.cue(controls.click));
            let track = if cue.is_some() {
                [0.; 2]
            } else {
                player.track(&controls, session)
            };
            let x = if controls.reamp && controls.track.is_some() {
                (track[0] + track[1]) * 0.5
            } else {
                looper.tick(x, &a.loop_mode)
            };
            let wet = dsp.tick(x, &r);
            if let Some(rec) = recording.as_mut() {
                if cue.is_none() {
                    rec.push(x, wet);
                }
            }
            let click = if let Some(v) = cue {
                player.restart_beat();
                v
            } else {
                player.click(&controls)
            };
            let gain = if controls.reamp {
                0.
            } else {
                controls.volume * 0.01
            };
            let [l, h] = std::array::from_fn(|j| (wet[j] + track[j] * gain + click).clamp(-1., 1.));
            output(i, l, h);
            pk[0] = pk[0].max(x.abs());
            pk[1] = pk[1].max(l.abs()).max(h.abs())
        }
        drop(recording);
        player.end(session);
        session.peak.fetch_max(pk[0].to_bits(), Relaxed);
        pk
    }
}
unsafe fn run(
    a: &Bus,
    input: String,
    output: String,
    channel: usize,
    demo: bool,
    ir: Impulses,
    fast: bool,
) -> Result<()> {
    let device = endpoint(&output).ok();
    let (out, outputs, render_period) =
        open(output, false, fast).map_err(|e| Error::new(e.code(), "Output"))?;
    let mut capture_period = 0;
    let render: IAudioRenderClient = out.GetService()?;
    let cap = if demo {
        None
    } else {
        let (c, n, period) = open(input, true, fast).map_err(|e| Error::new(e.code(), "Input"))?;
        capture_period = period;
        let src: IAudioCaptureClient = c.GetService()?;
        Some((c, src, n))
    };
    let max = out.GetBufferSize()?;
    let mut stream = Stream::new(a, ir);
    let session = &a.session;
    let mut ring = [0f32; 8192];
    let mut head = 0usize;
    let mut tail = 0usize;
    timeBeginPeriod(1);
    let _timer = Timer;
    if let Some((c, _, _)) = &cap {
        c.Start()?
    }
    // Prime the render clock independently of the first input packet.
    let prime = if render_period == 0 {
        480
    } else {
        render_period
    }
    .min(max);
    render.GetBuffer(prime)?;
    render.ReleaseBuffer(prime, 2)?;
    out.Start()?;
    let mut last_input = std::time::Instant::now();
    let volume = out.GetService::<ISimpleAudioVolume>().ok();
    let mut last_report = std::time::Instant::now();
    *a.status.lock().unwrap() = if demo {
        if session.monitor_only {
            "Studio  /  input off".into()
        } else {
            "Test pluck  /  input off".into()
        }
    } else {
        let frames = |n: u32| {
            if n == 0 {
                "std".to_string()
            } else {
                n.to_string()
            }
        };
        format!(
            "Live  /  48 kHz    IN {}    OUT {} frames",
            frames(capture_period),
            frames(render_period)
        )
    };
    let target = if render_period == 0 {
        960
    } else {
        (render_period * 2).max(288)
    };
    let normal = a.status.lock().unwrap().clone();
    let mut last_sound = std::time::Instant::now();
    let mut last_signal = last_sound;
    while !a.stop.load(Acquire) {
        if last_report.elapsed() > Duration::from_millis(300) {
            last_report = std::time::Instant::now();
            let silent = Duration::from_secs(2);
            let msg = if device_muted(device.as_ref()) {
                "Playback device muted or at zero in Windows"
            } else if muted(volume.as_ref()) {
                "Muted in Windows  /  Check Volume mixer"
            } else if !demo && last_input.elapsed() > silent {
                "No input packets  /  Check Audio I/O"
            } else if !demo && last_signal.elapsed() > silent && last_sound.elapsed() > silent {
                "No guitar signal  /  Check input and channel"
            } else if !session.monitor_only && last_sound.elapsed() > silent {
                "Silent rig  /  Check paths, Master and Out"
            } else {
                &normal
            };
            if let Ok(mut status) = a.status.try_lock() {
                if *status != msg {
                    *status = msg.into();
                }
            }
        }
        if let Some((_, src, n)) = &cap {
            while src.GetNextPacketSize()? > 0 {
                let (mut ptr, mut frames, mut flags) = (std::ptr::null_mut(), 0, 0);
                src.GetBuffer(&mut ptr, &mut frames, &mut flags, None, None)?;
                for i in 0..frames as usize {
                    let x = if flags & 2 != 0 {
                        0.
                    } else {
                        *ptr.cast::<f32>().add(i * n + channel.min(*n - 1))
                    };
                    ring[head % 8192] = if x.is_finite() { x.clamp(-2., 2.) } else { 0. };
                    head += 1;
                }
                src.ReleaseBuffer(frames)?;
                last_input = std::time::Instant::now();
                if head - tail > 2400 {
                    tail = head - 960;
                    a.skips.fetch_add(1, Relaxed);
                }
            }
        }
        let pad = out.GetCurrentPadding()?;
        let mut count = max.saturating_sub(pad).min(target.saturating_sub(pad));
        if !demo {
            // Let backing audio and effect tails continue on a stalled input.
            if head != tail || last_input.elapsed() < Duration::from_millis(45) {
                count = count.min((head - tail) as u32)
            }
        }
        if count > 0 {
            let ptr = render.GetBuffer(count)?.cast::<f32>();
            std::ptr::write_bytes(ptr, 0, count as usize * outputs);
            let pk = stream.process(
                a,
                demo,
                count,
                |_| {
                    if head == tail {
                        return 0.;
                    }
                    let x = ring[tail % 8192];
                    tail += 1;
                    x
                },
                |i, l, h| {
                    route(
                        std::slice::from_raw_parts_mut(ptr.add(outputs * i), outputs),
                        l,
                        h,
                    )
                },
            );
            // Integration tests exercise the real stream silently.
            render.ReleaseBuffer(count, if cfg!(test) { 2 } else { 0 })?;
            if pk[0] > 0.0001 {
                last_signal = std::time::Instant::now();
            }
            if pk[1] > 0.0001 {
                last_sound = std::time::Instant::now();
            }
            for i in 0..2 {
                a.meters[i].fetch_max(pk[i].to_bits(), Relaxed);
            }
        }
        thread::sleep(Duration::from_millis(1));
    }
    out.Stop()?;
    if let Some((c, _, _)) = cap {
        c.Stop()?
    }
    Ok(())
}
#[cfg(test)]
#[test]
fn endpoints() {
    println!(
        "Inputs {}, outputs {}",
        list(true).len() - 1,
        list(false).len() - 1
    );
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
        let (cl, _, period) = open(String::new(), false, true).unwrap();
        println!("WASAPI render period {period} frames, zero means fallback");
        let render: IAudioRenderClient = cl.GetService().unwrap();
        let size = cl.GetBufferSize().unwrap();
        render.GetBuffer(size).unwrap();
        render.ReleaseBuffer(size, 2).unwrap();
        cl.Start().unwrap();
        thread::sleep(Duration::from_millis(60));
        cl.Stop().unwrap();
        drop(render);
        drop(cl);
        CoUninitialize();
    }
}

// Tuning never opens an output stream. Analyze only after releasing the capture packet.
unsafe fn listen(a: &Bus, input: String, channel: usize) -> Result<()> {
    let (device, n, _) = open(input, true, false)?;
    let capture: IAudioCaptureClient = device.GetService()?;
    let mut tracker = crate::tuner::Tracker::new();
    let mut buffer = vec![0f32; device.GetBufferSize()? as usize];
    device.Start()?;
    *a.status.lock().unwrap() = "Tuner   /   Clean input   /   Output muted".into();
    while !a.stop.load(Acquire) {
        if capture.GetNextPacketSize()? == 0 {
            thread::sleep(Duration::from_millis(4));
            continue;
        }
        let (mut ptr, mut frames, mut flags) = (std::ptr::null_mut(), 0, 0);
        capture.GetBuffer(&mut ptr, &mut frames, &mut flags, None, None)?;
        let len = (frames as usize).min(buffer.len());
        for i in 0..len {
            let v = if flags & 2 != 0 {
                0.
            } else {
                *ptr.cast::<f32>().add(i * n + channel.min(n - 1))
            };
            buffer[i] = if v.is_finite() { v.clamp(-2., 2.) } else { 0. };
        }
        capture.ReleaseBuffer(frames)?;
        let mut peak = 0f32;
        for &v in &buffer[..len] {
            peak = peak.max(v.abs());
            if let Some(hz) = tracker.push(v) {
                a.hz.store(hz.to_bits(), Relaxed);
            }
        }
        a.meters[0].fetch_max(peak.to_bits(), Relaxed);
    }
    device.Stop()
}

// An explicit record press captures dry samples to RAM only. 0 live, 1 capture, 2 replay.
struct Looper {
    buf: Vec<f32>,
    len: usize,
    index: usize,
    prev: u32,
}
impl Looper {
    fn new() -> Self {
        Self {
            buf: vec![0.; 48000 * 8],
            len: 0,
            index: 0,
            prev: 0,
        }
    }
    fn tick(&mut self, x: f32, mode: &AtomicU32) -> f32 {
        let state = mode.load(Relaxed);
        if state != self.prev {
            self.index = 0;
            if state == 1 {
                self.len = 0
            }
            self.prev = state;
        }
        match state {
            1 => {
                if self.len < self.buf.len() {
                    self.buf[self.len] = x;
                    self.len += 1
                }
                if self.len == self.buf.len() {
                    let _ = mode.compare_exchange(1, 2, Relaxed, Relaxed);
                }
                x
            }
            2 if self.len >= 2400 => {
                let i = self.index;
                self.index = (i + 1) % self.len;
                self.buf[i] * (i.min(self.len - 1 - i) as f32 / 192.).min(1.)
            }
            2 => {
                mode.store(0, Relaxed);
                x
            }
            _ => x,
        }
    }
}
#[test]
fn dry_loop() {
    let mut d = Looper::new();
    let m = AtomicU32::new(1);
    for _ in 0..384000 {
        d.tick(0.22, &m);
    }
    assert_eq!(m.load(Relaxed), 2);
    for _ in 0..200 {
        d.tick(0., &m);
    }
    assert_eq!(d.tick(0., &m), 0.22);
    m.store(0, Relaxed);
    assert_eq!(d.tick(0.51, &m), 0.51);
}
#[test]
fn devices_check() {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
        for (name, id) in list(false) {
            let dev = if id.is_empty() {
                api()
                    .unwrap()
                    .GetDefaultAudioEndpoint(eRender, eConsole)
                    .unwrap()
            } else {
                api().unwrap().GetDevice(&HSTRING::from(&id)).unwrap()
            };
            let cl: IAudioClient = dev.Activate(CLSCTX_ALL, None).unwrap();
            let fmt = cl.GetMixFormat().unwrap();
            let (n, rate, bits) = (
                (*fmt).nChannels,
                (*fmt).nSamplesPerSec,
                (*fmt).wBitsPerSample,
            );
            CoTaskMemFree(Some(fmt.cast()));
            let check = open(id, false, false).map(|(cl, n, _)| (n, cl.GetBufferSize()));
            if name.starts_with("Default") {
                assert!(check.is_ok());
            }
            println!("{name}: {n} channels at {rate} Hz / {bits} bits. Shared: {check:?}");
        }
        CoUninitialize();
    }
}

#[test]
fn frame_mapping() {
    for n in [1, 2, 6, 8, 16] {
        let mut v = vec![1.; n];
        route(&mut v, 0.2, 0.4);
        if n == 1 {
            assert_eq!(v[0], 0.3);
        } else {
            assert_eq!(v[..2], [0.2, 0.4]);
            assert!(v[2..].iter().all(|&x| x == 0.));
        }
    }
    assert!(pulse(2000)[0].abs() > 0.1 && pulse(2000)[1] == 0.);
    assert!(pulse(30800)[1].abs() > 0.1 && pulse(30800)[0] == 0.);
}

#[test]
fn output_clock() {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
        let bus = Bus {
            session: crate::session::Session::new(Default::default(), 0, false, false),
            rig: Mutex::new(Rack::new(preset(0))),
            hz: Default::default(),
            loop_mode: Default::default(),
            stop: Default::default(),
            meters: Default::default(),
            status: Default::default(),
            skips: Default::default(),
        };
        for (name, id) in list(false) {
            if id.is_empty() || std::env::var("VOLT_TEST_OUTPUT").is_ok_and(|v| name.contains(&v)) {
                bus.stop.store(false, Release);
                check_output(&bus, id, false, 0.).unwrap();
                println!("{name}: {}", bus.status.lock().unwrap());
            }
        }
        CoUninitialize();
    }
}

#[test]
fn pluck_through_windows() {
    for fast in [false, true] {
        let b = Bus::start(
            Rack::new(preset(12)),
            false,
            String::new(),
            String::new(),
            0,
            true,
            Default::default(),
            fast,
            crate::session::Session::new(Default::default(), 0, false, false),
        );
        let start = std::time::Instant::now();
        let mut blocks = 0;
        while start.elapsed() < Duration::from_secs(3) && blocks < 5 && !b.stop.load(Acquire) {
            thread::sleep(Duration::from_millis(25));
            if f32::from_bits(b.meters[1].swap(0, Relaxed)) > 0.001 {
                blocks += 1;
            }
        }
        b.stop.store(true, Release);
        assert!(blocks == 5, "{}", b.status.lock().unwrap());
        println!("Pluck output: {blocks} active windows, fast={fast}");
    }
}
