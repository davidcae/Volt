// Mono, single-layer NAM LSTM. Parse off the render thread, then reuse the
// immutable weight matrix across channels, with independent recurrent state.
use serde_json::Value;
use std::sync::Arc;
const MAX: usize = 24;
#[derive(Debug, PartialEq)]
pub struct Model {
    pub name: String,
    pub json: String,
    n: usize,
    w: Vec<f32>,
}
impl Model {
    pub fn parse(src: &str) -> Result<Arc<Self>, &'static str> {
        if src.len() > 1048576 {
            return Err("Model exceeds 1 MiB");
        }
        let v: Value = serde_json::from_str(src).map_err(|_| "Invalid NAM JSON")?;
        if v["architecture"] != "LSTM" {
            return Err("Only LSTM NAM models are supported");
        }
        if v["sample_rate"].as_f64() != Some(48000.) {
            return Err("Use a 48 kHz NAM model");
        }
        let c = &v["config"];
        let n = c["hidden_size"].as_u64().unwrap_or(0) as usize;
        if c["num_layers"] != 1
            || c["input_size"] != 1
            || !(1..=MAX).contains(&n)
            || (!c["output_size"].is_null() && c["output_size"] != 1)
        {
            return Err("Use mono LSTM, one layer, 1-24 hidden units");
        }
        let count = 4 * n * (n + 1) + 7 * n + 1;
        let weights = v["weights"]
            .as_array()
            .filter(|v| v.len() == count)
            .ok_or("Unsupported NAM weight layout")?;
        let w = weights
            .iter()
            .map(|x| {
                x.as_f64()
                    .filter(|v| v.abs() <= 10000.)
                    .map(|v| v as f32)
                    .ok_or("Invalid NAM weight")
            })
            .collect::<Result<Vec<_>, _>>()?;
        let name = v["metadata"]["name"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("User LSTM")
            .chars()
            .filter(|c| !c.is_control())
            .take(18)
            .collect();
        Ok(Arc::new(Self {
            name,
            json: src
                .lines()
                .map(str::trim)
                .collect::<Vec<_>>()
                .join(" ")
                .replace('\t', " "),
            n,
            w,
        }))
    }
    pub fn load(path: &std::path::Path) -> Result<Arc<Self>, &'static str> {
        use std::io::Read;
        let mut s = String::new();
        std::fs::File::open(path)
            .and_then(|f| f.take(1048577).read_to_string(&mut s))
            .map_err(|_| "Cannot read NAM file")?;
        Self::parse(&s)
    }
}
pub struct Net {
    model: Arc<Model>,
    h: [f32; MAX + 1],
    c: [f32; MAX],
}
impl Net {
    pub fn factory() -> Self {
        static STOCK: std::sync::OnceLock<Arc<Model>> = std::sync::OnceLock::new();
        Self::new(
            STOCK
                .get_or_init(|| Model::parse(include_str!("copper.nam")).unwrap())
                .clone(),
        )
    }
    pub fn new(model: Arc<Model>) -> Self {
        let n = model.n;
        let start = 4 * n * (n + 2);
        let mut h = [0.; MAX + 1];
        let mut c = [0.; MAX];
        h[1..=n].copy_from_slice(&model.w[start..start + n]);
        c[..n].copy_from_slice(&model.w[start + n..start + 2 * n]);
        Self { model, h, c }
    }
    pub fn tick(&mut self, x: f32) -> f32 {
        let n = self.model.n;
        let w = &self.model.w;
        let mut gates = [0.; MAX * 4];
        self.h[0] = x.clamp(-8., 8.);
        let (mat, tail) = w.split_at(4 * n * (n + 1));
        for ((out, row), bias) in gates.iter_mut().zip(mat.chunks_exact(n + 1)).zip(tail) {
            *out = row.iter().zip(&self.h).fold(*bias, |v, (a, b)| v + a * b);
        }
        let sigmoid = |z: f32| 1. / (1. + (-z).exp());
        let head = &tail[6 * n..];
        let mut y = head[n];
        for i in 0..n {
            self.c[i] =
                sigmoid(gates[n + i]) * self.c[i] + sigmoid(gates[i]) * gates[2 * n + i].tanh();
            self.h[i + 1] = sigmoid(gates[3 * n + i]) * self.c[i].tanh();
            y += self.h[i + 1] * head[i];
        }
        y.clamp(-4., 4.)
    }
}
#[test]
fn reference_vector() {
    let mut net = Net::factory();
    // Independently calculated with NumPy using the exported weights.
    for (x, y) in [0., 0.1, 0.4, -0.23, -0.1, 0.04, 0.].into_iter().zip([
        0.,
        0.11541575,
        0.29708326,
        -0.17212237,
        -0.16160295,
        0.005109657,
        0.01592778,
    ]) {
        assert!((net.tick(x) - y).abs() < 2e-6);
    }
    let src = include_str!("copper.nam");
    for bad in [
        src.replace("48000", "44100"),
        src.replace("LSTM", "WaveNet"),
        src.replace("hidden_size\":12", "hidden_size\":999"),
    ] {
        assert!(Model::parse(&bad).is_err());
    }
}
