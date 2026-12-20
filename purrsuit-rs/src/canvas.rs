//! A small HTML-canvas-style 2D API on top of tiny-skia.
//!
//! The HTML build draws every model with canvas paths. Keeping the same call shapes here
//! (begin_path / arc / ellipse / fill / stroke / save / restore / transforms / text) lets the
//! art code be ported nearly line for line, so the Rust build looks like the web build.

use crate::util::{parse_color, Rgba, TAU};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use tiny_skia::{
    BlendMode, Color, FillRule, GradientStop, LineCap, LineJoin, Mask, Paint, Path, PathBuilder,
    Pixmap, PixmapPaint, Point, RadialGradient, SpreadMode, Stroke, StrokeDash, Transform,
};

static LILITA: &[u8] = include_bytes!("../assets/fonts/LilitaOne-Regular.ttf");
static NUNITO_B: &[u8] = include_bytes!("../assets/fonts/Nunito-Bold.ttf");
static NUNITO_XB: &[u8] = include_bytes!("../assets/fonts/Nunito-ExtraBold.ttf");

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FontId {
    /// "Lilita One" (headings, HUD numbers)
    Lilita,
    /// Nunito 700 (also used for the 600 weight)
    Nunito,
    /// Nunito 800 (also stands in for "bold sans-serif")
    NunitoX,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Baseline {
    Alphabetic,
    Middle,
}

struct FontData {
    face: ttf_parser::Face<'static>,
    upem: f32,
    ascent: f32,
    descent: f32,
    cache: RefCell<HashMap<char, (Option<Path>, f32)>>,
}

pub struct Fonts {
    fonts: Vec<FontData>,
}

struct OutlineB(PathBuilder);
impl ttf_parser::OutlineBuilder for OutlineB {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, -y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, -y);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.0.quad_to(x1, -y1, x, -y);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.0.cubic_to(x1, -y1, x2, -y2, x, -y);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

impl Fonts {
    pub fn load() -> Rc<Fonts> {
        let mk = |data: &'static [u8]| {
            let face = ttf_parser::Face::parse(data, 0).expect("font parses");
            FontData {
                upem: face.units_per_em() as f32,
                ascent: face.ascender() as f32,
                descent: face.descender() as f32,
                face,
                cache: RefCell::new(HashMap::new()),
            }
        };
        Rc::new(Fonts { fonts: vec![mk(LILITA), mk(NUNITO_B), mk(NUNITO_XB)] })
    }
    fn get(&self, f: FontId) -> &FontData {
        &self.fonts[match f {
            FontId::Lilita => 0,
            FontId::Nunito => 1,
            FontId::NunitoX => 2,
        }]
    }
    fn glyph(&self, f: FontId, ch: char) -> (Option<Path>, f32) {
        let fd = self.get(f);
        if let Some(g) = fd.cache.borrow().get(&ch) {
            return g.clone();
        }
        let gid = fd.face.glyph_index(ch).or_else(|| fd.face.glyph_index('?'));
        let res = match gid {
            Some(id) => {
                let adv = fd.face.glyph_hor_advance(id).unwrap_or(0) as f32;
                let mut b = OutlineB(PathBuilder::new());
                let path = fd.face.outline_glyph(id, &mut b).and_then(|_| b.0.finish());
                (path, adv)
            }
            None => (None, fd.upem * 0.5),
        };
        fd.cache.borrow_mut().insert(ch, res.clone());
        res
    }
    pub fn measure(&self, f: FontId, size: f64, text: &str) -> f64 {
        let fd = self.get(f);
        let k = size as f32 / fd.upem;
        text.chars().map(|c| self.glyph(f, c).1 * k).sum::<f32>() as f64
    }
}

#[derive(Clone, Copy, Debug)]
enum Cmd {
    Move(f32, f32),
    Line(f32, f32),
    Quad(f32, f32, f32, f32),
    Cubic(f32, f32, f32, f32, f32, f32),
    Close,
}

#[derive(Clone)]
struct State {
    m: [f64; 6],
    fill: Rgba,
    stroke: Rgba,
    lw: f64,
    cap: LineCap,
    join: LineJoin,
    alpha: f64,
    font: FontId,
    size: f64,
    align: Align,
    baseline: Baseline,
    clip: Option<Rc<Mask>>,
    dash: Option<(Vec<f32>, f32)>,
    blend: BlendMode,
}

