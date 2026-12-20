//! Particles and floating text, ported from 05_fx.js.

use crate::canvas::{Align, Baseline, Canvas, FontId};
use crate::util::*;

#[derive(Clone, Copy, PartialEq)]
pub enum K {
    Dust,
    Spark,
    Puff,
    Smoke,
    Drop,
    Heart,
    Star,
    Conf,
    Feather,
    Mist,
    Ring,
    Paper,
    Coin,
}

pub struct P {
    k: K,
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    m: f64,
    s: f64,
    c: String,
    rot: Option<f64>,
    vr: f64,
    grav: f64,
    floor: Option<f64>,
    l: f64,
}

pub struct Text {
    pub x: f64,
    pub y: f64,
    pub s: String,
    pub col: &'static str,
    pub size: f64,
    pub l: f64,
    pub m: f64,
}

#[derive(Default)]
pub struct Fx {
    p: Vec<P>,
    texts: Vec<Text>,
}

fn mk(k: K, x: f64, y: f64, vx: f64, vy: f64, m: f64, s: f64, c: &str) -> P {
    P { k, x, y, vx, vy, m, s, c: c.to_string(), rot: None, vr: 0.0, grav: 0.0, floor: None, l: 0.0 }
}

impl Fx {
    fn add(&mut self, p: P) {
        if self.p.len() < 1200 {
            self.p.push(p);
        }
    }
    pub fn dust(&mut self, x: f64, y: f64, n: usize) {
        for _ in 0..n {
            self.add(mk(K::Dust, x + rand(-6.0, 6.0), y + rand(-2.0, 2.0), rand(-50.0, 50.0), rand(-35.0, 5.0), rand(0.3, 0.6), rand(3.0, 6.5), "#efe7d6"));
        }
    }
    pub fn spark(&mut self, x: f64, y: f64, c: String) {
        self.add(mk(K::Spark, x, y, rand(-30.0, 30.0), rand(-70.0, -10.0), 0.5, rand(1.5, 3.0), &c));
    }
    pub fn puff(&mut self, x: f64, y: f64, n: usize, c: &str) {
        for _ in 0..n {
            self.add(mk(K::Puff, x + rand(-8.0, 8.0), y + rand(-8.0, 8.0), rand(-40.0, 40.0), rand(-40.0, 10.0), rand(0.4, 0.7), rand(7.0, 13.0), c));
        }
    }
    pub fn smoke(&mut self, x: f64, y: f64, n: usize) {
        for _ in 0..n {
            let a = rand1(TAU);
            let d = rand(0.0, 50.0);
            let c = pick(&["#8a86a0", "#a29eb8", "#6e6a84"]);
            self.add(mk(K::Smoke, x + a.cos() * d, y + a.sin() * d * 0.7, a.cos() * rand(5.0, 25.0), a.sin() * rand(5.0, 20.0) - 6.0, rand(3.0, 4.2), rand(22.0, 38.0), c));
        }
    }
    pub fn sweat(&mut self, x: f64, y: f64) {
        let mut p = mk(K::Drop, x + rand(-8.0, 8.0), y, rand(-30.0, 30.0), rand(-60.0, -30.0), 0.6, 3.0, "#7ac8ff");
        p.grav = 260.0;
        self.add(p);
    }
    pub fn heart(&mut self, x: f64, y: f64) {
        self.add(mk(K::Heart, x, y, rand(-10.0, 10.0), -40.0, 1.3, 7.0, "#ff5a7a"));
    }
    pub fn stars(&mut self, x: f64, y: f64, n: usize) {
        for i in 0..n {
            let a = i as f64 / n as f64 * TAU + rand(-0.2, 0.2);
            let mut p = mk(K::Star, x, y, a.cos() * rand(90.0, 170.0), a.sin() * rand(90.0, 170.0) - 30.0, rand(0.4, 0.7), rand(4.0, 7.0), "#ffd23f");
            p.rot = Some(rand1(TAU));
            p.vr = rand(-8.0, 8.0);
            self.add(p);
        }
    }
    pub fn confetti(&mut self, x: f64, y: f64, n: usize) {
        for _ in 0..n {
            let c = pick(&["#ff4a6a", "#ffd23f", "#2747c9", "#3ad07a", "#ff8a3a", "#b05aff"]);
            let mut p = mk(K::Conf, x, y, rand(-180.0, 180.0), rand(-320.0, -120.0), rand(1.0, 1.8), rand(3.0, 6.0), c);
            p.rot = Some(rand1(TAU));
            p.vr = rand(-12.0, 12.0);
            p.grav = 420.0;
            self.add(p);
        }
    }
    pub fn feather(&mut self, x: f64, y: f64) {
        let mut p = mk(K::Feather, x, y, rand(-20.0, 20.0), rand(-20.0, 0.0), 1.4, 4.0, "#c8cede");
        p.rot = Some(rand1(TAU));
        p.vr = rand(-3.0, 3.0);
        p.grav = 30.0;
        self.add(p);
    }
    pub fn spray(&mut self, x: f64, y: f64, c: &str) {
        self.add(mk(K::Mist, x, y, rand(-15.0, 15.0), rand(-25.0, -5.0), 0.5, rand(2.0, 4.0), c));
    }
    pub fn ring(&mut self, x: f64, y: f64, r: f64, c: &str) {
        self.add(mk(K::Ring, x, y, 0.0, 0.0, 0.45, r, c));
    }
    pub fn paper(&mut self, x: f64, y: f64) {
        for _ in 0..3 {
            let mut p = mk(K::Paper, x, y, rand(-60.0, 60.0), rand(-160.0, -80.0), 1.1, 7.0, "#ffffff");
            p.rot = Some(rand1(TAU));
            p.vr = rand(-6.0, 6.0);
            p.grav = 300.0;
            self.add(p);
        }
    }
    pub fn coins(&mut self, x: f64, y: f64, n: usize) {
        for _ in 0..n {
            let mut p = mk(K::Coin, x, y, rand(-90.0, 90.0), rand(-220.0, -120.0), 0.9, 4.0, "#ffd23f");
            p.grav = 520.0;
            p.floor = Some(y + rand(4.0, 14.0));
            self.add(p);
        }
    }
    pub fn text(&mut self, x: f64, y: f64, s: &str, col: &'static str, size: f64, m: f64) {
        self.texts.push(Text { x, y, s: s.to_string(), col, size, l: 0.0, m });
    }
    pub fn update(&mut self, dt: f64) {
        for p in self.p.iter_mut() {
            p.l += dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += p.grav * dt;
            if let Some(f) = p.floor {
                if p.y > f {
                    p.y = f;
                    p.vy *= -0.35;
                    p.vx *= 0.6;
                }
            }
            match p.k {
                K::Dust | K::Puff => {
                    p.vx *= 0.92;
                    p.vy *= 0.92;
                }
                K::Smoke => {
                    p.vx *= 0.98;
                    p.vy *= 0.98;
                }
                K::Feather => p.vx = (p.l * 5.0).sin() * 30.0,
                _ => {}
            }
            if let Some(r) = &mut p.rot {
                *r += p.vr * dt;
            }
        }
        self.p.retain(|p| p.l < p.m);
        for t in self.texts.iter_mut() {
            t.l += dt;
            t.y -= dt * (40.0 / (1.0 + t.l * 2.0));
        }
        self.texts.retain(|t| t.l < t.m);
    }
    pub fn draw(&self, g: &mut Canvas, smoke_layer: bool) {
        for p in &self.p {
            if (p.k == K::Smoke) != smoke_layer {
                continue;
            }
            let k = p.l / p.m;
            let a = 1.0 - k;
            g.global_alpha(clamp(a, 0.0, 1.0));
            match p.k {
                K::Dust | K::Puff => {
                    g.circ(p.x, p.y, p.s * (0.6 + k * 0.8));
                    g.fill_style(&p.c);
                    g.fill();
                }
                K::Smoke => {
                    g.global_alpha(clamp(((1.0 - k) * 2.2).min(1.0) * 0.85, 0.0, 1.0));
                    g.circ(p.x, p.y, p.s * (0.8 + k * 0.5));
                    g.fill_style(&p.c);
                    g.fill();
                }
                K::Spark | K::Mist => {
                    g.circ(p.x, p.y, p.s);
                    g.fill_style(&p.c);
                    g.fill();
                }
                K::Drop => {
                    g.ell(p.x, p.y, 2.0, 3.0, 0.0);
                    g.fill_style(&p.c);
                    g.fill();
                }
                K::Heart => {
                    g.save();
                    g.translate(p.x, p.y);
                    let s = p.s * (1.0 + (p.l * 10.0).sin() * 0.1);
                    g.begin_path();
                    g.move_to(0.0, s * 0.4);
                    g.bezier_to(-s * 1.2, -s * 0.4, -s * 0.4, -s * 1.2, 0.0, -s * 0.4);
                    g.bezier_to(s * 0.4, -s * 1.2, s * 1.2, -s * 0.4, 0.0, s * 0.4);
                    g.blob(&p.c, 1.4);
                    g.restore();
                }
                K::Star => {
                    g.save();
                    g.translate(p.x, p.y);
                    g.rotate(p.rot.unwrap_or(0.0));
                    g.star5(0.0, 0.0, p.s, p.s * 0.45);
                    g.blob(&p.c, 1.2);
                    g.restore();
                }
                K::Conf => {
                    g.save();
                    g.translate(p.x, p.y);
                    g.rotate(p.rot.unwrap_or(0.0));
                    g.fill_style(&p.c);
                    g.fill_rect(-p.s / 2.0, -p.s / 4.0, p.s, p.s / 2.0);
                    g.restore();
                }
                K::Paper => {
                    g.save();
                    g.translate(p.x, p.y);
                    g.rotate(p.rot.unwrap_or(0.0));
                    g.fill_style("#fff");
                    g.fill_rect(-5.0, -6.0, 10.0, 12.0);
                    g.stroke_style(INK);
                    g.line_width(1.0);
                    g.stroke_rect(-5.0, -6.0, 10.0, 12.0);
                    g.fill_style("#ff4a3a");
                    g.fill_rect(-3.0, -3.0, 6.0, 1.5);
                    g.restore();
                }
                K::Feather => {
                    g.save();
                    g.translate(p.x, p.y);
                    g.rotate(p.rot.unwrap_or(0.0));
                    g.ell(0.0, 0.0, 4.0, 1.5, 0.0);
                    g.fill_style(&p.c);
                    g.fill();
                    g.restore();
                }
                K::Ring => {
                    g.global_alpha(a * 0.9);
                    g.circ(p.x, p.y, p.s * ease_out_cubic(k));
                    g.stroke_style(&p.c);
                    g.line_width(6.0 * a + 1.0);
                    g.stroke();
                }
                K::Coin => {
                    g.circ(p.x, p.y, p.s);
                    g.blob(&p.c, 1.2);
                }
            }
        }
        g.global_alpha(1.0);
    }
    pub fn draw_texts(&self, g: &mut Canvas) {
        for t in &self.texts {
            let k = t.l / t.m;
            let sc = if k < 0.15 { ease_out_back(k / 0.15) } else { 1.0 };
            g.global_alpha(if k > 0.75 { (1.0 - k) / 0.25 } else { 1.0 });
            g.save();
            g.translate(t.x, t.y);
            g.scale(sc, sc);
            g.font(FontId::Lilita, t.size);
            g.text_align(Align::Center);
            g.text_baseline(Baseline::Middle);
            g.outlined_text(&t.s, 0.0, 0.0, t.col, 4.0);
            g.restore();
        }
        g.global_alpha(1.0);
    }
}
