// Native Windows x64 ASIO host. All driver calls and lifetime management live
// on the audio owner thread. The callback only touches preallocated buffers.
use super::{pulse, Bus, Impulses, Stream};
use std::{
    ffi::c_void,
    ptr::null_mut,
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::*},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};
use windows::{
    core::GUID,
    Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED},
};
type P = *mut c_void;
type R<T> = Result<T, String>;
#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(root: isize, key: *const u16, flags: u32, access: u32, out: *mut isize)
        -> i32;
    fn RegEnumKeyW(h: isize, i: u32, name: *mut u16, len: u32) -> i32;
    fn RegGetValueW(
        h: isize,
        key: *const u16,
        name: *const u16,
        flags: u32,
        kind: *mut u32,
        data: P,
        size: *mut u32,
    ) -> i32;
    fn RegCloseKey(h: isize) -> i32;
}
#[link(name = "ole32")]
extern "system" {
    fn CoCreateInstance(
        id: *const GUID,
        outer: P,
        context: u32,
        iid: *const GUID,
        out: *mut P,
    ) -> i32;
}
#[link(name = "user32")]
extern "system" {
    fn GetDesktopWindow() -> P;
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn guid(s: &str) -> Option<GUID> {
    let hex = s.trim_matches(['{', '}']).replace("-", "");
    if hex.len() != 32 {
        return None;
    }
    Some(GUID::from_u128(u128::from_str_radix(&hex, 16).ok()?))
}
pub fn drivers() -> Vec<(String, String)> {
    let mut list = Vec::new();
    unsafe {
        let mut key = 0;
        if RegOpenKeyExW(
            -2147483646,
            wide("SOFTWARE\\ASIO").as_ptr(),
            0,
            0x20019,
            &mut key,
        ) != 0
        {
            return list;
        }
        for i in 0..128 {
            let mut name = [0u16; 256];
            if RegEnumKeyW(key, i, name.as_mut_ptr(), 256) != 0 {
                break;
            }
            let mut id = [0u16; 80];
            let mut len = 160;
            if RegGetValueW(
                key,
                name.as_ptr(),
                wide("CLSID").as_ptr(),
                2,
                null_mut(),
                id.as_mut_ptr().cast(),
                &mut len,
            ) == 0
            {
                let decode = |a: &[u16]| {
                    String::from_utf16_lossy(
                        &a[..a.iter().position(|v| *v == 0).unwrap_or(a.len())],
                    )
                };
                let id = decode(&id);
                if guid(&id).is_some() {
                    list.push((decode(&name), format!("asio:{id}")));
                }
            }
        }
        RegCloseKey(key);
    }
    list
}
#[repr(C)]
struct Info {
    channel: i32,
    input: i32,
    active: i32,
    group: i32,
    kind: i32,
    name: [u8; 32],
}
#[repr(C)]
struct Buffer {
    input: i32,
    channel: i32,
    ptr: [P; 2],
}
#[repr(C)]
struct Callbacks {
    switch: extern "C" fn(i32, i32),
    rate: extern "C" fn(f64),
    message: extern "C" fn(i32, i32, P, *mut f64) -> i32,
    time: usize,
}
#[repr(C)]
struct Vtable {
    query: usize,
    add: usize,
    release: unsafe extern "system" fn(P) -> u32,
    init: unsafe extern "system" fn(P, P) -> i32,
    name: usize,
    version: usize,
    error: usize,
    start: unsafe extern "system" fn(P) -> i32,
    stop: unsafe extern "system" fn(P) -> i32,
    channels: unsafe extern "system" fn(P, *mut i32, *mut i32) -> i32,
    latencies: usize,
    sizes: unsafe extern "system" fn(P, *mut i32, *mut i32, *mut i32, *mut i32) -> i32,
    can_rate: usize,
    get_rate: unsafe extern "system" fn(P, *mut f64) -> i32,
    set_rate: unsafe extern "system" fn(P, f64) -> i32,
    clocks: usize,
    set_clock: usize,
    position: usize,
    info: unsafe extern "system" fn(P, *mut Info) -> i32,
    create: unsafe extern "system" fn(P, *mut Buffer, i32, i32, *mut Callbacks) -> i32,
    dispose: unsafe extern "system" fn(P) -> i32,
    panel: unsafe extern "system" fn(P) -> i32,
}
struct Owner(P);
impl Owner {
    unsafe fn api(&self) -> &Vtable {
        &**(self.0 as *const *const Vtable)
    }
}
impl Drop for Owner {
    fn drop(&mut self) {
        unsafe {
            (self.api().release)(self.0);
        }
    }
}
struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
static OWNER: Mutex<()> = Mutex::new(());
static ACTIVE: Mutex<Option<State>> = Mutex::new(None);
static RESTART: AtomicBool = AtomicBool::new(false);
static BLOCKS: AtomicU32 = AtomicU32::new(0);
#[derive(Clone, Copy)]
struct Port {
    addr: [usize; 2],
    kind: i32,
}
impl Port {
    unsafe fn read(self, b: usize, i: usize) -> f32 {
        let p = self.addr[b] as *const u8;
        let x = match self.kind {
            16 => p.cast::<i16>().add(i).read_unaligned() as f32 / 32768.,
            17 => {
                let q = p.add(i * 3);
                i32::from_le_bytes([0, *q, *q.add(1), *q.add(2)]) as f32 / 2147483648.
            }
            18 => p.cast::<i32>().add(i).read_unaligned() as f32 / 2147483648.,
            19 => p.cast::<f32>().add(i).read_unaligned(),
            20 => p.cast::<f64>().add(i).read_unaligned() as f32,
            _ => 0.,
        };
        if x.is_finite() {
            x.clamp(-2., 2.)
        } else {
            0.
        }
    }
    unsafe fn write(self, b: usize, i: usize, x: f32) {
        let p = self.addr[b] as *mut u8;
        match self.kind {
            16 => p.cast::<i16>().add(i).write_unaligned((x * 32767.) as i16),
            17 => {
                let bytes = ((x * 8388607.) as i32).to_le_bytes();
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), p.add(i * 3), 3);
            }
            18 => p
                .cast::<i32>()
                .add(i)
                .write_unaligned((x * 2147483647.) as i32),
            19 => p.cast::<f32>().add(i).write_unaligned(x),
            20 => p.cast::<f64>().add(i).write_unaligned(x as f64),
            _ => {}
        }
    }
}
struct State {
    a: Arc<Bus>,
    stream: Stream,
    input: Option<Port>,
    out: [Port; 2],
    n: u32,
    demo: bool,
    sent: u32,
}
impl State {
    unsafe fn fill(&mut self, b: usize) {
        let a = &self.a;
        let [l, r] = self.out;
        if a.session.speaker_check || a.stop.load(Acquire) {
            for i in 0..self.n as usize {
                let [x, y] = if self.sent < 57600 && !a.stop.load(Acquire) {
                    pulse(self.sent)
                } else {
                    [0.; 2]
                };
                let gain = if cfg!(test) { 0. } else { 0.045 };
                l.write(b, i, gain * x);
                r.write(b, i, gain * y);
                self.sent += 1;
            }
        } else {
            let input = self.input;
            let peaks = self.stream.process(
                a,
                self.demo,
                self.n,
                |i| input.map_or(0., |p| p.read(b, i)),
                |i, x, y| {
                    l.write(b, i, if cfg!(test) { 0. } else { x });
                    r.write(b, i, if cfg!(test) { 0. } else { y });
                },
            );
            for j in 0..2 {
                a.meters[j].fetch_max(peaks[j].to_bits(), Relaxed);
            }
        }
        BLOCKS.fetch_add(1, Release);
    }
}
extern "C" fn switch(index: i32, _direct: i32) {
    if !(0..=1).contains(&index) {
        return;
    }
    if std::panic::catch_unwind(|| {
        if let Ok(mut guard) = ACTIVE.try_lock() {
            if let Some(s) = guard.as_mut() {
                unsafe { s.fill(index as usize) }
            }
        }
    })
    .is_err()
    {
        RESTART.store(true, Release);
    }
}
extern "C" fn rate(hz: f64) {
    if (hz - 48000.).abs() > 0.5 {
        RESTART.store(true, Release);
    }
}
extern "C" fn message(sel: i32, arg: i32, _: P, _: *mut f64) -> i32 {
    match sel {
        1 => matches!(arg, 2 | 3 | 4 | 5) as i32,
        2 => 2,
        3..=5 => {
            RESTART.store(true, Release);
            1
        }
        _ => 0,
    }
}
fn check(code: i32, what: &str) -> R<()> {
    if code == 0 {
        Ok(())
    } else {
        Err(format!("{what} ({code})"))
    }
}
unsafe fn open(id: &str) -> R<(Apartment, Owner)> {
    let guid = guid(id).ok_or("Invalid driver ID")?;
    CoInitializeEx(None, COINIT_APARTMENTTHREADED)
        .ok()
        .map_err(|_| "COM unavailable")?;
    let _apt = Apartment;
    let mut p = null_mut();
    if CoCreateInstance(&guid, null_mut(), 1, &guid, &mut p) < 0 || p.is_null() {
        return Err("Cannot load driver".into());
    }
    let owner = Owner(p);
    let v = owner.api();
    if (v.init)(p, GetDesktopWindow()) == 0 {
        return Err("Driver initialization failed".into());
    }
    Ok((_apt, owner))
}
pub fn panel(id: String) -> std::thread::JoinHandle<R<()>> {
    std::thread::spawn(move || unsafe {
        let _guard = OWNER
            .try_lock()
            .map_err(|_| "Stop ASIO before opening the panel")?;
        let (_apt, owner) = open(id.trim_start_matches("asio:"))?;
        check((owner.api().panel)(owner.0), "Driver settings")
    })
}
pub unsafe fn run(a: &Arc<Bus>, id: &str, channel: usize, demo: bool, ir: Impulses) -> R<()> {
    let _owner = OWNER.lock().map_err(|_| "Restart VOLT")?;
    if a.stop.load(Acquire) {
        return Ok(());
    }
    let (id, requested) = id.split_once('/').unwrap_or((id, "0"));
    let requested = requested.parse::<i32>().unwrap_or_default();
    let (_apt, owner) = open(id)?;
    let p = owner.0;
    let v = owner.api();
    let (mut ni, mut no) = (0, 0);
    check((v.channels)(p, &mut ni, &mut no), "Channel query")?;
    if no < 2 || (!demo && channel >= ni as usize) {
        return Err("Check input and stereo output channels".into());
    }
    let mut hz = 0.;
    check((v.get_rate)(p, &mut hz), "Rate query")?;
    let original = hz;
    if (hz - 48000.).abs() > 0.5 {
        check((v.set_rate)(p, 48000.), "Requires 48 kHz")?;
    }
    let result = (|| -> R<()> {
        check((v.get_rate)(p, &mut hz), "Rate query")?;
        if (hz - 48000.).abs() > 0.5 {
            return Err("Set ASIO driver to 48 kHz".into());
        }
        let (mut min, mut max, mut preferred, mut step) = (0, 0, 0, 0);
        check(
            (v.sizes)(p, &mut min, &mut max, &mut preferred, &mut step),
            "Buffer query",
        )?;
        let valid = requested >= min
            && requested <= max
            && requested > 0
            && match step {
                -1 => (requested as u32).is_power_of_two(),
                0 => requested == preferred,
                s if s > 0 => (requested - min) % s == 0,
                _ => false,
            };
        let n = if valid { requested } else { preferred };
        if !(8..=16384).contains(&n) {
            return Err("Invalid buffer size".into());
        }
        let mut buffers = vec![];
        let mut kinds = vec![];
        for (input, ch) in [(0, 0), (0, 1), (1, channel as i32)] {
            if input == 1 && demo {
                continue;
            }
            let mut info = Info {
                channel: ch,
                input,
                active: 0,
                group: 0,
                kind: 0,
                name: [0; 32],
            };
            check((v.info)(p, &mut info), "Channel format")?;
            if !(16..=20).contains(&info.kind) {
                return Err(format!("Unsupported ASIO format {}", info.kind));
            }
            kinds.push(info.kind);
            buffers.push(Buffer {
                input,
                channel: ch,
                ptr: [null_mut(); 2],
            });
        }
        let mut callbacks = Callbacks {
            switch,
            rate,
            message,
            time: 0,
        };
        RESTART.store(false, Release);
        BLOCKS.store(0, Release);
        let stream = Stream::new(a, ir);
        check(
            (v.create)(
                p,
                buffers.as_mut_ptr(),
                buffers.len() as i32,
                n,
                &mut callbacks,
            ),
            "Create buffers",
        )?;
        let result = (|| -> R<()> {
            if buffers.iter().any(|b| b.ptr.iter().any(|p| p.is_null())) {
                return Err("Missing ASIO buffers".into());
            }
            let port = |i: usize| Port {
                addr: buffers[i].ptr.map(|p| p as usize),
                kind: kinds[i],
            };
            let out = [port(0), port(1)];
            for ch in out {
                for b in 0..2 {
                    for i in 0..n as usize {
                        ch.write(b, i, 0.);
                    }
                }
            }
            *ACTIVE.lock().unwrap() = Some(State {
                a: a.clone(),
                stream,
                input: (!demo).then(|| port(2)),
                out,
                n: n as u32,
                demo,
                sent: 0,
            });
            check((v.start)(p), "Start driver")?;
            *a.status.lock().unwrap() = format!(
                "ASIO  /  48 kHz  /  {n} frames  /  {:.2} ms per buffer",
                n as f32 / 48.
            );
            let mut last = Instant::now();
            let mut blocks = 0;
            let mut err = None;
            while !a.stop.load(Acquire) {
                let now = BLOCKS.load(Acquire);
                if now != blocks {
                    blocks = now;
                    last = Instant::now();
                }
                if RESTART.load(Acquire) {
                    err = Some("Driver changed. Restart playback.");
                    break;
                }
                if last.elapsed() > Duration::from_secs(3) {
                    err = Some("Driver stalled");
                    break;
                }
                if a.session.speaker_check && blocks as i64 * n as i64 > 57600 + 2 * n as i64 {
                    break;
                }
                std::thread::sleep(Duration::from_millis(8));
            }
            (v.stop)(p);
            if let Some(msg) = err {
                return Err(msg.into());
            }
            Ok(())
        })();
        ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).take();
        (v.dispose)(p);
        result
    })();
    if (original - 48000.).abs() > 0.5 && original > 0. {
        (v.set_rate)(p, original);
    }
    result
}
#[test]
fn formats() {
    for kind in 16..=20 {
        let mut buffer = [0u8; 32];
        let port = Port {
            kind,
            addr: [buffer.as_mut_ptr() as usize; 2],
        };
        for (i, x) in [-0.95, 0.0, 0.72].into_iter().enumerate() {
            unsafe {
                port.write(0, i, x);
                assert!((port.read(0, i) - x).abs() < 0.0001);
            }
        }
    }
}
#[test]
fn installed_asio() {
    let drivers = drivers();
    println!("ASIO drivers {drivers:?}");
    let Ok(name) = std::env::var("VOLT_TEST_ASIO") else {
        return;
    };
    let id = &drivers.iter().find(|d| d.0 == name).unwrap().1;
    let mut session = crate::session::Session::new(Default::default(), 0, false, false);
    session.speaker_check = true;
    let bus = Bus::start(
        crate::dsp::Rack::new(crate::dsp::preset(0)),
        false,
        String::new(),
        format!("{id}/128"),
        0,
        true,
        Default::default(),
        false,
        session,
    );
    for _ in 0..600 {
        if bus.stop.load(Acquire) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let msg = bus.status.lock().unwrap().clone();
    println!("{msg}, {} blocks", BLOCKS.load(Acquire));
    assert!(bus.stop.load(Acquire) && !msg.contains("error") && BLOCKS.load(Acquire) > 2);
    let bus = Bus::start(
        crate::dsp::Rack::new(crate::dsp::preset(0)),
        false,
        String::new(),
        id.clone(),
        0,
        true,
        Default::default(),
        false,
        crate::session::Session::new(Default::default(), 0, false, false),
    );
    for _ in 0..400 {
        if bus.stop.load(Acquire) || bus.meters[1].load(Relaxed) > 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let peak = f32::from_bits(bus.meters[1].load(Relaxed));
    bus.stop.store(true, Release);
    println!("ASIO silent pluck {peak}");
    assert!(peak > 0.001);
    let _guard = OWNER.lock().unwrap();
}