pub struct Canvas {
    pub pix: Pixmap,
    st: State,
    stack: Vec<State>,
    path: Vec<Cmd>,
    has_cur: bool,
    start: (f32, f32),
    pub fonts: Rc<Fonts>,
    color_cache: HashMap<String, Rgba>,
}

fn mul(a: &[f64; 6], b: &[f64; 6]) -> [f64; 6] {
    // canvas matrix [a b c d e f]: x' = a x + c y + e, y' = b x + d y + f; result = a * b
    [
        a[0] * b[0] + a[2] * b[1],
        a[1] * b[0] + a[3] * b[1],
        a[0] * b[2] + a[2] * b[3],
        a[1] * b[2] + a[3] * b[3],
        a[0] * b[4] + a[2] * b[5] + a[4],
        a[1] * b[4] + a[3] * b[5] + a[5],
    ]
}

impl Canvas {
    pub fn new(w: u32, h: u32, fonts: Rc<Fonts>) -> Canvas {
        Canvas {
            pix: Pixmap::new(w.max(1), h.max(1)).unwrap(),
            st: State {
                m: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
                fill: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 },
                stroke: Rgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 },
                lw: 1.0,
                cap: LineCap::Butt,
                join: LineJoin::Miter,
                alpha: 1.0,
                font: FontId::Lilita,
                size: 16.0,
                align: Align::Left,
                baseline: Baseline::Alphabetic,
                clip: None,
                dash: None,
                blend: BlendMode::SourceOver,
            },
            stack: Vec::new(),
            path: Vec::new(),
            has_cur: false,
            start: (0.0, 0.0),
            fonts,
            color_cache: HashMap::new(),
        }
    }
    pub fn width(&self) -> u32 {
        self.pix.width()
    }
    pub fn height(&self) -> u32 {
        self.pix.height()
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        if w.max(1) != self.pix.width() || h.max(1) != self.pix.height() {
            self.pix = Pixmap::new(w.max(1), h.max(1)).unwrap();
            self.st.clip = None;
            for s in &mut self.stack {
                s.clip = None;
            }
        }
    }
    pub fn clear(&mut self) {
        self.pix.fill(Color::TRANSPARENT);
    }
    pub fn clear_color(&mut self, c: &str) {
        let c = self.col(c);
        self.pix.fill(Color::from_rgba8(c.r as u8, c.g as u8, c.b as u8, (c.a * 255.0) as u8));
    }

    fn col(&mut self, s: &str) -> Rgba {
        if let Some(c) = self.color_cache.get(s) {
            return *c;
        }
        let c = parse_color(s);
        if self.color_cache.len() < 4096 {
            self.color_cache.insert(s.to_string(), c);
        }
        c
    }

    // ---- state
    pub fn save(&mut self) {
        self.stack.push(self.st.clone());
    }
    pub fn restore(&mut self) {
        if let Some(s) = self.stack.pop() {
            self.st = s;
        }
    }
    pub fn set_transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        self.st.m = [a, b, c, d, e, f];
    }
    pub fn translate(&mut self, x: f64, y: f64) {
        self.st.m = mul(&self.st.m, &[1.0, 0.0, 0.0, 1.0, x, y]);
    }
    pub fn scale(&mut self, x: f64, y: f64) {
        self.st.m = mul(&self.st.m, &[x, 0.0, 0.0, y, 0.0, 0.0]);
    }
    pub fn rotate(&mut self, a: f64) {
        let (s, c) = a.sin_cos();
        self.st.m = mul(&self.st.m, &[c, s, -s, c, 0.0, 0.0]);
    }
    fn ts(&self) -> Transform {
        let m = self.st.m;
        Transform::from_row(m[0] as f32, m[1] as f32, m[2] as f32, m[3] as f32, m[4] as f32, m[5] as f32)
    }
    pub fn fill_style(&mut self, c: &str) {
        self.st.fill = self.col(c);
    }
    pub fn fill_rgba(&mut self, c: Rgba) {
        self.st.fill = c;
    }
    pub fn stroke_style(&mut self, c: &str) {
        self.st.stroke = self.col(c);
    }
    pub fn line_width(&mut self, w: f64) {
        self.st.lw = w;
    }
    pub fn line_cap_round(&mut self) {
        self.st.cap = LineCap::Round;
    }
    pub fn line_cap_butt(&mut self) {
        self.st.cap = LineCap::Butt;
    }
    pub fn line_join_round(&mut self) {
        self.st.join = LineJoin::Round;
    }
    pub fn global_alpha(&mut self, a: f64) {
        self.st.alpha = a;
    }
    pub fn alpha(&self) -> f64 {
        self.st.alpha
    }
    pub fn font(&mut self, f: FontId, size: f64) {
        self.st.font = f;
        self.st.size = size;
    }
    pub fn text_align(&mut self, a: Align) {
        self.st.align = a;
    }
    pub fn text_baseline(&mut self, b: Baseline) {
        self.st.baseline = b;
    }
    pub fn set_line_dash(&mut self, d: &[f64], offset: f64) {
        self.st.dash = if d.is_empty() { None } else { Some((d.iter().map(|v| *v as f32).collect(), offset as f32)) };
    }
    pub fn blend_destination_out(&mut self, on: bool) {
        self.st.blend = if on { BlendMode::DestinationOut } else { BlendMode::SourceOver };
    }

    // ---- path building (user space; the transform at fill/stroke time is applied, like canvas when it doesn't change mid-path)
    pub fn begin_path(&mut self) {
        self.path.clear();
        self.has_cur = false;
    }
    pub fn move_to(&mut self, x: f64, y: f64) {
        self.path.push(Cmd::Move(x as f32, y as f32));
        self.has_cur = true;
        self.start = (x as f32, y as f32);
    }
    pub fn line_to(&mut self, x: f64, y: f64) {
        if !self.has_cur {
            self.move_to(x, y);
            return;
        }
        self.path.push(Cmd::Line(x as f32, y as f32));
    }
    pub fn quad_to(&mut self, cx: f64, cy: f64, x: f64, y: f64) {
        if !self.has_cur {
            self.move_to(cx, cy);
        }
        self.path.push(Cmd::Quad(cx as f32, cy as f32, x as f32, y as f32));
    }
    pub fn bezier_to(&mut self, c1x: f64, c1y: f64, c2x: f64, c2y: f64, x: f64, y: f64) {
        if !self.has_cur {
            self.move_to(c1x, c1y);
        }
        self.path.push(Cmd::Cubic(c1x as f32, c1y as f32, c2x as f32, c2y as f32, x as f32, y as f32));
    }
    pub fn close_path(&mut self) {
        if self.has_cur {
            self.path.push(Cmd::Close);
        }
    }
    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.move_to(x, y);
        self.line_to(x + w, y);
        self.line_to(x + w, y + h);
        self.line_to(x, y + h);
        self.close_path();
    }
    fn arc_gen(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, rot: f64, a0: f64, sweep: f64) {
        let (sr, cr) = rot.sin_cos();
        let map = |x: f64, y: f64| (cx + rx * x * cr - ry * y * sr, cy + rx * x * sr + ry * y * cr);
        let (sx, sy) = map(a0.cos(), a0.sin());
        if self.has_cur {
            self.line_to(sx, sy);
        } else {
            self.move_to(sx, sy);
        }
        if sweep.abs() < 1e-9 {
            return;
        }
        let n = (sweep.abs() / (std::f64::consts::FRAC_PI_2)).ceil().max(1.0) as usize;
        let d = sweep / n as f64;
        let k = 4.0 / 3.0 * (d / 4.0).tan();
        let mut t0 = a0;
        for _ in 0..n {
            let t1 = t0 + d;
            let (s0, c0) = t0.sin_cos();
            let (s1, c1) = t1.sin_cos();
            let p1 = map(c0 - k * s0, s0 + k * c0);
            let p2 = map(c1 + k * s1, s1 - k * c1);
            let p3 = map(c1, s1);
            self.path.push(Cmd::Cubic(p1.0 as f32, p1.1 as f32, p2.0 as f32, p2.1 as f32, p3.0 as f32, p3.1 as f32));
            t0 = t1;
        }
    }
    fn sweep_of(a0: f64, a1: f64) -> f64 {
        let s = a1 - a0;
        if s >= TAU {
            TAU
        } else {
            s.rem_euclid(TAU)
        }
    }
    pub fn arc(&mut self, x: f64, y: f64, r: f64, a0: f64, a1: f64) {
        self.arc_gen(x, y, r, r, 0.0, a0, Self::sweep_of(a0, a1));
    }
    pub fn ellipse(&mut self, x: f64, y: f64, rx: f64, ry: f64, rot: f64, a0: f64, a1: f64) {
        self.arc_gen(x, y, rx, ry, rot, a0, Self::sweep_of(a0, a1));
    }
    pub fn round_rect(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64) {
        let (mut x, mut y, mut w, mut h) = (x, y, w, h);
        if w < 0.0 {
            x += w;
            w = -w;
        }
        if h < 0.0 {
            y += h;
            h = -h;
        }
        let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
        self.has_cur = false;
        self.move_to(x + r, y);
        self.line_to(x + w - r, y);
        self.arc_gen(x + w - r, y + r, r, r, 0.0, -std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
        self.line_to(x + w, y + h - r);
        self.arc_gen(x + w - r, y + h - r, r, r, 0.0, 0.0, std::f64::consts::FRAC_PI_2);
        self.line_to(x + r, y + h);
        self.arc_gen(x + r, y + h - r, r, r, 0.0, std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
        self.line_to(x, y + r);
        self.arc_gen(x + r, y + r, r, r, 0.0, std::f64::consts::PI, std::f64::consts::FRAC_PI_2);
        self.close_path();
        self.has_cur = false;
    }

    fn build(cmds: &[Cmd]) -> Option<Path> {
        let mut pb = PathBuilder::new();
        for c in cmds {
            match *c {
                Cmd::Move(x, y) => pb.move_to(x, y),
                Cmd::Line(x, y) => pb.line_to(x, y),
                Cmd::Quad(a, b, x, y) => pb.quad_to(a, b, x, y),
                Cmd::Cubic(a, b, c2, d, x, y) => pb.cubic_to(a, b, c2, d, x, y),
                Cmd::Close => pb.close(),
            }
        }
        pb.finish()
    }
    fn paint(&self, c: Rgba) -> Paint<'static> {
        let mut p = Paint::default();
        let a = (c.a * self.st.alpha).clamp(0.0, 1.0);
        p.set_color(Color::from_rgba((c.r / 255.0) as f32, (c.g / 255.0) as f32, (c.b / 255.0) as f32, a as f32).unwrap_or(Color::BLACK));
        p.anti_alias = true;
        p.blend_mode = self.st.blend;
        p
    }
    fn stroke_def(&self) -> Stroke {
        let mut s = Stroke { width: self.st.lw as f32, line_cap: self.st.cap, line_join: self.st.join, ..Default::default() };
        if let Some((d, o)) = &self.st.dash {
            s.dash = StrokeDash::new(d.clone(), *o);
        }
        s
    }
    pub fn fill(&mut self) {
        if self.st.alpha <= 0.0 {
            return;
        }
        if let Some(p) = Self::build(&self.path) {
            let paint = self.paint(self.st.fill);
            let ts = self.ts();
            self.pix.fill_path(&p, &paint, FillRule::Winding, ts, self.st.clip.as_deref());
        }
    }
    pub fn stroke(&mut self) {
        if self.st.alpha <= 0.0 || self.st.lw <= 0.0 {
            return;
        }
        if let Some(p) = Self::build(&self.path) {
            let paint = self.paint(self.st.stroke);
            let ts = self.ts();
            let s = self.stroke_def();
            self.pix.stroke_path(&p, &paint, &s, ts, self.st.clip.as_deref());
        }
    }
    pub fn clip(&mut self) {
        let Some(p) = Self::build(&self.path) else { return };
        let ts = self.ts();
        let (w, h) = (self.pix.width(), self.pix.height());
        let mask = match &self.st.clip {
            Some(m) => {
                let mut m2: Mask = (**m).clone();
                m2.intersect_path(&p, FillRule::Winding, true, ts);
                m2
            }
            None => {
                let mut m = Mask::new(w, h).unwrap();
                m.fill_path(&p, FillRule::Winding, true, ts);
                m
            }
        };
        self.st.clip = Some(Rc::new(mask));
    }
    pub fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let saved = std::mem::take(&mut self.path);
        let hc = self.has_cur;
        self.path.clear();
        self.has_cur = false;
        self.rect(x, y, w, h);
        self.fill();
        self.path = saved;
        self.has_cur = hc;
    }
    pub fn stroke_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let saved = std::mem::take(&mut self.path);
        let hc = self.has_cur;
        self.path.clear();
        self.has_cur = false;
        self.rect(x, y, w, h);
        self.stroke();
        self.path = saved;
        self.has_cur = hc;
    }
    /// Fill a rectangle with a radial gradient (inner radius r0 handled by remapping the stops).
    pub fn fill_rect_radial(&mut self, x: f64, y: f64, w: f64, h: f64, cx: f64, cy: f64, r0: f64, r1: f64, stops: &[(f64, &str)]) {
        let base = if r1 > 0.0 { r0 / r1 } else { 0.0 };
        let gs: Vec<GradientStop> = stops
            .iter()
            .map(|(t, c)| {
                let c = parse_color(c);
                let a = c.a * self.st.alpha;
                GradientStop::new(
                    (base + t * (1.0 - base)) as f32,
                    Color::from_rgba((c.r / 255.0) as f32, (c.g / 255.0) as f32, (c.b / 255.0) as f32, a as f32).unwrap(),
                )
            })
            .collect();
        let shader = RadialGradient::new(Point::from_xy(cx as f32, cy as f32), Point::from_xy(cx as f32, cy as f32), r1 as f32, gs, SpreadMode::Pad, Transform::identity());
        let Some(shader) = shader else { return };
        let mut p = Paint::default();
        p.shader = shader;
        p.anti_alias = true;
        p.blend_mode = self.st.blend;
        let mut pb = PathBuilder::new();
        if let Some(r) = tiny_skia::Rect::from_xywh(x as f32, y as f32, w as f32, h as f32) {
            pb.push_rect(r);
        }
        if let Some(path) = pb.finish() {
            let ts = self.ts();
            self.pix.fill_path(&path, &p, FillRule::Winding, ts, self.st.clip.as_deref());
        }
    }
    /// fillRect with a linear gradient from (x0,y0) to (x1,y1), in user space
    #[allow(clippy::too_many_arguments)]
    pub fn fill_rect_linear(&mut self, x: f64, y: f64, w: f64, h: f64, x0: f64, y0: f64, x1: f64, y1: f64, stops: &[(f64, &str)]) {
        let gs: Vec<GradientStop> = stops
            .iter()
            .map(|(t, c)| {
                let c = parse_color(c);
                let a = c.a * self.st.alpha;
                GradientStop::new(*t as f32, Color::from_rgba((c.r / 255.0) as f32, (c.g / 255.0) as f32, (c.b / 255.0) as f32, a as f32).unwrap())
            })
            .collect();
        let Some(shader) = tiny_skia::LinearGradient::new(Point::from_xy(x0 as f32, y0 as f32), Point::from_xy(x1 as f32, y1 as f32), gs, SpreadMode::Pad, Transform::identity()) else { return };
        let mut p = Paint::default();
        p.shader = shader;
        p.anti_alias = true;
        p.blend_mode = self.st.blend;
        if let Some(r) = tiny_skia::Rect::from_xywh(x as f32, y as f32, w as f32, h as f32) {
            let path = PathBuilder::from_rect(r);
            let ts = self.ts();
            self.pix.fill_path(&path, &p, FillRule::Winding, ts, self.st.clip.as_deref());
        }
    }
    pub fn draw_image(&mut self, src: &Pixmap, dx: f64, dy: f64, dw: f64, dh: f64) {
        let sx = dw / src.width() as f64;
        let sy = dh / src.height() as f64;
        let m = mul(&self.st.m, &[sx, 0.0, 0.0, sy, dx, dy]);
        let ts = Transform::from_row(m[0] as f32, m[1] as f32, m[2] as f32, m[3] as f32, m[4] as f32, m[5] as f32);
        let pp = PixmapPaint { opacity: self.st.alpha as f32, blend_mode: self.st.blend, quality: tiny_skia::FilterQuality::Bilinear };
        self.pix.draw_pixmap(0, 0, src.as_ref(), &pp, ts, self.st.clip.as_deref());
    }

    // ---- text
    pub fn measure_text(&self, s: &str) -> f64 {
        self.fonts.measure(self.st.font, self.st.size, s)
    }
    fn text_paths(&self, s: &str, x: f64, y: f64) -> Vec<Path> {
        let f = self.st.font;
        let size = self.st.size;
        let fd = self.fonts.get(f);
        let k = size as f32 / fd.upem;
        let w = self.fonts.measure(f, size, s);
        let x0 = match self.st.align {
            Align::Left => x,
            Align::Center => x - w / 2.0,
            Align::Right => x - w,
        };
        let yb = match self.st.baseline {
            Baseline::Alphabetic => y,
            Baseline::Middle => y + ((fd.ascent + fd.descent) * k) as f64 / 2.0,
        };
        let mut out = Vec::new();
        let mut pen = x0 as f32;
        for ch in s.chars() {
            let (p, adv) = self.fonts.glyph(f, ch);
            if let Some(p) = p {
                if let Some(tp) = p.transform(Transform::from_row(k, 0.0, 0.0, k, pen, yb as f32)) {
                    out.push(tp);
                }
            }
            pen += adv * k;
        }
        out
    }
    pub fn fill_text(&mut self, s: &str, x: f64, y: f64) {
        if self.st.alpha <= 0.0 {
            return;
        }
        let paint = self.paint(self.st.fill);
        let ts = self.ts();
        for p in self.text_paths(s, x, y) {
            self.pix.fill_path(&p, &paint, FillRule::Winding, ts, self.st.clip.as_deref());
        }
    }
    pub fn stroke_text(&mut self, s: &str, x: f64, y: f64) {
        if self.st.alpha <= 0.0 {
            return;
        }
        let paint = self.paint(self.st.stroke);
        let ts = self.ts();
        let mut st = self.stroke_def();
        st.line_join = self.st.join;
        for p in self.text_paths(s, x, y) {
            self.pix.stroke_path(&p, &paint, &st, ts, self.st.clip.as_deref());
        }
    }
}

