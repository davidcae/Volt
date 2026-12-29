use super::studio::shade;
use super::*;
pub const METAL: [u32; AMPS.len()] = [
    0xc4d1da, 0xe4b775, 0xffcf80, 0x8996a6, 0xcacdd1, 0xeab861, 0xc3c6c7, 0xba5350, 0xe7bd7d,
    0x9bacc3, 0xe4d8c0, 0xd18d66, 0x95c4ef, 0xe9b65a, 0xabc39a, 0xd1c5ab, 0x9ca7cb, 0xffdb87,
    0x8fbbb5, 0x9ccce0, 0xb8c878, 0x82bcec, 0xe68988, 0x71d5cc, 0xefeadb, 0xd2abec, 0xefb874,
    0x9de5ec, 0xefa1cd, 0xafb7e6, 0xd9ae78, 0xdf9959, 0xacc7ce, 0xedc076, 0xffdb94, 0xe9a868,
    0xefbf69, 0xb7c7d4, 0xadc2ae, 0x97adc7,
];
pub fn alloy(i: usize) -> Color32 {
    let v = METAL[i];
    rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}
pub fn setup(ctx: &Context) {
    let mut defs = FontDefinitions::default();
    let root =
        std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:/Windows".into()))
            .join("Fonts");
    for (name, file) in [
        ("display", "seguibli.ttf"),
        ("bold", "seguisb.ttf"),
        ("body", "segoeui.ttf"),
    ] {
        let mut keys = defs.families[&FontFamily::Proportional].clone();
        if let Ok(bytes) = fs::read(root.join(file)) {
            defs.font_data
                .insert(name.into(), Arc::new(FontData::from_owned(bytes)));
            keys.insert(0, name.into());
        }
        let family = if name == "body" {
            FontFamily::Proportional
        } else {
            FontFamily::Name(name.into())
        };
        defs.families.insert(family, keys);
    }
    ctx.set_fonts(defs);
    let mut style = Visuals::dark();
    style.override_text_color = Some(FG);
    style.window_fill = rgb(30, 33, 38);
    style.panel_fill = BG;
    style.selection.bg_fill = rgb(150, 83, 36);
    style.selection.stroke = Stroke::new(1.5, AMBER);
    style.widgets.active.bg_fill = rgb(120, 74, 40);
    style.widgets.hovered.bg_fill = rgb(65, 70, 78);
    style.widgets.inactive.bg_fill = rgb(46, 50, 57);
    style.extreme_bg_color = INK;
    ctx.set_visuals(style);
}
fn noise(x: i32, y: i32) -> f32 {
    let mut v = (x as u32).wrapping_mul(2654435761) ^ (y as u32).wrapping_mul(2246822519);
    v = (v ^ (v >> 15)).wrapping_mul(3266489917);
    ((v ^ (v >> 16)) & 255) as f32 / 255. - 0.5
}
fn mat(kind: u8) -> ColorImage {
    let (w, h) = match kind {
        0 => (1536, 672),
        1 => (1024, 328),
        2 => (1536, 232),
        3 => (1536, 296),
        4 | 5 => (144, 144),
        6 => (440, 630),
        _ => (900, 680),
    };
    let mut pix = Vec::with_capacity(w * h);
    for j in 0..h {
        let v = j as f32 / h as f32;
        for i in 0..w {
            let u = i as f32 / w as f32;
            let (x, y) = (i as i32, j as i32);
            let n = noise(x, y);
            let a = noise(x / 3, y / 3);
            let gray = |t: f32| Color32::from_gray(t.clamp(0., 255.) as u8);
            let c = match kind {
                0 => {
                    let t = 1. - ((u - 0.44).powi(2) * 2.1 + (v - 0.28).powi(2) * 1.5).min(1.);
                    let wall = if v < 0.815 {
                        let p = (x + 2) % 36;
                        (18. + 40. * t
                            + if p < 6 {
                                -13.
                            } else if p < 8 {
                                9.
                            } else {
                                (p as f32 / 36. - 0.6) * 11.
                            })
                            * (1. - 0.64 * v)
                    } else {
                        (22. + 44. * (1. - v) * 4.) * (0.62 + 0.38 * t) + noise(y, 0) * 6.
                    };
                    let b = wall + 6. * n + 2. * a;
                    let warm = (1. - u) * t;
                    rgb(
                        (b * (1. + warm * 0.68)) as u8,
                        (b * (1. + warm * 0.26)) as u8,
                        (b * (1.15 - warm * 0.32)) as u8,
                    )
                }
                1 | 7 => {
                    let m = (x + ((y / 6) % 2) * 3) % 6;
                    let f = if m < 3 {
                        [0.87, 1.3, 1., 0.74, 0.44, 0.64][(y % 6) as usize]
                    } else {
                        [0.42, 0.34, 0.58, 0.74, 1.1, 0.76][(y % 6) as usize]
                    };
                    let edge = (u.min(1. - u) * 45.).min(v.min(1. - v) * 13.).min(1.);
                    let b = (62. + n * 31. + a * 10.) * f * (0.48 + 0.52 * edge) * (1.13 - 0.4 * v);
                    if kind == 7 {
                        Color32::from_rgba_unmultiplied(
                            b as u8,
                            b as u8,
                            b as u8,
                            if m < 2 { 110 } else { 48 },
                        )
                    } else {
                        gray(b)
                    }
                }
                2 => {
                    let b = 176.
                        + v * 38.
                        + (u * 10. + v * 0.6).cos() * 19.
                        + noise(y, 28) * 13.
                        + n * 14.
                        + (1. - (u - 0.34).abs() * 6.).max(0.) * 32.;
                    gray(b)
                }
                3 | 6 => {
                    let edge = (u.min(1. - u) * w as f32).min(v.min(1. - v) * h as f32);
                    let grain = if kind == 3 {
                        a * 32. + n * 29. + noise(x / 7, y / 6) * 13.
                    } else {
                        n * 13. + a * 5.
                    };
                    let val = if kind == 3 {
                        49. + (1. - v) * 21.
                    } else {
                        197. + 44. * (1. - v)
                    };
                    gray(
                        (val + grain) * (0.88 + 0.12 * (u * 5.).sin())
                            + (9. - edge).max(0.) * (if v < 0.5 { 7. } else { -7. }),
                    )
                }
                _ => {
                    let dx = 2. * u - 1.;
                    let dy = 2. * v - 1.;
                    let r = dx.hypot(dy);
                    if r >= 1. {
                        Color32::TRANSPARENT
                    } else {
                        let angle = dy.atan2(dx);
                        let lit = -(dx * 0.34 + dy * 0.88);
                        let brushed = (angle * 2. + 0.7).cos().abs().powi(6);
                        let b = if r > 0.95 {
                            24. + lit * 18.
                        } else if r > 0.76 {
                            (if kind == 4 { 44. } else { 146. })
                                + lit * 38.
                                + (angle * 48.).cos() * 18.
                                + brushed * 31.
                        } else if r > 0.71 {
                            95. + lit * 65. + brushed * 85.
                        } else if r > 0.68 {
                            14.
                        } else if kind == 4 {
                            42. + lit * 27. + brushed * 10. + n * 5.
                        } else {
                            153. + brushed * 86. + lit * 21. + (r * 236.).cos() * 8. + n * 8.
                        };
                        gray(b)
                    }
                }
            };
            pix.push(c)
        }
    }
    ColorImage::new([w, h], pix)
}
impl Canvas<'_> {
    pub fn material(&self, kind: u8, x: f32, y: f32, w: f32, h: f32, tint: Color32) {
        let key = Id::unique(("surface", kind));
        let ctx = self.ui.ctx();
        let texture = ctx
            .data(|d| d.get_temp::<TextureHandle>(key))
            .unwrap_or_else(|| {
                let tex = ctx.load_texture(
                    format!("material-{kind}"),
                    mat(kind),
                    TextureOptions::LINEAR,
                );
                ctx.data_mut(|d| d.insert_temp(key, tex.clone()));
                tex
            });
        self.ui.painter().image(
            texture.id(),
            self.rect(x, y, w, h),
            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
            tint,
        );
    }
    pub fn typeface(&self, x: f32, y: f32, t: &str, z: f32, c: Color32, font: &'static str) {
        self.ui.painter().text(
            self.pt(x, y),
            Align2::CENTER_CENTER,
            t,
            FontId::new(z * self.s, FontFamily::Name(font.into())),
            c,
        );
    }
    pub fn bold(&self, x: f32, y: f32, t: &str, z: f32, c: Color32) {
        self.typeface(x, y, t, z, c, "bold");
    }
    pub fn logo(&self, x: f32, y: f32, t: &str, z: f32, c: Color32) {
        self.typeface(x, y, t, z, c, "display");
    }
    pub fn bolt(&self, x: f32, y: f32, s: f32, c: Color32) {
        for tri in [
            [(-2., -15.), (12., -15.), (-11., 3.)],
            [(12., -15.), (-1., 3.), (-11., 3.)],
            [(-4., -3.), (10., -3.), (-8., 16.)],
        ] {
            self.ui.painter().add(Shape::convex_polygon(
                tri.map(|(a, b)| self.pt(x + a * s, y + b * s)).to_vec(),
                c,
                Stroke::NONE,
            ));
        }
    }
    pub fn light(&self, x: f32, y: f32, r: f32, c: Color32) {
        for k in (1..=10).rev() {
            self.dot(
                x,
                y,
                r * (1. + k as f32 * 0.35),
                Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (21 - k * 2) as u8),
            );
        }
        self.dot(x, y, r, c);
        self.dot(x - r * 0.16, y - r * 0.22, r * 0.52, rgb(255, 235, 174));
    }
    pub fn dial(&self, x: f32, y: f32, i: usize, k: &mut f32, title: &str, light: bool) {
        let res = self
            .ui
            .interact(
                self.rect(x - 44., y - 46., 88., 104.),
                Id::unique(("amp-dial", i)),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(CursorIcon::ResizeVertical);
        let fine = self
            .ui
            .input(|i| if i.modifiers.shift { 0.12 } else { 0.68 });
        if res.dragged() {
            *k -= res.drag_delta().y * fine;
        }
        if res.hovered() {
            *k += self.ui.input(|i| i.smooth_scroll_delta.y) * 0.13 * fine;
        }
        if res.double_clicked() {
            *k = 50.;
        }
        *k = k.clamp(0., 100.);
        let ink = if light { rgb(26, 22, 18) } else { FG };
        let polar = |n: f32, d: f32| {
            let a = (n - 0.5) * 4.85;
            (x + a.sin() * d, y - a.cos() * d)
        };
        for j in 0..=20 {
            let f = j as f32 / 20.;
            let (a, b) = polar(f, 32.);
            let (u, v) = polar(f, if j % 2 == 0 { 37. } else { 34. });
            self.line(a, b, u, v, if j % 2 == 0 { 1.7 } else { 0.85 }, ink);
        }
        for j in 0..7 {
            self.dot(
                x + 1.,
                y + 5.,
                32. - j as f32 * 0.6,
                Color32::from_black_alpha(28),
            );
        }
        self.material(4, x - 29., y - 29., 58., 58., Color32::WHITE);
        let (a, b) = polar(*k / 100., 25.);
        let (u, v) = polar(*k / 100., 11.);
        self.line(a, b, u, v, 3., FG);
        self.bold(x, y + 47., title, 12.5, ink);
        if res.hovered() || res.dragged() {
            self.boxx(x - 27., y - 71., 54., 25., 5, AMBER);
            self.bold(x, y - 59., &format!("{:.1}", *k / 10.), 14., INK)
        }
    }
}
impl Canvas<'_> {
    pub fn hardware(&self, x: f32, y: f32, id: usize, index: usize, scale: f32) {
        let v = Canvas {
            ui: self.ui,
            s: self.s * scale,
            o: self.pt(x, y),
        };
        if id == 8 {
            let width = if index == 0 { 40. } else { 54. };
            let h = if index == 1 { 33. } else { 46. };
            let tone = [
                0x9c9284, 0xab7747, 0x64666a, 0xb7a987, 0x4c4a4b, 0x9c9b9b, 0xe3b678,
            ][index];
            let c = rgb((tone >> 16) as u8, (tone >> 8) as u8, tone as u8);
            v.boxx(-width * 0.5, -h * 0.5, width, h, 4, INK);
            v.boxx(2. - width * 0.5, 2. - h * 0.5, width - 4., h - 4., 3, c);
            v.boxx(
                3. - width * 0.5,
                3. - h * 0.5,
                width - 6.,
                h - 6.,
                2,
                rgb(37, 36, 35),
            );
            for i in 0..if index == 0 {
                1
            } else if index == 1 {
                2
            } else {
                4
            } {
                let a = if index == 0 {
                    0.
                } else {
                    if i % 2 == 0 {
                        -11.
                    } else {
                        11.
                    }
                };
                let b = if index < 2 {
                    0.
                } else {
                    if i < 2 {
                        -9.5
                    } else {
                        9.5
                    }
                };
                let r = if index == 0 { 14. } else { 9. };
                v.dot(a, b, r, INK);
                v.dot(a, b, r * 0.83, shade(c, 0.42));
                v.dot(a, b, r * 0.46, INK);
            }
            v.material(7, 3. - width * 0.5, 3. - h * 0.5, width - 6., h - 6., c);
            v.boxx(-6., -3., 12., 5., 1, INK);
            v.line(-4., -1., 4., -1., 1.5, c);
            return;
        }
        let c = finish::alloy(index);
        let case = match index {
            1 => rgb(128, 74, 45),
            8 => rgb(98, 97, 96),
            7 => rgb(81, 35, 32),
            10 => rgb(169, 162, 149),
            _ => rgb(49, 49, 51),
        };
        v.boxx(-41., -16., 82., 40., 4, Color32::from_black_alpha(116));
        v.boxx(-14., -22., 28., 6., 3, rgb(83, 83, 82));
        v.boxx(-41., -19., 82., 38., 4, INK);
        v.boxx(-40., -18., 80., 36., 4, case);
        v.boxx(-37., -15., 74., 30., 2, shade(c, 0.7));
        v.boxx(-36., -14., 72., 28., 1, INK);
        if index % 3 == 0 {
            for j in 0..6 {
                v.line(
                    -34.,
                    -12. + j as f32 * 2.,
                    34.,
                    -12. + j as f32 * 2.,
                    0.9,
                    shade(c, 0.32),
                );
            }
        } else {
            v.material(
                1,
                -35.,
                -13.,
                70.,
                15.,
                if index % 3 == 1 { shade(c, 1.3) } else { c },
            );
        }
        for j in [-28., -24., 24., 28.] {
            v.boxx(j, -10., 1.6, 8., 1, rgb(150, 76, 34));
        }
        if scale > 1. {
            v.logo(0., -7., AMPS[index], 7.6, FG);
        } else {
            v.bolt(0., -6., 0.35, c);
        }
        v.boxx(-35., 3., 70., 10., 1, c);
        v.dot(-30., 8., 1.9, rgb(158, 35, 12));
        for n in 0..6 {
            v.dot(-20. + n as f32 * 8.6, 8., 2.8, INK);
        }
        v.dot(30., 8., 1.6, INK);
    }
    pub fn panel(&self, x: f32, y: f32, w: f32, h: f32) {
        self.boxx(x, y, w, h, 8, rgb(57, 61, 68));
        self.boxx(x + 1., y + 1., w - 2., h - 2., 7, PLATE);
        self.line(x + 12., y + 38., x + w - 12., y + 38., 1., LINE);
    }
}
