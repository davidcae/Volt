use std::{io::Read, path::Path, sync::Arc};
pub fn load(path: &Path) -> Result<Vec<f32>, ()> {
    let mut b = Vec::new();
    std::fs::File::open(path)
        .map_err(|_| ())?
        .take(8388608)
        .read_to_end(&mut b)
        .map_err(|_| ())?;
    decode(&b).ok_or(())
}
pub fn wav(b: &[u8]) -> Option<Wave<'_>> {
    if b.get(..4)? != b"RIFF" || b.get(8..12)? != b"WAVE" {
        return None;
    }
    let mut pos = 12;
    let mut fmt = None;
    let mut data = None;
    while pos + 8 <= b.len() {
        let n = u32::from_le_bytes(b[pos + 4..pos + 8].try_into().ok()?) as usize;
        let chunk = b.get(pos + 8..pos + 8 + n)?;
        match &b[pos..pos + 4] {
            b"fmt " => fmt = Some(chunk),
            b"data" => data = Some(chunk),
            _ => {}
        }
        pos += 8 + n + n % 2;
    }
    let f = fmt?;
    let data = data?;
    let short = |i: usize| Some(u16::from_le_bytes(f.get(i..i + 2)?.try_into().ok()?));
    let mut kind = short(0)?;
    if kind == 65534 {
        kind = short(24)?
    }
    let ch = short(2)? as usize;
    let rate = u32::from_le_bytes(f.get(4..8)?.try_into().ok()?);
    if !(1..=2).contains(&ch) || !matches!(rate, 44100 | 48000 | 96000) {
        return None;
    }
    let bits = short(14)?;
    if !matches!((kind, bits), (1, 16 | 24 | 32) | (3, 32)) {
        return None;
    }

    let bytes = bits as usize / 8;
    if data.is_empty() || data.len() % (bytes * ch) != 0 {
        return None;
    }
    Some(Wave {
        data,
        ch,
        rate,
        kind,
        bits,
        bytes,
    })
}
pub struct Wave<'a> {
    data: &'a [u8],
    pub ch: usize,
    pub rate: u32,
    kind: u16,
    bits: u16,
    bytes: usize,
}
impl Wave<'_> {
    pub fn len(&self) -> usize {
        self.data.len() / (self.ch * self.bytes)
    }
    pub fn sample(&self, i: usize, c: usize) -> f32 {
        let frame = &self.data[(i * self.ch + c) * self.bytes..];
        let (kind, bits) = (self.kind, self.bits);
        match (kind, bits) {
            (1, 16) => i16::from_le_bytes([frame[0], frame[1]]) as f32 / 32768.,
            (1, 24) => i32::from_le_bytes([0, frame[0], frame[1], frame[2]]) as f32 / 2147483648.,
            (1, 32) => i32::from_le_bytes(frame[..4].try_into().unwrap()) as f32 / 2147483648.,
            _ => f32::from_le_bytes(frame[..4].try_into().unwrap()),
        }
    }
}
fn decode(b: &[u8]) -> Option<Vec<f32>> {
    let wave = wav(b)?;
    let rate = wave.rate;
    let mut raw = Vec::new();
    for i in 0..wave.len().min(10000) {
        let x = wave.sample(i, 0);
        if !x.is_finite() || x.abs() > 64. {
            return None;
        }
        raw.push(x)
    }
    let peak = raw.iter().fold(0f32, |a, x| a.max(x.abs()));
    if peak < 1e-8 {
        return None;
    }
    let start = raw.iter().position(|x| x.abs() > peak * 0.0003)?;
    let mut taps = vec![0.; 2048];
    for (i, t) in taps.iter_mut().enumerate() {
        let x = i as f32 * rate as f32 / 48000.;
        let j = x as usize + start;
        if j >= raw.len() {
            break;
        }
        *t = (raw[j] * (1. - x.fract()) + raw.get(j + 1).copied().unwrap_or(0.) * x.fract())
            * ((2048 - i) as f32 / 128.).min(1.);
    }
    let norm = taps.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm < 1e-8 {
        return None;
    }
    let sum = taps.iter().map(|x| x.abs()).sum::<f32>();
    for x in &mut taps {
        *x *= (0.38 / norm).min(5. / sum)
    }
    Some(taps)
}
pub struct Cab {
    taps: Arc<Vec<f32>>,
    buf: Vec<f32>,
    head: usize,
}
impl Cab {
    pub fn new(taps: Arc<Vec<f32>>) -> Self {
        Self {
            taps,
            buf: vec![0.; 4096],
            head: 0,
        }
    }
    pub fn process(&mut self, x: f32) -> f32 {
        self.head = (self.head + 2047) & 2047;
        self.buf[self.head] = x;
        self.buf[self.head + 2048] = x;
        let mut acc = [0f32; 8];
        for (a, b) in self.buf[self.head..self.head + 2048]
            .chunks_exact(8)
            .zip(self.taps.chunks_exact(8))
        {
            for i in 0..8 {
                acc[i] += a[i] * b[i]
            }
        }
        acc.iter().sum()
    }
}
#[test]
fn impulse() {
    let mut wave=Vec::from(&b"RIFF\x28\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\xbb\0\0\0\x77\x01\0\x02\0\x10\0data\x04\0\0\0"[..]);
    wave.extend([0, 64, 0, 32]);
    for i in 0..wave.len() {
        assert!(decode(&wave[..i]).is_none())
    }
    let mut c = Cab::new(Arc::new(decode(&wave).unwrap()));
    let peak = c.process(1.);
    assert!(peak > 0.);
    assert_eq!(c.process(0.), peak * 0.5);
    assert_eq!(c.process(0.), 0.);
}