// ---- helpers from 03_art.js (rr, blob, circ, ell, limb, star)
impl Canvas {
    pub fn rr(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64) {
        self.begin_path();
        self.round_rect(x, y, w, h, r);
    }
    /// fill with `fill`, then stroke in ink if lw > 0
    pub fn blob(&mut self, fill: &str, lw: f64) {
        self.fill_style(fill);
        self.fill();
        if lw > 0.0 {
            self.line_width(lw);
            self.stroke_style(crate::util::INK);
            self.stroke();
        }
    }
    pub fn circ(&mut self, x: f64, y: f64, r: f64) {
        self.begin_path();
        self.arc(x, y, r, 0.0, TAU);
    }
    pub fn ell(&mut self, x: f64, y: f64, rx: f64, ry: f64, rot: f64) {
        self.begin_path();
        self.ellipse(x, y, rx.max(0.1), ry.max(0.1), rot, 0.0, TAU);
    }
    pub fn limb(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, w: f64, col: &str) {
        self.line_cap_round();
        self.stroke_style(crate::util::INK);
        self.line_width(w + 3.0);
        self.begin_path();
        self.move_to(x1, y1);
        self.line_to(x2, y2);
        self.stroke();
        self.stroke_style(col);
        self.line_width(w);
        self.begin_path();
        self.move_to(x1, y1);
        self.line_to(x2, y2);
        self.stroke();
    }
    pub fn star(&mut self, x: f64, y: f64, r1: f64, r2: f64, n: usize, rot: f64) {
        self.begin_path();
        for i in 0..n * 2 {
            let a = rot + i as f64 * std::f64::consts::PI / n as f64;
            let r = if i % 2 == 1 { r2 } else { r1 };
            self.line_to(x + a.cos() * r, y + a.sin() * r);
        }
        self.close_path();
    }
    pub fn star5(&mut self, x: f64, y: f64, r1: f64, r2: f64) {
        self.star(x, y, r1, r2, 5, -std::f64::consts::FRAC_PI_2);
    }
    /// Draws text with an ink outline, the most common pattern in the HUD.
    pub fn outlined_text(&mut self, s: &str, x: f64, y: f64, fill: &str, lw: f64) {
        self.line_width(lw);
        self.stroke_style(crate::util::INK);
        self.line_join_round();
        self.stroke_text(s, x, y);
        self.fill_style(fill);
        self.fill_text(s, x, y);
    }
}
