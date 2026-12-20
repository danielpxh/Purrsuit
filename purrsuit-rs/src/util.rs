//! Core helpers ported from 01_core.js: math, random numbers and colours.

use std::cell::Cell;

pub const T: f64 = 48.0;
pub const TAU: f64 = std::f64::consts::PI * 2.0;
pub const PI: f64 = std::f64::consts::PI;
pub const INK: &str = "#1d1b2e";

pub fn clamp(v: f64, a: f64, b: f64) -> f64 {
    if v < a {
        a
    } else if v > b {
        b
    } else {
        v
    }
}
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
pub fn approach(v: f64, t: f64, s: f64) -> f64 {
    if v < t {
        (v + s).min(t)
    } else {
        (v - s).max(t)
    }
}
pub fn ang_diff(a: f64, b: f64) -> f64 {
    // JS: (b - a) % TAU keeps the sign of the dividend
    let mut d = (b - a) % TAU;
    if d > PI {
        d -= TAU;
    }
    if d < -PI {
        d += TAU;
    }
    d
}
pub fn ease_out_cubic(t: f64) -> f64 {
    1.0 - (1.0 - t).powi(3)
}
pub fn ease_out_back(t: f64) -> f64 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}
pub fn dist(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    (ax - bx).hypot(ay - by)
}
pub fn dist2(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    (ax - bx) * (ax - bx) + (ay - by) * (ay - by)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    Left,
    Right,
    Up,
    Down,
}
pub fn face_from_angle(a: f64) -> Face {
    let c = a.cos();
    let s = a.sin();
    if c.abs() > s.abs() * 0.9 {
        if c > 0.0 {
            Face::Right
        } else {
            Face::Left
        }
    } else if s > 0.0 {
        Face::Down
    } else {
        Face::Up
    }
}

/// Exact port of mulberry32 from the JS build, so seeded cities match the HTML version tile for tile.
#[derive(Clone)]
pub struct Mulberry32 {
    a: u32,
}
impl Mulberry32 {
    pub fn new(seed: u32) -> Self {
        Self { a: seed }
    }
    pub fn next(&mut self) -> f64 {
        self.a = self.a.wrapping_add(0x6D2B79F5);
        let a = self.a;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }
}

// ---- Math.random replacement (not seeded the same as JS; only used where JS used Math.random)
thread_local! {
    static RNG: Cell<u64> = Cell::new(0x9E3779B97F4A7C15);
}
pub fn seed_random(s: u64) {
    RNG.with(|r| r.set(s | 1));
}
/// Math.random()
pub fn rnd() -> f64 {
    RNG.with(|r| {
        // xorshift64*
        let mut x = r.get();
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        r.set(x);
        ((x.wrapping_mul(0x2545F4914F6CDD1D) >> 11) as f64) / ((1u64 << 53) as f64)
    })
}
/// rand(a) / rand(a, b)
pub fn rand(a: f64, b: f64) -> f64 {
    a + rnd() * (b - a)
}
pub fn rand1(a: f64) -> f64 {
    rnd() * a
}
pub fn randi(a: i64, b: i64) -> i64 {
    (a as f64 + rnd() * ((b - a + 1) as f64)).floor() as i64
}
pub fn pick<T: Clone>(a: &[T]) -> T {
    a[(rnd() * a.len() as f64).floor() as usize % a.len()].clone()
}
pub fn shuffle_with<T>(arr: &mut [T], r: &mut dyn FnMut() -> f64) {
    let n = arr.len();
    if n < 2 {
        return;
    }
    for i in (1..n).rev() {
        let j = (r() * (i as f64 + 1.0)).floor() as usize;
        arr.swap(i, j);
    }
}

// ---- colours
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

pub fn parse_color(s: &str) -> Rgba {
    let s = s.trim();
    if let Some(h) = s.strip_prefix('#') {
        let h: String = if h.len() == 3 {
            h.chars().flat_map(|c| [c, c]).collect()
        } else {
            h.to_string()
        };
        let v = u32::from_str_radix(&h[..6.min(h.len())], 16).unwrap_or(0);
        return Rgba {
            r: ((v >> 16) & 255) as f64,
            g: ((v >> 8) & 255) as f64,
            b: (v & 255) as f64,
            a: 1.0,
        };
    }
    let open = s.find('(');
    let close = s.rfind(')');
    if let (Some(o), Some(c)) = (open, close) {
        let name = &s[..o];
        let parts: Vec<f64> = s[o + 1..c]
            .split(',')
            .map(|p| p.trim().trim_end_matches('%').parse::<f64>().unwrap_or(0.0))
            .collect();
        let get = |i: usize, d: f64| parts.get(i).copied().unwrap_or(d);
        if name.starts_with("rgb") {
            return Rgba { r: get(0, 0.0), g: get(1, 0.0), b: get(2, 0.0), a: get(3, 1.0) };
        }
        if name.starts_with("hsl") {
            let (r, g, b) = hsl_to_rgb(get(0, 0.0), get(1, 0.0) / 100.0, get(2, 0.0) / 100.0);
            return Rgba { r, g, b, a: get(3, 1.0) };
        }
    }
    Rgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }
}

pub fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (f64, f64, f64) {
    let h = h.rem_euclid(360.0) / 360.0;
    let f = |n: f64| {
        let k = (n + h * 12.0) % 12.0;
        let a = s * l.min(1.0 - l);
        l - a * (-1.0f64).max((k - 3.0).min(9.0 - k).min(1.0))
    };
    (f(0.0) * 255.0, f(8.0) * 255.0, f(4.0) * 255.0)
}

/// shade() from the JS build: darken (amt < 0) or lighten (amt > 0) a hex colour.
pub fn shade(hex: &str, amt: f64) -> String {
    let c = parse_color(hex);
    let (mut r, mut g, mut b) = (c.r, c.g, c.b);
    if amt < 0.0 {
        r *= 1.0 + amt;
        g *= 1.0 + amt;
        b *= 1.0 + amt;
    } else {
        r += (255.0 - r) * amt;
        g += (255.0 - g) * amt;
        b += (255.0 - b) * amt;
    }
    // JS Math.round rounds .5 up
    let q = |v: f64| (clamp(v, 0.0, 255.0) + 0.5).floor() as u32;
    format!("#{:02x}{:02x}{:02x}", q(r), q(g), q(b))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mulberry_matches_js() {
        // node -e "function m(a){...}; const r=m(11); console.log(r(),r(),r())"
        let mut r = Mulberry32::new(11);
        let v: Vec<f64> = (0..3).map(|_| r.next()).collect();
        assert_eq!(v, vec![0.5115870486479253, 0.5299464082345366, 0.6081185641232878]);
    }
    #[test]
    fn shade_matches_js() {
        assert_eq!(shade("#8cc866", -0.18), "#73a454");
    }
}
