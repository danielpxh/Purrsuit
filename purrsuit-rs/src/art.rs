//! Every model is drawn in code, ported from 03_art.js.

use crate::canvas::{Align, Baseline, Canvas, FontId};
use crate::entities::{Cat, Human, Pigeon};
use crate::util::*;
use crate::world::{tl::*, Building, Prop, World};

pub const FH: f64 = 58.0; // facade height in px

// ---------- world cache ----------
pub fn render_world_cache(c: &mut Canvas, w: &World) {
    let mut r = Mulberry32::new(4242);
    let grass = w.theme.grass;
    for y in 0..w.h {
        for x in 0..w.w {
            draw_tile(c, w, x, y, &mut r, grass);
        }
    }
    c.fill_style("rgba(25,20,50,0.22)");
    for b in &w.buildings {
        let x1 = (b.x + b.w) as f64 * T;
        let y0 = b.y as f64 * T;
        let y1 = (b.y + b.h) as f64 * T;
        c.begin_path();
        c.move_to(x1, y0 + 6.0);
        c.line_to(x1 + 16.0, y0 + 22.0);
        c.line_to(x1 + 16.0, y1 + 10.0);
        c.line_to(x1 - 4.0, y1 + 10.0);
        c.line_to(x1 - 4.0, y1);
        c.line_to(x1, y1);
        c.close_path();
        c.fill();
        c.fill_rect(b.x as f64 * T + 6.0, y1, b.w as f64 * T - 6.0, 8.0);
    }
    for p in &w.props {
        if p.tall {
            draw_prop_shadow(c, p);
        }
    }
    for b in &w.buildings {
        draw_building(c, b);
    }
    let mut sorted: Vec<&Prop> = w.props.iter().filter(|p| !p.tall).collect();
    sorted.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap());
    for p in sorted {
        draw_prop(c, p, &mut r);
    }
}

fn draw_tile(g: &mut Canvas, w: &World, x: i32, y: i32, r: &mut Mulberry32, grass: &str) {
    let t = w.tile(x, y);
    let px = x as f64 * T;
    let py = y as f64 * T;
    let spk = |g: &mut Canvas, r: &mut Mulberry32, col: &str, n: usize, sz: f64| {
        g.fill_style(col);
        for _ in 0..n {
            let a = r.next();
            let b = r.next();
            g.fill_rect(px + a * T, py + b * T, sz, sz);
        }
    };
    let roadish = |tt: u8| tt == ROAD || tt == CROSS || tt == ISECT;
    match t {
        WALL => {
            g.fill_style("#3c6a3e");
            g.fill_rect(px, py, T, T);
            for _ in 0..5 {
                let (a, b, c) = (r.next(), r.next(), r.next());
                g.circ(px + a * T, py + b * T, 8.0 + c * 8.0);
                g.fill_style(if r.next() < 0.5 { "#4b7d48" } else { "#335c35" });
                g.fill();
            }
            spk(g, r, "#6ea05f", 6, 3.0);
        }
        SIDE => {
            g.fill_style("#ddd6c8");
            g.fill_rect(px, py, T, T);
            g.fill_style("#cbc3b3");
            g.fill_rect(px, py + T / 2.0 - 1.0, T, 2.0);
            g.fill_rect(px + T / 2.0 - 1.0, py, 2.0, T);
            g.fill_rect(px, py, T, 1.0);
            g.fill_rect(px, py, 1.0, T);
            spk(g, r, "#c4bcac", 6, 2.0);
            if r.next() < 0.08 {
                g.stroke_style("#bdb5a4");
                g.line_width(1.0);
                g.begin_path();
                g.move_to(px + 6.0, py + 10.0);
                g.line_to(px + 16.0, py + 18.0);
                g.line_to(px + 14.0, py + 26.0);
                g.stroke();
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nt = w.tile(x + dx, y + dy);
                if roadish(nt) {
                    g.fill_style("#a79f90");
                    if dx == 1 {
                        g.fill_rect(px + T - 4.0, py, 4.0, T);
                    }
                    if dx == -1 {
                        g.fill_rect(px, py, 4.0, T);
                    }
                    if dy == 1 {
                        g.fill_rect(px, py + T - 4.0, T, 4.0);
                    }
                    if dy == -1 {
                        g.fill_rect(px, py, T, 4.0);
                    }
                }
                if nt == WATER {
                    g.fill_style("#8a7a66");
                    if dy == 1 {
                        g.fill_rect(px, py + T - 5.0, T, 5.0);
                    }
                    if dx == 1 {
                        g.fill_rect(px + T - 5.0, py, 5.0, T);
                    }
                    if dx == -1 {
                        g.fill_rect(px, py, 5.0, T);
                    }
                }
            }
        }
        ROAD | ISECT | CROSS => {
            g.fill_style("#555a65");
            g.fill_rect(px, py, T, T);
            spk(g, r, "#5f6470", 14, 2.0);
            spk(g, r, "#4b4f59", 10, 2.0);
            let is_v = w.vroads.iter().any(|&c| x == c || x == c + 1);
            let is_h = w.hroads.iter().any(|&c| y == c || y == c + 1);
            if t == ROAD && is_v && !is_h {
                if w.vroads.contains(&x) && y % 2 == 0 {
                    g.fill_style("#f2c94c");
                    g.fill_rect(px + T - 2.0, py + 8.0, 4.0, 30.0);
                }
                g.fill_style("rgba(235,235,235,0.7)");
                if w.vroads.contains(&x) {
                    g.fill_rect(px + 4.0, py, 2.0, T);
                } else {
                    g.fill_rect(px + T - 6.0, py, 2.0, T);
                }
            }
            if t == ROAD && is_h && !is_v {
                if w.hroads.contains(&y) && x % 2 == 0 {
                    g.fill_style("#f2c94c");
                    g.fill_rect(px + 8.0, py + T - 2.0, 30.0, 4.0);
                }
                g.fill_style("rgba(235,235,235,0.7)");
                if w.hroads.contains(&y) {
                    g.fill_rect(px, py + 4.0, T, 2.0);
                } else {
                    g.fill_rect(px, py + T - 6.0, T, 2.0);
                }
            }
            if t == CROSS {
                g.fill_style("#f4f1e8");
                let o = w.cross[w.idx(x, y)];
                for i in 0..4 {
                    let i = i as f64;
                    if o == 1 {
                        g.fill_rect(px + 3.0 + i * 12.0, py + 5.0, 7.0, T - 10.0);
                    } else {
                        g.fill_rect(px + 5.0, py + 3.0 + i * 12.0, T - 10.0, 7.0);
                    }
                }
            }
            if t == ISECT && r.next() < 0.12 {
                g.circ(px + 24.0, py + 24.0, 9.0);
                g.fill_style("#4a4e57");
                g.fill();
                g.stroke_style("#3d4049");
                g.line_width(2.0);
                g.stroke();
            }
        }
        GRASS => {
            g.fill_style(grass);
            g.fill_rect(px, py, T, T);
            g.stroke_style(&shade(grass, -0.18));
            g.line_width(1.5);
            for _ in 0..7 {
                let bx = px + r.next() * T;
                let by = py + r.next() * T;
                g.begin_path();
                g.move_to(bx - 2.0, by);
                g.line_to(bx, by - 4.0);
                g.line_to(bx + 2.0, by);
                g.stroke();
            }
            if r.next() < 0.25 {
                let fc = pick(&["#fff4b0", "#ffb3c7", "#ffffff", "#c6b3ff"]);
                for _ in 0..3 {
                    let (a, b) = (r.next(), r.next());
                    g.circ(px + a * T, py + b * T, 2.0);
                    g.fill_style(fc);
                    g.fill();
                }
            }
        }
        PATH => {
            g.fill_style("#e6d2a3");
            g.fill_rect(px, py, T, T);
            spk(g, r, "#d4bf8d", 18, 2.0);
            spk(g, r, "#f2e2bb", 8, 2.0);
        }
        PLAZA => {
            g.fill_style("#e7d4b8");
            g.fill_rect(px, py, T, T);
            let odd = (x + y) % 2 == 1;
            g.fill_style(if odd { "#dcc5a3" } else { "#ead9bf" });
            g.fill_rect(px + 2.0, py + 2.0, T / 2.0 - 3.0, T / 2.0 - 3.0);
            g.fill_rect(px + T / 2.0 + 1.0, py + T / 2.0 + 1.0, T / 2.0 - 3.0, T / 2.0 - 3.0);
            g.fill_style(if odd { "#ead9bf" } else { "#dcc5a3" });
            g.fill_rect(px + T / 2.0 + 1.0, py + 2.0, T / 2.0 - 3.0, T / 2.0 - 3.0);
            g.fill_rect(px + 2.0, py + T / 2.0 + 1.0, T / 2.0 - 3.0, T / 2.0 - 3.0);
        }
        ALLEY => {
            g.fill_style("#7e7874");
            g.fill_rect(px, py, T, T);
            for j in 0..4 {
                for i in 0..4 {
                    g.rr(px + i as f64 * 12.0 + (j % 2) as f64 * 6.0 - 3.0, py + j as f64 * 12.0 + 1.0, 10.0, 10.0, 3.0);
                    g.fill_style(if r.next() < 0.5 { "#8b8580" } else { "#857f7a" });
                    g.fill();
                }
            }
        }
        PIER => {
            g.fill_style("#b5804e");
            g.fill_rect(px, py, T, T);
            g.fill_style("#946237");
            for i in 0..4 {
                g.fill_rect(px + i as f64 * 12.0, py, 1.5, T);
            }
            g.fill_style("#6b4526");
            for i in 0..4 {
                g.fill_rect(px + i as f64 * 12.0 + 4.0, py + 6.0, 2.0, 2.0);
                g.fill_rect(px + i as f64 * 12.0 + 4.0, py + T - 8.0, 2.0, 2.0);
            }
            spk(g, r, "#c4925f", 5, 2.0);
        }
        LOT => {
            g.fill_style("#5d626c");
            g.fill_rect(px, py, T, T);
            spk(g, r, "#676c77", 10, 2.0);
            let above = w.tile(x, y - 1);
            let below = w.tile(x, y + 1);
            let bay = w.props.iter().any(|p| p.t == "parked" && p.tx == x && (p.ty == y || p.ty + 1 == y))
                || (above != LOT || below != LOT) && (w.tile(x, y - 2) != LOT || w.tile(x, y + 2) != LOT);
            if bay {
                g.fill_style("#e8e8e8");
                g.fill_rect(px, py + 2.0, 2.0, T - 4.0);
            }
        }
        WATER => {
            g.fill_style("#3f8fc8");
            g.fill_rect(px, py, T, T);
            g.stroke_style("#69b2e2");
            g.line_width(2.0);
            for _ in 0..2 {
                let wx = px + r.next() * 34.0 + 4.0;
                let wy = py + r.next() * 38.0 + 6.0;
                g.begin_path();
                g.arc(wx, wy, 5.0, PI * 1.1, PI * 1.9);
                g.stroke();
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nt = w.tile(x + dx, y + dy);
                if nt != WATER && nt != WALL {
                    g.fill_style("rgba(255,255,255,0.45)");
                    if dx == 1 {
                        g.fill_rect(px + T - 4.0, py, 4.0, T);
                    }
                    if dx == -1 {
                        g.fill_rect(px, py, 4.0, T);
                    }
                    if dy == 1 {
                        g.fill_rect(px, py + T - 4.0, T, 4.0);
                    }
                    if dy == -1 {
                        g.fill_rect(px, py, T, 4.0);
                    }
                }
            }
        }
        BLDG => {
            g.fill_style("#333");
            g.fill_rect(px, py, T, T);
        }
        _ => {}
    }
}

pub fn draw_building(g: &mut Canvas, b: &Building) {
    let mut r = Mulberry32::new(b.seed);
    let (x0, y0, wd, hd) = (b.x as f64 * T, b.y as f64 * T, b.w as f64 * T, b.h as f64 * T);
    let fy = y0 + hd - FH;
    let look = if b.kind == "shop" || b.kind == "fish" { shop_look(b.sign.as_deref().unwrap_or("")) } else { None };
    let wall: &str = match b.kind {
        "tower" => "#8ea3b8",
        "bank" => "#e9e2cf",
        "jewel" => "#5b3a7a",
        "fish" => "#3f9a9a",
        _ => look.as_ref().map_or(b.color, |l| l.wall),
    };
    g.line_join_round();
    if b.kind == "home" {
        g.rr(x0 + 1.0, y0 + 1.0, wd - 2.0, hd - FH - 1.0, 4.0);
        g.blob(b.roof, 2.0);
        let mid = y0 + (hd - FH) / 2.0;
        g.fill_style(&shade(b.roof, 0.15));
        g.fill_rect(x0 + 3.0, y0 + 3.0, wd - 6.0, mid - y0 - 3.0);
        g.stroke_style(&shade(b.roof, -0.25));
        g.line_width(1.0);
        let mut yy = y0 + 9.0;
        while yy < y0 + hd - FH - 2.0 {
            g.begin_path();
            g.move_to(x0 + 4.0, yy);
            g.line_to(x0 + wd - 4.0, yy);
            g.stroke();
            let mut xx = x0 + 6.0 + ((yy / 8.0) % 2.0) * 6.0;
            while xx < x0 + wd - 4.0 {
                g.begin_path();
                g.move_to(xx, yy);
                g.line_to(xx, yy - 8.0);
                g.stroke();
                xx += 12.0;
            }
            yy += 8.0;
        }
        g.stroke_style(&shade(b.roof, -0.4));
        g.line_width(3.0);
        g.begin_path();
        g.move_to(x0 + 4.0, mid);
        g.line_to(x0 + wd - 4.0, mid);
        g.stroke();
        let cx = x0 + 10.0 + r.next() * (wd - 30.0);
        g.rr(cx, y0 + 10.0, 12.0, 14.0, 2.0);
        g.blob("#9a5a48", 1.5);
        g.fill_style("#3a2a2a");
        g.fill_rect(cx + 2.0, y0 + 12.0, 8.0, 4.0);
    } else {
        let roof_col = match b.kind {
            "tower" => "#6c7380",
            "bank" => "#d8cfb8",
            "jewel" => "#463058",
            _ => look.as_ref().map_or("#b9b3aa", |l| l.roof),
        };
        g.rr(x0 + 1.0, y0 + 1.0, wd - 2.0, hd - FH - 1.0, 3.0);
        g.blob(&shade(wall, -0.2), 2.0);
        g.rr(x0 + 6.0, y0 + 6.0, wd - 12.0, hd - FH - 10.0, 2.0);
        g.fill_style(roof_col);
        g.fill();
        g.fill_style(&shade(roof_col, -0.08));
        for _ in 0..30 {
            let (a, c) = (r.next(), r.next());
            g.fill_rect(x0 + 8.0 + a * (wd - 16.0), y0 + 8.0 + c * (hd - FH - 16.0), 2.0, 2.0);
        }
        if b.kind == "tower" {
            g.stroke_style(&shade(roof_col, -0.2));
            g.line_width(1.0);
            let mut xx = x0 + 18.0;
            while xx < x0 + wd - 8.0 {
                g.begin_path();
                g.move_to(xx, y0 + 7.0);
                g.line_to(xx, y0 + hd - FH - 4.0);
                g.stroke();
                xx += 18.0;
            }
            if wd >= 144.0 {
                g.circ(x0 + wd / 2.0, y0 + (hd - FH) / 2.0 + 2.0, 26.0);
                g.fill_style("#555c68");
                g.fill();
                g.stroke_style("#f2c94c");
                g.line_width(3.0);
                g.stroke();
                g.fill_style("#f2c94c");
                g.font(FontId::Lilita, 26.0);
                g.text_align(Align::Center);
                g.text_baseline(Baseline::Middle);
                g.fill_text("H", x0 + wd / 2.0, y0 + (hd - FH) / 2.0 + 4.0);
            } else {
                g.rr(x0 + wd - 40.0, y0 + 14.0, 26.0, 26.0, 4.0);
                g.blob("#9aa3b0", 1.5);
                g.fill_style("#7a828e");
                g.fill_rect(x0 + wd - 36.0, y0 + 18.0, 18.0, 4.0);
            }
        } else if b.kind == "bank" {
            for i in 0..b.w {
                let i = i as f64;
                g.rr(x0 + 14.0 + i * 48.0, y0 + 16.0, 26.0, 26.0, 4.0);
                g.blob("#a9d4ea", 1.5);
                g.stroke_style("#fff");
                g.line_width(1.0);
                g.begin_path();
                g.move_to(x0 + 18.0 + i * 48.0, y0 + 20.0);
                g.line_to(x0 + 30.0 + i * 48.0, y0 + 32.0);
                g.stroke();
            }
        } else if b.kind == "jewel" {
            g.star(x0 + wd / 2.0, y0 + (hd - FH) / 2.0 + 2.0, 22.0, 9.0, 4, -PI / 2.0);
            g.blob("#a7e8ff", 2.0);
        } else if let Some(l) = &look {
            // a board on the roof with a big picture of what the shop sells
            let rh = hd - FH;
            let bs = (wd - 22.0).min(rh - 16.0).min(66.0);
            let (bx, by) = (x0 + wd / 2.0, y0 + rh / 2.0 + 1.0);
            if wd >= 2.0 * T {
                let ax = x0 + 12.0;
                let ay = y0 + 12.0;
                g.rr(ax, ay, 24.0, 18.0, 3.0);
                g.blob("#d9dde2", 1.5);
                g.circ(ax + 12.0, ay + 9.0, 6.0);
                g.fill_style("#9aa1aa");
                g.fill();
            }
            g.rr(bx - bs / 2.0 + 2.0, by - bs / 2.0 + 4.0, bs, bs, 9.0);
            g.fill_style("rgba(0,0,0,0.18)");
            g.fill();
            g.rr(bx - bs / 2.0, by - bs / 2.0, bs, bs, 9.0);
            g.blob(l.sign_bg, 2.0);
            g.rr(bx - bs / 2.0 + 4.0, by - bs / 2.0 + 4.0, bs - 8.0, bs - 8.0, 6.0);
            g.stroke_style(l.sign_fg);
            g.line_width(1.5);
            g.stroke();
            g.save();
            g.translate(bx, by);
            let k = (bs - 12.0) / 36.0;
            g.scale(k, k);
            draw_shop_icon(g, shop_goods(b.sign.as_deref().unwrap_or("")));
            g.restore();
        } else {
            let n = 1 + (r.next() * (b.w.min(3)) as f64).floor() as i32;
            for _ in 0..n {
                let ax = x0 + 12.0 + r.next() * (wd - 44.0);
                let ay = y0 + 12.0 + r.next() * (hd - FH - 40.0);
                g.rr(ax, ay, 24.0, 18.0, 3.0);
                g.blob("#d9dde2", 1.5);
                g.circ(ax + 12.0, ay + 9.0, 6.0);
                g.fill_style("#9aa1aa");
                g.fill();
                g.stroke_style("#6d747d");
                g.line_width(1.0);
                g.begin_path();
                g.move_to(ax + 6.0, ay + 9.0);
                g.line_to(ax + 18.0, ay + 9.0);
                g.move_to(ax + 12.0, ay + 3.0);
                g.line_to(ax + 12.0, ay + 15.0);
                g.stroke();
            }
            if r.next() < 0.5 {
                g.circ(x0 + wd - 16.0, y0 + 16.0, 5.0);
                g.blob("#8b9097", 1.2);
            }
            if r.next() < 0.3 {
                for i in 0..3 {
                    g.circ(x0 + 16.0 + i as f64 * 10.0, y0 + hd - FH - 14.0, 6.0);
                    g.blob("#5fa35a", 1.0);
                }
            }
        }
    }
    // facade
    g.rr(x0 + 1.0, fy, wd - 2.0, FH, 2.0);
    g.blob(wall, 2.0);
    g.fill_style(&shade(wall, 0.15));
    g.fill_rect(x0 + 3.0, fy + 2.0, wd - 6.0, 4.0);
    g.fill_style(&shade(wall, -0.18));
    g.fill_rect(x0 + 3.0, fy + FH - 6.0, wd - 6.0, 5.0);
    let door_x = (b.door.0 as f64 + 0.5) * T;
    let win_y = fy + 14.0;
    if b.kind == "home" {
        for k in 0..b.w {
            let cx = x0 + k as f64 * T + T / 2.0;
            if (cx - door_x).abs() < 2.0 {
                continue;
            }
            let (w2, h2) = (22.0, 20.0);
            g.rr(cx - w2 / 2.0, win_y, w2, h2, 2.0);
            g.blob("#8fc3e0", 1.5);
            g.fill_style("rgba(255,255,255,0.5)");
            g.fill_rect(cx - w2 / 2.0 + 3.0, win_y + 3.0, 3.0, h2 - 6.0);
            g.stroke_style(INK);
            g.line_width(1.0);
            g.begin_path();
            g.move_to(cx, win_y);
            g.line_to(cx, win_y + h2);
            g.stroke();
            g.fill_style(&shade(b.roof, 0.1));
            g.fill_rect(cx - 17.0, win_y, 5.0, 20.0);
            g.fill_rect(cx + 12.0, win_y, 5.0, 20.0);
            g.rr(cx - 13.0, win_y + 22.0, 26.0, 6.0, 2.0);
            g.blob("#8a5a3a", 1.0);
            for i in 0..4 {
                g.circ(cx - 9.0 + i as f64 * 6.0, win_y + 21.0, 2.5);
                g.fill_style(pick(&["#ff7aa0", "#ffd24a", "#ffffff"]));
                g.fill();
            }
        }
        g.rr(door_x - 10.0, fy + 18.0, 20.0, FH - 20.0, 3.0);
        g.blob("#7a4a2e", 1.6);
        g.circ(door_x + 5.0, fy + 38.0, 1.6);
        g.fill_style("#f2c94c");
        g.fill();
    } else if b.kind == "tower" {
        let mut xx = x0 + 8.0;
        while xx < x0 + wd - 10.0 {
            let mut yy = fy + 8.0;
            while yy < fy + FH - 22.0 {
                g.fill_style(if r.next() < 0.4 { "#cfe6f5" } else { "#6f9fc4" });
                g.fill_rect(xx, yy, 12.0, 10.0);
                yy += 14.0;
            }
            xx += 16.0;
        }
        g.rr(door_x - 14.0, fy + 30.0, 28.0, FH - 32.0, 2.0);
        g.blob("#a8d0ea", 1.5);
        g.stroke_style(INK);
        g.line_width(1.0);
        g.begin_path();
        g.move_to(door_x, fy + 30.0);
        g.line_to(door_x, fy + FH - 2.0);
        g.stroke();
    } else if b.kind == "bank" {
        let mut xx = x0 + 10.0;
        while xx < x0 + wd - 8.0 {
            g.rr(xx, fy + 20.0, 8.0, FH - 22.0, 1.0);
            g.blob("#fbf8ef", 1.2);
            xx += 22.0;
        }
        g.rr(door_x - 12.0, fy + 24.0, 24.0, FH - 26.0, 2.0);
        g.blob("#6b4a2a", 1.5);
        sign(g, x0 + wd / 2.0, fy + 10.0, "BANK", "#24346e", "#f2c94c");
    } else {
        let awn = match b.kind {
            "jewel" => "#b48ad9",
            "fish" => "#e8f4f8",
            _ => match &look {
                Some(l) => l.awn,
                None => pick(&["#e94e4e", "#3b8fd9", "#f2a93b", "#4fb06d", "#c05fd0", "#ef7f3a"]),
            },
        };
        for k in 0..b.w {
            let cx = x0 + k as f64 * T + T / 2.0;
            if (cx - door_x).abs() < 2.0 {
                continue;
            }
            g.rr(cx - 19.0, fy + 22.0, 38.0, 26.0, 2.0);
            g.blob(if b.kind == "jewel" { "#2b1d3a" } else { look.as_ref().map_or("#bfe3f2", |l| l.win) }, 1.5);
            if b.kind == "jewel" {
                for i in 0..3 {
                    g.star(cx - 10.0 + i as f64 * 10.0, fy + 36.0, 4.0, 1.6, 4, -PI / 2.0);
                    g.fill_style(pick(&["#a7e8ff", "#ffd1f0", "#fff3a6"]));
                    g.fill();
                }
            } else {
                draw_shop_goods(g, shop_goods(b.sign.as_deref().unwrap_or("")), cx, fy + 35.0, k as u32);
            }
        }
        g.rr(door_x - 11.0, fy + 22.0, 22.0, FH - 24.0, 2.0);
        g.blob("#9fd2ea", 1.5);
        g.stroke_style(INK);
        g.line_width(1.0);
        g.stroke_rect(door_x - 7.0, fy + 27.0, 14.0, 12.0);
        let style = look.as_ref().map_or("stripe", |l| l.style);
        let awn2 = look.as_ref().map_or("#ffffff", |l| l.awn2);
        draw_awning(g, x0, fy, wd, style, awn, awn2);
        let sc = match b.kind {
            "jewel" => ("#2b1d3a", "#ffd1f0"),
            "fish" => ("#1f5f7a", "#ffffff"),
            _ => look.as_ref().map_or(("#fffaf0", INK), |l| (l.sign_bg, l.sign_fg)),
        };
        sign(g, x0 + wd / 2.0, fy + 1.0, b.sign.as_deref().unwrap_or("SHOP"), sc.0, sc.1);
        if b.kind == "fish" {
            draw_fish(g, x0 + wd / 2.0 + 34.0, fy + 2.0, 0.8, "#ff8c5a", 0.0);
        }
    }
}

/// The shop awning over the windows. "stripe" alternates two colours, "solid" is one
/// colour with a trim, "canopy" is a flat box with no scallops, "rainbow" cycles colours.
fn draw_awning(g: &mut Canvas, x0: f64, fy: f64, wd: f64, style: &str, awn: &str, awn2: &str) {
    const RAINBOW: [&str; 4] = ["#e94e4e", "#f2c94c", "#3b8fd9", "#4fb06d"];
    if style == "canopy" {
        g.rr(x0 + 4.0, fy + 11.0, wd - 8.0, 12.0, 2.0);
        g.blob(awn, 1.5);
        g.fill_style(awn2);
        g.fill_rect(x0 + 6.0, fy + 19.0, wd - 12.0, 2.0);
        g.fill_style("rgba(255,255,255,0.22)");
        g.fill_rect(x0 + 6.0, fy + 13.0, wd - 12.0, 2.0);
        return;
    }
    g.save();
    g.rr(x0 + 4.0, fy + 12.0, wd - 8.0, 10.0, 2.0);
    g.clip();
    let mut xx = x0 + 4.0;
    let mut i = 0;
    while xx < x0 + wd {
        let c = match style {
            "solid" => awn,
            "rainbow" => RAINBOW[i % 4],
            _ => if i % 2 == 1 { awn2 } else { awn },
        };
        g.fill_style(c);
        g.fill_rect(xx, fy + 12.0, 10.0, 10.0);
        xx += 10.0;
        i += 1;
    }
    g.restore();
    g.rr(x0 + 4.0, fy + 12.0, wd - 8.0, 10.0, 2.0);
    g.line_width(1.5);
    g.stroke_style(INK);
    g.stroke();
    let mut xx = x0 + 9.0;
    let mut i = 0;
    while xx < x0 + wd - 4.0 {
        g.begin_path();
        g.arc(xx, fy + 22.0, 5.0, 0.0, PI);
        g.fill_style(match style {
            "solid" => awn2,
            "rainbow" => RAINBOW[i % 4],
            _ => awn,
        });
        g.fill();
        g.stroke();
        xx += 10.0;
        i += 1;
    }
}

/// How each kind of shop looks from the street: facade, flat roof, awning, sign and
/// window colours. Kept in step with SHOP_LOOKS in 03_art.js.
pub struct ShopLook {
    pub wall: &'static str,
    pub roof: &'static str,
    pub awn: &'static str,
    pub awn2: &'static str,
    /// "stripe", "solid", "canopy" or "rainbow"
    pub style: &'static str,
    pub sign_bg: &'static str,
    pub sign_fg: &'static str,
    pub win: &'static str,
}

pub fn shop_look(sign: &str) -> Option<ShopLook> {
    let l = |wall, roof, awn, awn2, style, sign_bg, sign_fg, win| ShopLook { wall, roof, awn, awn2, style, sign_bg, sign_fg, win };
    Some(match sign {
        "CAFE" => l("#7a5038", "#a89584", "#4a3022", "#ead6b4", "stripe", "#3d2a1e", "#f3d9a8", "#f6d9a4"),
        "BAKERY" => l("#f3e2c4", "#c9b8a2", "#f29bb5", "#ffffff", "stripe", "#fff4e0", "#b0662a", "#fff1d6"),
        "FLOWERS" => l("#a8d68f", "#a9b39a", "#ff8fb1", "#ffffff", "solid", "#4b8a3a", "#ffffff", "#e9f7e1"),
        "TOYS" => l("#f2d17a", "#c2b7a0", "#e94e4e", "#ffffff", "rainbow", "#e94e4e", "#ffffff", "#fff6c9"),
        "BOOKS" => l("#3f6b52", "#9da59c", "#2b4a3a", "#f6efd9", "canopy", "#f6efd9", "#2b4a3a", "#f2e2c0"),
        "GROCER" => l("#d9b38c", "#b7b09a", "#4fb06d", "#ffffff", "stripe", "#ffffff", "#2f7a3f", "#e6f4da"),
        "DELI" => l("#b8443a", "#b3a69c", "#8a2f2a", "#f6e7c1", "stripe", "#f6e7c1", "#8a2f2a", "#fbeed2"),
        "PHARMACY" => l("#eef3f4", "#c3c9cc", "#3aa86b", "#ffffff", "canopy", "#3aa86b", "#ffffff", "#eef8ff"),
        "ARCADE" => l("#2b2f6e", "#55587a", "#ff4fa3", "#7ae8ff", "canopy", "#1a1a3a", "#7ae8ff", "#241f4a"),
        "HATS" => l("#b79ad6", "#b4abbd", "#3a5ac0", "#f2c94c", "solid", "#fffaf0", "#3a5ac0", "#efe6fb"),
        "RECORDS" => l("#34343f", "#7d7d86", "#e8483a", "#222222", "stripe", "#e8483a", "#ffffff", "#f2d0c0"),
        "YARN" => l("#e9a3b8", "#c7b2b8", "#7ac3d9", "#ffffff", "solid", "#ffffff", "#c0507a", "#fdeef3"),
        "NOODLES" => l("#d94a3a", "#a89a92", "#2b2b2b", "#ffd23f", "canopy", "#2b2b2b", "#ffd23f", "#fff1d0"),
        "BIKES" => l("#8fc9c0", "#a9b5b3", "#f2a93b", "#2b2b2b", "stripe", "#f2a93b", "#2b2b2b", "#e1f2f0"),
        "PIZZA" => l("#ece2cc", "#bdb4a2", "#3b8a3f", "#e8483a", "stripe", "#3b8a3f", "#ffffff", "#fff0d0"),
        "TEA" => l("#c7d9a0", "#aab39a", "#6d9a4a", "#ffffff", "solid", "#fffaf0", "#4f7a3a", "#f4f8e4"),
        "FISH" => l("#3f9a9a", "#a9b5b5", "#e8f4f8", "#ffffff", "stripe", "#1f5f7a", "#ffffff", "#d8eef5"),
        _ => return None,
    })
}

/// One big picture of what a shop sells, for the board on its roof. Drawn around
/// (0, 0) in a box about 34 px across; the caller translates and scales.
fn draw_shop_icon(g: &mut Canvas, kind: &str) {
    g.line_cap_round();
    match kind {
        "coffee" => {
            // steaming cup with a coffee bean
            g.stroke_style("#ffffff");
            g.line_width(2.0);
            for i in 0..2 {
                let x = -7.0 + i as f64 * 7.0;
                g.begin_path();
                g.move_to(x, -9.0);
                g.quad_to(x - 3.0, -12.5, x, -15.0);
                g.quad_to(x + 3.0, -17.5, x, -20.0);
                g.stroke();
            }
            g.begin_path();
            g.arc(9.0, 1.0, 5.0, -PI / 2.0, PI / 2.0);
            g.stroke_style(INK);
            g.line_width(4.5);
            g.stroke();
            g.stroke_style("#ffffff");
            g.line_width(2.0);
            g.stroke();
            g.rr(-12.0, -7.0, 21.0, 18.0, 5.0);
            g.blob("#ffffff", 1.6);
            g.ell(-1.5, -6.0, 9.0, 2.6, 0.0);
            g.blob("#6b4226", 1.2);
            g.ell(11.0, 12.0, 4.2, 5.6, 0.6);
            g.blob("#8a5530", 1.2);
            g.begin_path();
            g.move_to(8.5, 8.5);
            g.quad_to(11.5, 12.0, 13.5, 15.5);
            g.stroke_style("#2b1a10");
            g.line_width(1.2);
            g.stroke();
        }
        "bread" => {
            g.ell(0.0, 2.0, 15.0, 9.0, -0.15);
            g.blob("#d9954a", 1.6);
            g.ell(-1.0, 0.0, 11.0, 5.0, -0.15);
            g.fill_style("#e8b06a");
            g.fill();
            g.stroke_style("#9a5a22");
            g.line_width(1.6);
            for i in 0..3 {
                let x = -8.0 + i as f64 * 7.0;
                g.begin_path();
                g.move_to(x - 2.0, 4.0);
                g.line_to(x + 3.0, -3.0);
                g.stroke();
            }
        }
        "flower" => {
            g.stroke_style("#3f7a30");
            g.line_width(2.5);
            g.begin_path();
            g.move_to(0.0, 2.0);
            g.line_to(0.0, 16.0);
            g.stroke();
            g.ell(5.0, 11.0, 5.0, 2.4, -0.5);
            g.blob("#5fa35a", 1.0);
            for i in 0..5 {
                let a = i as f64 * TAU / 5.0 - PI / 2.0;
                g.circ(a.cos() * 7.0, -4.0 + a.sin() * 7.0, 5.0);
                g.blob("#ff8fb1", 1.2);
            }
            g.circ(0.0, -4.0, 4.0);
            g.blob("#ffd24a", 1.2);
        }
        "toy" => {
            // teddy bear head
            for sx in [-1.0, 1.0] {
                g.circ(sx * 9.0, -8.0, 5.0);
                g.blob("#b97a4a", 1.4);
                g.circ(sx * 9.0, -8.0, 2.4);
                g.fill_style("#e8c8a0");
                g.fill();
            }
            g.circ(0.0, 1.0, 11.5);
            g.blob("#c98a5a", 1.6);
            g.ell(0.0, 5.0, 5.5, 4.0, 0.0);
            g.blob("#f0d8b4", 1.0);
            g.circ(0.0, 3.0, 1.6);
            g.fill_style(INK);
            g.fill();
            g.circ(-4.5, -2.0, 1.5);
            g.fill();
            g.circ(4.5, -2.0, 1.5);
            g.fill();
            g.begin_path();
            g.move_to(-6.0, 12.0);
            g.line_to(0.0, 9.0);
            g.line_to(6.0, 12.0);
            g.line_to(6.0, 15.0);
            g.line_to(0.0, 12.0);
            g.line_to(-6.0, 15.0);
            g.close_path();
            g.blob("#e94e4e", 1.0);
        }
        "book" => {
            // open book
            for sx in [-1.0, 1.0] {
                g.begin_path();
                g.move_to(0.0, -8.0);
                g.quad_to(sx * 8.0, -12.0, sx * 15.0, -10.0);
                g.line_to(sx * 15.0, 9.0);
                g.quad_to(sx * 8.0, 7.0, 0.0, 11.0);
                g.close_path();
                g.blob("#fffaf0", 1.5);
                g.stroke_style("#9a8f7a");
                g.line_width(1.0);
                for i in 0..3 {
                    let y = -5.0 + i as f64 * 4.5;
                    g.begin_path();
                    g.move_to(sx * 3.0, y);
                    g.line_to(sx * 12.0, y - 1.0);
                    g.stroke();
                }
            }
            g.begin_path();
            g.move_to(-16.0, 9.0);
            g.quad_to(-8.0, 8.0, 0.0, 13.0);
            g.quad_to(8.0, 8.0, 16.0, 9.0);
            g.stroke_style("#b3384a");
            g.line_width(3.0);
            g.stroke();
        }
        "veg" => {
            // apple and carrot
            g.begin_path();
            g.move_to(6.0, 14.0);
            g.line_to(16.0, -6.0);
            g.line_to(10.0, -8.0);
            g.close_path();
            g.blob("#f28a2e", 1.3);
            g.ell(15.0, -10.0, 2.0, 4.5, 0.4);
            g.blob("#5fa35a", 1.0);
            g.circ(-4.0, 2.0, 11.0);
            g.blob("#e8482e", 1.6);
            g.circ(-8.0, -2.0, 3.0);
            g.fill_style("rgba(255,255,255,0.45)");
            g.fill();
            g.stroke_style("#6b4226");
            g.line_width(2.0);
            g.begin_path();
            g.move_to(-4.0, -8.0);
            g.line_to(-3.0, -13.0);
            g.stroke();
            g.ell(1.0, -12.0, 4.5, 2.2, -0.4);
            g.blob("#5fa35a", 1.0);
        }
        "deli" => {
            // cheese wedge and a salami
            g.ell(7.0, 6.0, 8.0, 6.0, 0.0);
            g.blob("#c0504a", 1.4);
            g.fill_style("#f0c0b0");
            for (x, y) in [(4.0, 4.0), (9.0, 7.0), (6.0, 9.0)] {
                g.circ(x, y, 1.3);
                g.fill();
            }
            g.begin_path();
            g.move_to(-15.0, 8.0);
            g.line_to(5.0, 8.0);
            g.line_to(5.0, -2.0);
            g.line_to(-15.0, -10.0);
            g.close_path();
            g.blob("#f2c14e", 1.6);
            g.fill_style("#d9a53b");
            for (x, y, r) in [(-9.0, -2.0, 2.2), (-2.0, 3.0, 1.8), (-11.0, 4.0, 1.4), (1.0, -1.5, 1.3)] {
                g.circ(x, y, r);
                g.fill();
            }
        }
        "pill" => {
            g.begin_path();
            g.move_to(-5.0, -14.0);
            g.line_to(5.0, -14.0);
            g.line_to(5.0, -5.0);
            g.line_to(14.0, -5.0);
            g.line_to(14.0, 5.0);
            g.line_to(5.0, 5.0);
            g.line_to(5.0, 14.0);
            g.line_to(-5.0, 14.0);
            g.line_to(-5.0, 5.0);
            g.line_to(-14.0, 5.0);
            g.line_to(-14.0, -5.0);
            g.line_to(-5.0, -5.0);
            g.close_path();
            g.blob("#ffffff", 1.6);
        }
        "arcade" => {
            g.rr(-14.0, 2.0, 28.0, 12.0, 4.0);
            g.blob("#ff4fa3", 1.6);
            g.stroke_style(INK);
            g.line_width(4.0);
            g.begin_path();
            g.move_to(-5.0, 6.0);
            g.line_to(-5.0, -8.0);
            g.stroke();
            g.circ(-5.0, -9.0, 5.5);
            g.blob("#e8483a", 1.4);
            g.circ(5.0, 7.0, 2.6);
            g.blob("#ffd23f", 1.0);
            g.circ(10.5, 7.0, 2.6);
            g.blob("#7ae8ff", 1.0);
        }
        "hat" => {
            g.ell(0.0, 10.0, 16.0, 4.5, 0.0);
            g.blob("#2b2b3a", 1.6);
            g.rr(-9.0, -14.0, 18.0, 24.0, 3.0);
            g.blob("#2b2b3a", 1.6);
            g.fill_style("#3a5ac0");
            g.fill_rect(-8.0, 3.0, 16.0, 4.5);
            g.fill_style("rgba(255,255,255,0.25)");
            g.fill_rect(-6.0, -12.0, 3.0, 14.0);
        }
        "record" => {
            g.circ(0.0, 0.0, 15.0);
            g.blob("#1e1e24", 1.6);
            g.stroke_style("#3d3d48");
            g.line_width(1.0);
            for r in [12.0, 9.5, 7.0] {
                g.begin_path();
                g.arc(0.0, 0.0, r, 0.0, TAU);
                g.stroke();
            }
            g.circ(0.0, 0.0, 5.0);
            g.blob("#e8483a", 1.0);
            g.circ(0.0, 0.0, 1.2);
            g.fill_style(INK);
            g.fill();
        }
        "yarn" => {
            g.limb(4.0, -16.0, -10.0, 14.0, 2.0, "#d9a53b");
            g.circ(0.0, 1.0, 12.0);
            g.blob("#e8706a", 1.6);
            g.stroke_style("#b8443a");
            g.line_width(1.3);
            for (a0, a1, r) in [(0.3, 2.6, 8.0), (3.4, 5.6, 6.0), (4.6, 7.2, 10.0)] {
                g.begin_path();
                g.arc(0.0, 1.0, r, a0, a1);
                g.stroke();
            }
            g.limb(-6.0, -16.0, 10.0, 14.0, 2.0, "#d9a53b");
            g.begin_path();
            g.move_to(10.0, 9.0);
            g.quad_to(16.0, 14.0, 12.0, 17.0);
            g.stroke_style("#e8706a");
            g.line_width(1.6);
            g.stroke();
        }
        "bowl" => {
            g.limb(-4.0, -4.0, 10.0, -17.0, 1.6, "#c08a5a");
            g.limb(0.0, -3.0, 15.0, -13.0, 1.6, "#c08a5a");
            g.ell(0.0, -1.0, 15.0, 4.0, 0.0);
            g.blob("#f7e3a8", 1.4);
            g.stroke_style("#e8b84a");
            g.line_width(1.4);
            for i in 0..3 {
                let x = -9.0 + i as f64 * 6.0;
                g.begin_path();
                g.move_to(x, -3.0);
                g.quad_to(x + 2.0, 0.0, x + 4.0, -2.0);
                g.stroke();
            }
            g.begin_path();
            g.move_to(-15.0, -1.0);
            g.quad_to(-14.0, 13.0, 0.0, 13.0);
            g.quad_to(14.0, 13.0, 15.0, -1.0);
            g.close_path();
            g.blob("#e8604a", 1.6);
            g.stroke_style("#ffffff");
            g.line_width(1.4);
            g.begin_path();
            g.move_to(-10.0, 5.0);
            g.line_to(10.0, 5.0);
            g.stroke();
        }
        "wheel" => {
            for x in [-9.0, 9.0] {
                g.circ(x, 5.0, 7.5);
                g.stroke_style(INK);
                g.line_width(2.6);
                g.stroke();
                g.circ(x, 5.0, 1.5);
                g.fill_style(INK);
                g.fill();
            }
            g.stroke_style("#2f7a8a");
            g.line_width(2.4);
            g.line_join_round();
            g.begin_path();
            g.move_to(-9.0, 5.0);
            g.line_to(-2.0, -5.0);
            g.line_to(7.0, -5.0);
            g.line_to(9.0, 5.0);
            g.move_to(-2.0, -5.0);
            g.line_to(1.0, 5.0);
            g.line_to(7.0, -5.0);
            g.stroke();
            g.stroke_style(INK);
            g.line_width(2.0);
            g.begin_path();
            g.move_to(-4.0, -9.0);
            g.line_to(1.0, -9.0);
            g.move_to(6.0, -10.0);
            g.line_to(9.0, -10.0);
            g.stroke();
        }
        "pizza" => {
            g.circ(0.0, 0.0, 15.0);
            g.blob("#d9954a", 1.6);
            g.circ(0.0, 0.0, 12.0);
            g.fill_style("#f2c14e");
            g.fill();
            g.fill_style("#d9443a");
            for (x, y) in [(-5.0, -5.0), (5.0, -6.0), (6.0, 4.0), (-6.0, 5.0), (0.0, 0.0)] {
                g.circ(x, y, 2.4);
                g.fill();
            }
            g.stroke_style("#b8742e");
            g.line_width(1.0);
            g.begin_path();
            g.move_to(-12.0, 0.0);
            g.line_to(12.0, 0.0);
            g.move_to(0.0, -12.0);
            g.line_to(0.0, 12.0);
            g.stroke();
        }
        "teacup" => {
            // teapot
            g.begin_path();
            g.move_to(10.0, 2.0);
            g.quad_to(16.0, 0.0, 17.0, -7.0);
            g.stroke_style(INK);
            g.line_width(5.0);
            g.stroke();
            g.stroke_style("#ffffff");
            g.line_width(2.4);
            g.stroke();
            g.begin_path();
            g.arc(-12.0, 3.0, 5.0, PI / 2.0, PI * 1.5);
            g.stroke_style(INK);
            g.line_width(4.5);
            g.stroke();
            g.stroke_style("#ffffff");
            g.line_width(2.0);
            g.stroke();
            g.ell(0.0, 4.0, 12.0, 10.0, 0.0);
            g.blob("#ffffff", 1.6);
            g.fill_style("#6d9a4a");
            g.fill_rect(-11.0, 3.0, 22.0, 3.0);
            g.ell(0.0, -6.0, 6.0, 2.2, 0.0);
            g.blob("#f2f2f2", 1.2);
            g.circ(0.0, -9.0, 2.0);
            g.blob("#6d9a4a", 1.0);
        }
        "fishgoods" => {
            draw_fish(g, 2.0, 0.0, 1.6, "#ff8c5a", 0.0);
        }
        _ => {
            g.star(0.0, 0.0, 14.0, 6.0, 5, -PI / 2.0);
            g.blob("#f2c94c", 1.6);
        }
    }
    g.line_cap_butt();
}

fn shop_goods(sign: &str) -> &'static str {
    match sign {
        "CAFE" => "coffee",
        "BAKERY" => "bread",
        "FLOWERS" => "flower",
        "TOYS" => "toy",
        "BOOKS" => "book",
        "GROCER" => "veg",
        "DELI" => "deli",
        "PHARMACY" => "pill",
        "ARCADE" => "arcade",
        "HATS" => "hat",
        "RECORDS" => "record",
        "YARN" => "yarn",
        "NOODLES" => "bowl",
        "BIKES" => "wheel",
        "PIZZA" => "pizza",
        "TEA" => "teacup",
        "FISH" => "fishgoods",
        "BANK" => "coin",
        _ => "generic",
    }
}

fn draw_shop_goods(g: &mut Canvas, kind: &str, cx: f64, cy: f64, _seed: u32) {
    match kind {
        "coffee" => {
            // a sack of beans and a steaming cup
            g.begin_path();
            g.move_to(cx - 15.0, cy + 9.0);
            g.line_to(cx - 13.0, cy - 3.0);
            g.quad_to(cx - 8.0, cy - 7.0, cx - 3.0, cy - 3.0);
            g.line_to(cx - 1.0, cy + 9.0);
            g.close_path();
            g.blob("#c9a46a", 1.2);
            g.fill_style("#5a3520");
            for (x, y) in [(-11.0, -3.0), (-8.0, -4.5), (-5.0, -3.0), (-9.5, -1.0), (-6.5, -1.0)] {
                g.ell(cx + x, cy + y, 1.6, 2.1, 0.5);
                g.fill();
            }
            g.stroke_style("#8a6a3a");
            g.line_width(0.8);
            g.begin_path();
            g.move_to(cx - 12.0, cy + 3.0);
            g.line_to(cx - 4.0, cy + 3.0);
            g.stroke();
            g.stroke_style("rgba(255,255,255,0.9)");
            g.line_width(1.0);
            g.begin_path();
            g.move_to(cx + 6.0, cy - 2.0);
            g.quad_to(cx + 4.0, cy - 5.0, cx + 6.0, cy - 8.0);
            g.move_to(cx + 10.0, cy - 2.0);
            g.quad_to(cx + 8.0, cy - 5.0, cx + 10.0, cy - 8.0);
            g.stroke();
            g.rr(cx + 3.0, cy - 1.0, 11.0, 9.0, 2.5);
            g.blob("#ffffff", 1.0);
            g.fill_style("#6b4226");
            g.fill_rect(cx + 4.5, cy - 0.5, 8.0, 2.0);
            g.begin_path();
            g.arc(cx + 14.0, cy + 3.0, 2.4, -1.4, 1.4);
            g.stroke_style(INK);
            g.line_width(1.0);
            g.stroke();
        }
        "bread" => {
            for i in 0..2 {
                let o = i as f64 * 12.0;
                g.ell(cx - 6.0 + o, cy + 3.0, 6.0, 4.0, 0.0);
                g.blob("#d9954a", 1.2);
                g.stroke_style("#a8662a");
                g.line_width(1.0);
                g.begin_path();
                g.move_to(cx - 9.0 + o, cy + 1.0);
                g.line_to(cx - 3.0 + o, cy - 1.0);
                g.stroke();
            }
        }
        "flower" => {
            for i in 0..3 {
                let x = cx - 10.0 + i as f64 * 10.0;
                g.fill_style("#4b8a3a");
                g.fill_rect(x, cy + 2.0, 1.0, 6.0);
                g.circ(x, cy, 3.5);
                g.blob(pick(&["#ff6f91", "#ffd24a", "#ffffff", "#c38bff"]), 1.0);
            }
        }
        "toy" => {
            for (i, c) in ["#f26b5b", "#7ac36a", "#5b8fe0"].iter().enumerate() {
                g.circ(cx - 10.0 + i as f64 * 10.0, cy + 1.0, 4.0);
                g.blob(c, 1.2);
            }
        }
        "book" => {
            for (i, c) in ["#b3384a", "#2f6fb3", "#d9a53b", "#3f8a5a"].iter().enumerate() {
                g.rr(cx - 12.0 + i as f64 * 6.0, cy - 4.0, 4.5, 11.0, 1.0);
                g.blob(c, 1.0);
            }
        }
        "veg" => {
            for (i, c) in ["#e8482e", "#7ac36a", "#f2a93b"].iter().enumerate() {
                g.circ(cx - 10.0 + i as f64 * 10.0, cy + 1.0, 4.0);
                g.blob(c, 1.0);
            }
            g.fill_style("#4b8a3a");
            g.fill_rect(cx - 9.0, cy - 4.0, 2.0, 3.0);
        }
        "deli" => {
            for (i, c) in ["#f2c14e", "#e8706a", "#e8e0c8"].iter().enumerate() {
                g.rr(cx - 12.0 + i as f64 * 9.0, cy - 3.0, 7.0, 9.0, 1.5);
                g.blob(c, 1.0);
            }
        }
        "pill" => {
            g.rr(cx - 10.0, cy - 1.0, 9.0, 4.0, 2.0);
            g.blob("#ff8fa3", 1.0);
            g.rr(cx + 1.0, cy - 1.0, 9.0, 4.0, 2.0);
            g.blob("#7fc8ff", 1.0);
            g.circ(cx - 4.0, cy + 6.0, 3.0);
            g.blob("#ffffff", 1.0);
        }
        "arcade" => {
            g.rr(cx - 10.0, cy - 4.0, 8.0, 10.0, 2.0);
            g.blob("#2b2f6e", 1.2);
            g.circ(cx - 6.0, cy - 1.0, 1.5);
            g.fill_style("#ffd23f");
            g.fill();
            g.rr(cx + 2.0, cy - 4.0, 8.0, 10.0, 2.0);
            g.blob("#8a2b6e", 1.2);
            g.circ(cx + 6.0, cy - 1.0, 1.5);
            g.fill_style("#7ae8ff");
            g.fill();
        }
        "hat" => {
            g.ell(cx - 6.0, cy + 2.0, 7.0, 3.0, 0.0);
            g.blob("#c0792e", 1.2);
            g.ell(cx + 6.0, cy + 2.0, 7.0, 3.0, 0.0);
            g.blob("#3a5ac0", 1.2);
        }
        "record" => {
            for i in 0..3 {
                let x = cx - 10.0 + i as f64 * 9.0;
                g.circ(x, cy + 1.0, 4.5);
                g.blob("#222", 1.0);
                g.circ(x, cy + 1.0, 1.4);
                g.fill_style("#e8483a");
                g.fill();
            }
        }
        "yarn" => {
            for (i, c) in ["#e8706a", "#7ac3d9", "#f2d17a"].iter().enumerate() {
                let x = cx - 10.0 + i as f64 * 10.0;
                g.circ(x, cy + 1.0, 4.4);
                g.blob(c, 1.0);
                g.stroke_style(INK);
                g.line_width(0.7);
                g.begin_path();
                g.arc(x, cy + 1.0, 2.2, 0.0, PI * 1.4);
                g.stroke();
            }
        }
        "bowl" => {
            for (i, c) in ["#e8604a", "#f2c14e"].iter().enumerate() {
                g.begin_path();
                g.arc(cx - 5.0 + i as f64 * 11.0, cy + 1.0, 5.0, 0.0, PI);
                g.close_path();
                g.blob(c, 1.2);
            }
        }
        "wheel" => {
            for i in 0..2 {
                g.circ(cx - 5.0 + i as f64 * 11.0, cy + 2.0, 5.0);
                g.stroke_style(INK);
                g.line_width(2.0);
                g.stroke();
            }
        }
        "pizza" => {
            g.begin_path();
            g.move_to(cx - 9.0, cy - 4.0);
            g.line_to(cx + 9.0, cy - 4.0);
            g.line_to(cx, cy + 8.0);
            g.close_path();
            g.blob("#f2c14e", 1.4);
            g.circ(cx - 3.0, cy - 1.0, 1.3);
            g.fill_style("#e8483a");
            g.fill();
            g.circ(cx + 3.0, cy, 1.3);
            g.fill();
        }
        "teacup" => {
            g.rr(cx - 7.0, cy - 2.0, 12.0, 9.0, 3.0);
            g.blob("#ffffff", 1.2);
            g.stroke_style(INK);
            g.line_width(1.4);
            g.begin_path();
            g.arc(cx + 7.0, cy + 2.0, 2.5, -1.4, 1.4);
            g.stroke();
        }
        "fishgoods" => {
            draw_fish(g, cx - 4.0, cy + 1.0, 0.8, "#7fb3d5", 0.0);
            draw_fish(g, cx + 6.0, cy + 2.0, 0.7, "#f0a0a0", 0.3);
        }
        "coin" => {
            g.circ(cx, cy + 1.0, 6.0);
            g.blob("#ffd23f", 1.4);
        }
        _ => {
            for i in 0..3 {
                g.circ(cx - 10.0 + i as f64 * 10.0, cy + 2.0, 4.0);
                g.fill_style(pick(&["#f26b5b", "#f2c94c", "#7ac36a", "#8b6bd9", "#ff9fc0"]));
                g.fill();
            }
        }
    }
}

pub fn sign(g: &mut Canvas, cx: f64, y: f64, text: &str, bg: &str, fg: &str) {
    g.font(FontId::Lilita, 13.0);
    let w = g.measure_text(text) + 14.0;
    g.rr(cx - w / 2.0, y - 6.0, w, 17.0, 4.0);
    g.blob(bg, 1.6);
    g.fill_style(fg);
    g.text_align(Align::Center);
    g.text_baseline(Baseline::Middle);
    g.fill_text(text, cx, y + 3.0);
}

pub fn draw_fish(g: &mut Canvas, x: f64, y: f64, s: f64, col: &str, rot: f64) {
    g.save();
    g.translate(x, y);
    g.rotate(rot);
    g.scale(s, s);
    g.begin_path();
    g.move_to(-10.0, 0.0);
    g.quad_to(-2.0, -7.0, 8.0, 0.0);
    g.quad_to(-2.0, 7.0, -10.0, 0.0);
    g.close_path();
    g.blob(col, 1.3);
    g.begin_path();
    g.move_to(-9.0, 0.0);
    g.line_to(-15.0, -5.0);
    g.line_to(-15.0, 5.0);
    g.close_path();
    g.blob(col, 1.3);
    g.circ(4.0, -1.0, 1.2);
    g.fill_style(INK);
    g.fill();
    g.restore();
}

fn draw_prop_shadow(g: &mut Canvas, p: &Prop) {
    g.fill_style("rgba(25,20,50,0.2)");
    if p.t == "tree" {
        g.ell(p.x + 8.0, p.y + 2.0, 22.0 * p.size, 12.0 * p.size, 0.0);
        g.fill();
    } else if p.t == "lamp" || p.t == "tlight" {
        g.ell(p.x + 6.0, p.y + 2.0, 7.0, 3.0, 0.0);
        g.fill();
    }
}

fn draw_prop(g: &mut Canvas, p: &Prop, r: &mut Mulberry32) {
    let (x, y) = (p.x, p.y);
    g.line_join_round();
    match p.t {
        "box" => {
            let s = if p.size > 0.0 { p.size } else { 1.0 };
            g.save();
            g.translate(x, y + 4.0);
            g.rotate(p.rot);
            g.fill_style("rgba(25,20,50,0.25)");
            g.fill_rect(-16.0 * s + 4.0, -14.0 * s + 6.0, 32.0 * s, 30.0 * s);
            g.rr(-16.0 * s, -16.0 * s, 32.0 * s, 30.0 * s, 2.0);
            g.blob("#c99558", 1.6);
            g.fill_style("#b07f45");
            g.fill_rect(-16.0 * s + 1.0, -1.0, 32.0 * s - 2.0, 2.0);
            g.fill_style("#e8d6a8");
            g.fill_rect(-3.0, -16.0 * s + 1.0, 6.0, 30.0 * s - 2.0);
            g.stroke_style("#8a6235");
            g.line_width(1.0);
            g.stroke_rect(-12.0 * s, -12.0 * s, 6.0, 4.0);
            g.restore();
        }
        "crate" => {
            g.fill_style("rgba(25,20,50,0.25)");
            g.fill_rect(x - 14.0, y - 8.0, 32.0, 30.0);
            g.rr(x - 16.0, y - 14.0, 32.0, 30.0, 2.0);
            g.blob("#a8743f", 1.6);
            g.stroke_style("#7a5028");
            g.line_width(2.0);
            g.begin_path();
            g.move_to(x - 14.0, y - 12.0);
            g.line_to(x + 14.0, y + 14.0);
            g.move_to(x + 14.0, y - 12.0);
            g.line_to(x - 14.0, y + 14.0);
            g.stroke();
            g.stroke_style(INK);
            g.line_width(1.2);
            g.stroke_rect(x - 13.0, y - 11.0, 26.0, 24.0);
        }
        "dumpster" => {
            g.fill_style("rgba(25,20,50,0.25)");
            g.fill_rect(x - 18.0, y - 6.0, 42.0, 22.0);
            g.rr(x - 21.0, y - 16.0, 42.0, 26.0, 3.0);
            g.blob(&p.color, 1.8);
            g.rr(x - 21.0, y - 16.0, 42.0, 9.0, 3.0);
            g.blob(&shade(&p.color, -0.2), 1.5);
            g.fill_style(&shade(&p.color, 0.2));
            g.fill_rect(x - 17.0, y - 4.0, 34.0, 2.0);
        }
        "bin" => {
            g.ell(x + 3.0, y + 5.0, 10.0, 5.0, 0.0);
            g.fill_style("rgba(25,20,50,0.25)");
            g.fill();
            g.circ(x, y, 9.0);
            g.blob("#7d8a96", 1.6);
            g.circ(x, y, 6.0);
            g.blob("#97a4b0", 1.0);
            g.circ(x, y, 2.0);
            g.fill_style(INK);
            g.fill();
        }
        "hydrant" => {
            g.ell(x + 3.0, y + 5.0, 8.0, 4.0, 0.0);
            g.fill_style("rgba(25,20,50,0.25)");
            g.fill();
            g.circ(x, y, 7.0);
            g.blob("#e04a3a", 1.6);
            g.circ(x, y, 3.5);
            g.blob("#ff7a5a", 1.0);
            g.fill_style("#b8352a");
            g.fill_rect(x - 10.0, y - 2.0, 4.0, 4.0);
            g.fill_rect(x + 6.0, y - 2.0, 4.0, 4.0);
        }
        "mailbox" => {
            g.fill_style("rgba(25,20,50,0.25)");
            g.fill_rect(x - 6.0, y - 4.0, 16.0, 14.0);
            g.rr(x - 8.0, y - 9.0, 16.0, 16.0, 4.0);
            g.blob("#3b6fd1", 1.6);
            g.fill_style("#e8eefc");
            g.fill_rect(x - 5.0, y - 4.0, 10.0, 2.0);
        }
        "bench" => {
            g.fill_style("rgba(25,20,50,0.25)");
            g.fill_rect(x - 18.0, y - 2.0, 42.0, 14.0);
            g.rr(x - 21.0, y - 9.0, 42.0, 16.0, 3.0);
            g.blob("#9c6a3c", 1.6);
            g.fill_style("#7d5230");
            for i in 0..3 {
                g.fill_rect(x - 19.0, y - 6.0 + i as f64 * 5.0, 38.0, 1.5);
            }
            g.fill_style(INK);
            g.fill_rect(x - 18.0, y + 7.0, 3.0, 4.0);
            g.fill_rect(x + 15.0, y + 7.0, 3.0, 4.0);
        }
        "fountain" => {
            g.ell(x + 4.0, y + 8.0, 44.0, 26.0, 0.0);
            g.fill_style("rgba(25,20,50,0.2)");
            g.fill();
            g.circ(x, y, 40.0);
            g.blob("#d6cdbd", 2.0);
            g.circ(x, y, 32.0);
            g.blob("#66bde8", 1.5);
            g.stroke_style("rgba(255,255,255,0.6)");
            g.line_width(2.0);
            for i in 0..4 {
                let i = i as f64;
                g.begin_path();
                g.arc(x, y, 12.0 + i * 5.0, 0.3 + i, 1.3 + i);
                g.stroke();
            }
            g.circ(x, y, 9.0);
            g.blob("#d6cdbd", 1.6);
            g.circ(x, y, 5.0);
            g.blob("#9fdcf7", 1.0);
        }
        "flowerbed" => {
            g.circ(x, y, 26.0);
            g.blob("#7a5a3a", 2.0);
            for _ in 0..18 {
                let a = r.next() * TAU;
                let d = r.next() * 20.0;
                g.circ(x + a.cos() * d, y + a.sin() * d, 3.5);
                g.fill_style(pick(&["#ff6f91", "#ffd24a", "#ffffff", "#c38bff", "#ff9a4a"]));
                g.fill();
            }
        }
        "flowers" => {
            for _ in 0..7 {
                let fx = x + (r.next() - 0.5) * 34.0;
                let fy = y + (r.next() - 0.5) * 34.0;
                g.fill_style("#4b8a3a");
                g.fill_rect(fx - 0.5, fy, 1.0, 5.0);
                g.circ(fx, fy, 3.0);
                g.fill_style(pick(&["#ff6f91", "#ffd24a", "#ffffff", "#c38bff"]));
                g.fill();
            }
        }
        "bush" | "planter" => {
            let s = if p.size > 0.0 { p.size } else { 1.0 };
            if p.t == "planter" {
                g.rr(x - 20.0, y - 16.0, 40.0, 34.0, 4.0);
                g.blob("#b9ab95", 1.8);
            }
            g.ell(x + 4.0, y + 10.0, 20.0 * s, 8.0 * s, 0.0);
            g.fill_style("rgba(25,20,50,0.25)");
            g.fill();
            let pts = [(-9.0, 2.0, 11.0), (9.0, 2.0, 11.0), (0.0, -6.0, 12.0), (-4.0, 6.0, 10.0), (6.0, 7.0, 10.0)];
            g.line_width(1.6);
            g.stroke_style(INK);
            for (dx, dy, r0) in pts {
                g.circ(x + dx * s, y + dy * s, r0 * s);
                g.stroke();
            }
            for (dx, dy, r0) in pts {
                g.circ(x + dx * s, y + dy * s, r0 * s);
                g.fill_style("#3f8a45");
                g.fill();
            }
            for (dx, dy, r0) in pts {
                g.circ(x + dx * s - 2.0, y + dy * s - 3.0, r0 * s * 0.6);
                g.fill_style("#5fb35a");
                g.fill();
            }
            if r.next() < 0.5 {
                for _ in 0..3 {
                    let (a, b) = (r.next(), r.next());
                    g.circ(x + (a - 0.5) * 24.0 * s, y + (b - 0.5) * 18.0 * s, 2.0);
                    g.fill_style("#ff8fb0");
                    g.fill();
                }
            }
        }
        "stall" | "fishstall" => {
            let xx = p.tx as f64 * T + 4.0;
            let yy = p.ty as f64 * T + 2.0;
            let w = p.w as f64 * T - 8.0;
            g.fill_style("rgba(25,20,50,0.25)");
            g.fill_rect(xx + 6.0, yy + 10.0, w, 40.0);
            g.rr(xx, yy + 16.0, w, 28.0, 3.0);
            g.blob("#a8743f", 1.8);
            g.rr(xx + 4.0, yy + 18.0, w - 8.0, 18.0, 2.0);
            g.blob(if p.t == "fishstall" { "#e4f6fb" } else { "#c99558" }, 1.2);
            for i in 0..9 {
                let gx = xx + 12.0 + i as f64 * ((w - 24.0) / 8.0);
                let gy = yy + 27.0;
                if p.t == "fishstall" {
                    draw_fish(g, gx, gy, 0.55, pick(&["#7fb3d5", "#f0a0a0", "#c0c8d0"]), 1.2);
                } else {
                    g.circ(gx, gy, 4.5);
                    g.fill_style(["#f26b5b", "#f2c94c", "#7ac36a", "#ff9a4a"][((i + p.goods) % 4) as usize]);
                    g.fill();
                    g.stroke_style(INK);
                    g.line_width(1.0);
                    g.stroke();
                }
            }
            g.save();
            g.rr(xx - 2.0, yy - 2.0, w + 4.0, 16.0, 3.0);
            g.clip();
            let mut x2 = xx - 2.0;
            let mut i = 0;
            while x2 < xx + w + 4.0 {
                g.fill_style(if i % 2 == 1 { "#fff" } else { &p.color });
                g.fill_rect(x2, yy - 2.0, 12.0, 16.0);
                x2 += 12.0;
                i += 1;
            }
            g.restore();
            g.rr(xx - 2.0, yy - 2.0, w + 4.0, 16.0, 3.0);
            g.line_width(1.6);
            g.stroke_style(INK);
            g.stroke();
        }
        "parked" => draw_car_body(g, x, y, PI / 2.0 * if p.flip { -1.0 } else { 1.0 }, &p.color, "sedan", false, false),
        "booth" => {
            g.rr(x - 16.0, y - 18.0, 32.0, 34.0, 3.0);
            g.blob("#f2c94c", 1.8);
            g.rr(x - 11.0, y - 12.0, 22.0, 12.0, 2.0);
            g.blob("#9fd2ea", 1.2);
        }
        "bollard" => {
            g.circ(x, y + 10.0, 7.0);
            g.blob("#3a3a44", 1.6);
            g.circ(x - 2.0, y + 8.0, 2.0);
            g.fill_style("#6a6a74");
            g.fill();
        }
        _ => {}
    }
}

/// light: 'r' | 'y' | 'g' for traffic lights; night for lamp glass colour
pub fn draw_tall_prop(g: &mut Canvas, p: &Prop, theme_name: &str, night: bool, light: char) {
    let (x, y) = (p.x, p.y);
    if p.t == "tree" {
        let s = p.size;
        g.fill_style("#7a5232");
        g.stroke_style(INK);
        g.line_width(1.5);
        g.rr(x - 4.0 * s, y - 18.0 * s, 8.0 * s, 18.0 * s, 2.0);
        g.fill();
        g.stroke();
        let hue = p.hue;
        let base = if hue < 0.33 {
            ["#3d8a46", "#56a85a", "#7cc46e"]
        } else if hue < 0.66 {
            ["#4a9443", "#66b552", "#8fd06a"]
        } else {
            ["#2f7a52", "#469868", "#6ab884"]
        };
        let autumn = theme_name == "harbor" && hue > 0.8;
        let cols = if autumn { ["#c46a2e", "#e08a3a", "#f2b45a"] } else { base };
        let cy = y - 34.0 * s;
        let pts = [(-12.0, 4.0, 14.0), (12.0, 4.0, 14.0), (0.0, -8.0, 16.0), (-7.0, 12.0, 12.0), (8.0, 12.0, 12.0), (0.0, 2.0, 16.0)];
        g.line_width(2.0);
        g.stroke_style(INK);
        for (dx, dy, r0) in pts {
            g.circ(x + dx * s, cy + dy * s, r0 * s);
            g.stroke();
        }
        for (dx, dy, r0) in pts {
            g.circ(x + dx * s, cy + dy * s, r0 * s);
            g.fill_style(cols[0]);
            g.fill();
        }
        for (dx, dy, r0) in pts {
            g.circ(x + dx * s - 3.0 * s, cy + dy * s - 4.0 * s, r0 * s * 0.65);
            g.fill_style(cols[1]);
            g.fill();
        }
        for (dx, dy, r0) in &pts[..3] {
            g.circ(x + dx * s - 5.0 * s, cy + dy * s - 6.0 * s, r0 * s * 0.3);
            g.fill_style(cols[2]);
            g.fill();
        }
    } else if p.t == "lamp" {
        g.stroke_style(INK);
        g.line_width(4.5);
        g.line_cap_round();
        g.begin_path();
        g.move_to(x, y);
        g.line_to(x, y - 54.0);
        g.stroke();
        g.stroke_style("#4a5160");
        g.line_width(2.5);
        g.begin_path();
        g.move_to(x, y);
        g.line_to(x, y - 54.0);
        g.stroke();
        g.ell(x, y - 56.0, 8.0, 4.0, 0.0);
        g.blob("#4a5160", 1.5);
        g.ell(x, y - 53.0, 5.0, 2.5, 0.0);
        g.fill_style(if night { "#fff3b0" } else { "#f4f1e0" });
        g.fill();
        g.circ(x, y, 3.5);
        g.blob("#4a5160", 1.2);
    } else if p.t == "tlight" {
        g.stroke_style(INK);
        g.line_width(4.0);
        g.line_cap_round();
        g.begin_path();
        g.move_to(x, y);
        g.line_to(x, y - 40.0);
        g.stroke();
        g.stroke_style("#3a3f4a");
        g.line_width(2.0);
        g.begin_path();
        g.move_to(x, y);
        g.line_to(x, y - 40.0);
        g.stroke();
        g.rr(x - 5.0, y - 60.0, 10.0, 24.0, 3.0);
        g.blob("#2b2f38", 1.5);
        for (i, (k, c)) in [('r', "#ff4a3a"), ('y', "#ffc93a"), ('g', "#4ae07a")].iter().enumerate() {
            g.circ(x, y - 55.0 + i as f64 * 7.0, 2.6);
            g.fill_style(if light == *k { c } else { "#4a4f5a" });
            g.fill();
        }
    }
}

pub fn draw_car_body(g: &mut Canvas, x: f64, y: f64, ang: f64, color: &str, kind: &str, lights: bool, braking: bool) {
    g.save();
    g.translate(x, y);
    g.rotate(ang);
    let l = match kind {
        "van" => 72.0,
        "bus" => 92.0,
        _ => 62.0,
    };
    let wd = if kind == "bus" { 36.0 } else { 32.0 };
    g.fill_style("rgba(25,20,50,0.28)");
    g.rr(-l / 2.0 + 4.0, -wd / 2.0 + 6.0, l, wd, 9.0);
    g.fill();
    g.rr(-l / 2.0, -wd / 2.0, l, wd, 9.0);
    g.blob(color, 2.0);
    g.fill_style(&shade(color, 0.25));
    g.rr(-l / 2.0 + 4.0, -wd / 2.0 + 3.0, l - 8.0, 5.0, 3.0);
    g.fill();
    if kind == "van" || kind == "bus" {
        g.rr(-l / 2.0 + 8.0, -wd / 2.0 + 4.0, l - 22.0, wd - 8.0, 4.0);
        g.blob(&shade(color, 0.12), 1.2);
        g.rr(l / 2.0 - 14.0, -wd / 2.0 + 4.0, 9.0, wd - 8.0, 3.0);
        g.blob("#2d3e57", 1.2);
        if kind == "bus" {
            g.fill_style("#2d3e57");
            for i in 0..5 {
                g.fill_rect(-l / 2.0 + 12.0 + i as f64 * 13.0, -wd / 2.0 + 1.0, 9.0, 3.0);
            }
        }
    } else {
        g.rr(-l / 2.0 + 14.0, -wd / 2.0 + 4.0, l - 26.0, wd - 8.0, 6.0);
        g.blob(&shade(color, -0.1), 1.2);
        g.rr(l / 2.0 - 23.0, -wd / 2.0 + 5.0, 10.0, wd - 10.0, 3.0);
        g.blob("#2d3e57", 1.2);
        g.rr(-l / 2.0 + 13.0, -wd / 2.0 + 6.0, 7.0, wd - 12.0, 2.0);
        g.blob("#2d3e57", 1.2);
        g.fill_style("rgba(255,255,255,0.35)");
        g.fill_rect(l / 2.0 - 21.0, -wd / 2.0 + 7.0, 2.0, wd - 14.0);
        if kind == "taxi" {
            g.rr(-6.0, -5.0, 12.0, 10.0, 2.0);
            g.blob("#fff3a0", 1.2);
        }
    }
    g.fill_style(if lights { "#fffbe0" } else { "#f5ecc0" });
    g.rr(l / 2.0 - 4.0, -wd / 2.0 + 3.0, 4.0, 7.0, 2.0);
    g.fill();
    g.rr(l / 2.0 - 4.0, wd / 2.0 - 10.0, 4.0, 7.0, 2.0);
    g.fill();
    g.fill_style(if braking { "#ff3a2a" } else { "#b8352a" });
    g.fill_rect(-l / 2.0, -wd / 2.0 + 3.0, 3.0, 6.0);
    g.fill_rect(-l / 2.0, wd / 2.0 - 9.0, 3.0, 6.0);
    g.fill_style(color);
    g.fill_rect(l / 2.0 - 22.0, -wd / 2.0 - 3.0, 4.0, 3.0);
    g.fill_rect(l / 2.0 - 22.0, wd / 2.0, 4.0, 3.0);
    g.restore();
}

// ---------- people ----------
pub const SKINS: [&str; 7] = ["#f5d3b5", "#e8b98f", "#c98d63", "#9a6440", "#6b4229", "#f0c8a0", "#d9a07a"];
pub const HAIRS: [&str; 8] = ["#2b1d14", "#4a2f1d", "#8a5a2b", "#d9b26a", "#b5482a", "#1c1c24", "#9a9a9a", "#e6e0d0"];
pub const SHIRTS: [&str; 12] = ["#e85d5d", "#5d8de8", "#f2c14e", "#6cc46c", "#b07ad9", "#f28c3a", "#4ac0c0", "#ef6fa6", "#ffffff", "#7a8a9a", "#3a5a8a", "#c9a27a"];
pub const PANTS: [&str; 7] = ["#3a4a6a", "#2b2b35", "#6a5a4a", "#4a6a8a", "#8a6a4a", "#3a3a3a", "#5a3a5a"];

#[derive(Clone, Debug, Default)]
pub struct Look {
    pub skin: &'static str,
    pub hair: &'static str,
    pub hs: &'static str,
    pub shirt: &'static str,
    pub pants: &'static str,
    pub shoes: &'static str,
    pub hat: Option<&'static str>,
    pub hat_col: &'static str,
    pub s: f64,
    pub skirt: bool,
    pub bag: Option<&'static str>,
    pub glasses: bool,
    pub hood: bool,
    pub spray: Option<&'static str>,
    pub helmet: Option<&'static str>,
    pub coat: bool,
    pub stripes: bool,
    pub stripe_col: &'static str,
    pub mask: bool,
    pub cape: bool,
    pub snack: Option<&'static str>,
}

pub fn make_look(role: &str) -> Look {
    let r = rnd;
    let mut l = Look {
        skin: pick(&SKINS),
        hair: pick(&HAIRS),
        hs: pick(&["short", "short", "long", "bun", "curly", "bald", "pony", "spiky"]),
        shirt: pick(&SHIRTS),
        pants: pick(&PANTS),
        shoes: pick(&["#2b2b35", "#f4f4f4", "#7a4a2e", "#c03a3a"]),
        hat: if r() < 0.22 { Some(pick(&["cap", "beanie", "fedora"])) } else { None },
        hat_col: pick(&["#c03a3a", "#3a5ac0", "#2b2b35", "#f2c14e", "#4a8a4a"]),
        s: 0.92 + r() * 0.16,
        skirt: r() < 0.18,
        bag: if r() < 0.25 { Some(pick(&SHIRTS)) } else { None },
        glasses: r() < 0.15,
        ..Default::default()
    };
    match role {
        "tagger" => {
            l.hood = true;
            l.shirt = pick(&["#3a3a4a", "#5a2a6a", "#2a4a3a", "#6a3a2a"]);
            l.hat = None;
            l.spray = Some(pick(&["#ff4ad0", "#4affd0", "#ffe14a", "#ff7a2a"]));
            l.skirt = false;
        }
        "scooter" => {
            l.helmet = Some(pick(&["#ff5a3a", "#3affa0", "#ffd23a", "#5a8aff"]));
            l.hat = None;
            l.skirt = false;
        }
        "pickpocket" => {
            l.hat = Some("flat");
            l.hat_col = pick(&["#5a4a3a", "#3a3a3a", "#6a5a3a"]);
            l.shirt = pick(&["#6a7a5a", "#5a5a6a", "#7a6a5a"]);
            l.skirt = false;
            l.coat = true;
        }
        "fish" => {
            l.hat = Some("rain");
            l.hat_col = "#f2c94c";
            l.shirt = pick(&["#f2c94c", "#e8e8e8"]);
            l.skirt = false;
        }
        "shoplifter" => {
            l.stripes = true;
            l.shirt = "#f4f4f4";
            l.stripe_col = "#2b2b35";
            l.mask = true;
            l.hat = Some("beanie");
            l.hat_col = "#2b2b35";
            l.skirt = false;
        }
        "magpie" => {
            l.stripes = true;
            l.shirt = "#1c1c24";
            l.stripe_col = "#f4f4f4";
            l.mask = true;
            l.hat = None;
            l.hs = "pony";
            l.hair = "#e6e0d0";
            l.cape = true;
            l.pants = "#1c1c24";
            l.skirt = false;
            l.s = 1.08;
        }
        "litter" => l.snack = Some(pick(&["#f24a4a", "#f2c94c", "#4ab0f2"])),
        _ => {}
    }
    l
}

#[derive(Clone, Copy, PartialEq)]
enum View {
    Front,
    Back,
    Side,
}

fn draw_hat(g: &mut Canvas, l: &Look, view: View, hy: f64) {
    if let Some(hc) = l.helmet {
        g.begin_path();
        g.arc(0.0, hy - 1.0, 10.0, PI, 0.0);
        g.close_path();
        g.blob(hc, 1.6);
        g.fill_style("rgba(255,255,255,0.4)");
        g.fill_rect(-5.0, hy - 8.0, 4.0, 3.0);
        return;
    }
    if l.hood {
        g.begin_path();
        g.arc(0.0, hy, 10.5, PI * 0.95, PI * 2.05);
        g.close_path();
        g.blob(&shade(l.shirt, -0.1), 1.6);
        return;
    }
    match l.hat {
        Some("cap") => {
            g.begin_path();
            g.arc(0.0, hy - 2.0, 9.0, PI, 0.0);
            g.close_path();
            g.blob(l.hat_col, 1.5);
            if view == View::Front {
                g.ell(0.0, hy - 1.0, 8.0, 2.5, 0.0);
                g.blob(&shade(l.hat_col, -0.2), 1.2);
            } else if view == View::Side {
                g.ell(8.0, hy - 2.0, 6.0, 2.0, 0.0);
                g.blob(&shade(l.hat_col, -0.2), 1.2);
            }
        }
        Some("beanie") => {
            g.begin_path();
            g.arc(0.0, hy - 1.0, 9.5, PI, 0.0);
            g.close_path();
            g.blob(l.hat_col, 1.5);
            g.fill_style(&shade(l.hat_col, -0.25));
            g.fill_rect(-9.5, hy - 3.0, 19.0, 3.0);
            g.circ(0.0, hy - 11.0, 2.5);
            g.blob(&shade(l.hat_col, 0.3), 1.0);
        }
        Some("fedora") => {
            g.ell(0.0, hy - 3.0, 13.0, 4.0, 0.0);
            g.blob(l.hat_col, 1.5);
            g.rr(-7.0, hy - 12.0, 14.0, 9.0, 3.0);
            g.blob(l.hat_col, 1.5);
            g.fill_style("#c03a3a");
            g.fill_rect(-7.0, hy - 6.0, 14.0, 2.0);
        }
        Some("flat") => {
            g.ell(if view == View::Side { 3.0 } else { 0.0 }, hy - 4.0, 10.0, 4.5, 0.0);
            g.blob(l.hat_col, 1.5);
        }
        Some("rain") => {
            g.ell(0.0, hy - 3.0, 13.0, 5.0, 0.0);
            g.blob(l.hat_col, 1.5);
            g.begin_path();
            g.arc(0.0, hy - 4.0, 8.0, PI, 0.0);
            g.blob(l.hat_col, 1.5);
        }
        _ => {}
    }
}

fn draw_hair(g: &mut Canvas, l: &Look, view: View, hy: f64, back_layer: bool) {
    let c = l.hair;
    if l.hood || l.helmet.is_some() {
        return;
    }
    if back_layer {
        if l.hs == "long" {
            g.rr(-10.0, hy - 4.0, 20.0, if view == View::Back { 18.0 } else { 15.0 }, 6.0);
            g.blob(c, 1.5);
        }
        if l.hs == "pony" && view != View::Front {
            g.ell(if view == View::Side { -9.0 } else { 0.0 }, hy + 4.0, 3.5, 7.0, 0.0);
            g.blob(c, 1.3);
        }
        return;
    }
    if l.hs == "bald" {
        if view != View::Back {
            g.ell(-3.0, hy - 6.0, 2.5, 1.5, 0.0);
            g.fill_style("rgba(255,255,255,0.4)");
            g.fill();
        }
        return;
    }
    match view {
        View::Back => {
            g.circ(0.0, hy, 8.8);
            g.blob(c, 1.5);
        }
        View::Side => {
            g.begin_path();
            g.arc(0.0, hy, 9.0, PI * 0.85, PI * 1.9);
            g.line_to(-2.0, hy - 2.0);
            g.close_path();
            g.blob(c, 1.4);
        }
        View::Front => {
            g.begin_path();
            g.arc(0.0, hy, 9.0, PI, 0.0);
            g.quad_to(4.0, hy - 4.0, 0.0, hy - 3.0);
            g.quad_to(-5.0, hy - 5.0, -9.0, hy);
            g.close_path();
            g.blob(c, 1.4);
        }
    }
    if l.hs == "bun" {
        g.circ(0.0, hy - 10.0, 4.5);
        g.blob(c, 1.4);
    }
    if l.hs == "curly" {
        for i in 0..5 {
            g.circ(-8.0 + i as f64 * 4.0, hy - 7.0 + (i as f64 - 2.0).abs(), 3.5);
            g.blob(c, 1.0);
        }
    }
    if l.hs == "spiky" {
        g.begin_path();
        for i in 0..5 {
            let i = i as f64;
            g.line_to(-8.0 + i * 4.0, hy - 7.0);
            g.line_to(-6.0 + i * 4.0, hy - 13.0);
        }
        g.line_to(9.0, hy - 6.0);
        g.close_path();
        g.blob(c, 1.2);
    }
    if l.hs == "pony" && view == View::Front {
        g.ell(9.0, hy + 3.0, 3.0, 6.0, 0.0);
        g.blob(c, 1.2);
    }
}

fn torso_fill(g: &mut Canvas, l: &Look, x: f64, y: f64, w: f64, h: f64) {
    g.rr(x, y, w, h, 5.0);
    g.blob(l.shirt, 1.6);
    if l.stripes {
        g.save();
        g.rr(x, y, w, h, 5.0);
        g.clip();
        g.fill_style(l.stripe_col);
        let mut yy = y + 3.0;
        while yy < y + h {
            g.fill_rect(x, yy, w, 2.2);
            yy += 5.0;
        }
        g.restore();
        g.rr(x, y, w, h, 5.0);
        g.line_width(1.6);
        g.stroke_style(INK);
        g.stroke();
    }
    if l.coat {
        g.fill_style(&shade(l.shirt, -0.2));
        g.fill_rect(x + w / 2.0 - 1.0, y + 2.0, 2.0, h - 3.0);
    }
}

pub fn draw_human(g: &mut Canvas, h: &Human, scale_override: Option<f64>) {
    let l = &h.look;
    let s = scale_override.unwrap_or(l.s);
    let view = match h.face {
        Face::Down => View::Front,
        Face::Up => View::Back,
        _ => View::Side,
    };
    let flip = if h.face == Face::Left { -1.0 } else { 1.0 };
    let moving = h.spd > 6.0 && h.mode != "booked";
    let ph = h.phase;
    let sw = if moving { ph.sin() } else { 0.0 };
    let bob = if moving { -(ph.cos().abs()) * 1.6 } else { 0.0 };
    let sit = h.mode == "booked";
    let tired = h.mode == "tired";
    let riding = l.helmet.is_some() && h.role == "scooter" && !sit;
    g.save();
    g.translate(h.x, h.y);
    g.ell(0.0, 0.0, 11.0 * s, 4.0 * s, 0.0);
    g.fill_style("rgba(25,20,50,0.28)");
    g.fill();
    g.scale(s * flip, s * if sit { 0.78 } else { 1.0 });
    if h.hop != 0.0 {
        g.translate(0.0, -h.hop);
    }
    if tired {
        g.rotate(if view == View::Side { 0.25 } else { 0.0 });
    }
    if riding {
        g.translate(0.0, -5.0);
    }
    let hy = -40.0 + bob;
    let leg_col = l.pants;
    let sk = l.skin;
    if l.cape && view != View::Front {
        g.begin_path();
        g.move_to(-9.0, hy + 10.0);
        g.quad_to(-16.0 - sw * 3.0, hy + 30.0, -12.0 - sw * 4.0, hy + 40.0);
        g.line_to(10.0, hy + 40.0);
        g.quad_to(12.0, hy + 26.0, 9.0, hy + 10.0);
        g.close_path();
        g.blob("#5a2a8a", 1.5);
    }
    if h.carry == Some("sack") && view != View::Back {
        let sx = if view == View::Side { -10.0 } else { 10.0 };
        g.circ(sx, hy + 14.0, 9.0);
        g.blob("#a8844f", 1.6);
        g.fill_style(INK);
        g.font(FontId::NunitoX, 9.0);
        g.text_align(Align::Center);
        g.text_baseline(Baseline::Middle);
        g.fill_text("$", sx, hy + 15.0);
    }
    if riding {
        if view == View::Side {
            g.fill_style(INK);
            g.rr(-14.0, 2.0, 28.0, 4.0, 2.0);
            g.fill();
            g.circ(-11.0, 7.0, 3.5);
            g.blob("#555", 1.0);
            g.circ(11.0, 7.0, 3.5);
            g.blob("#555", 1.0);
            g.limb(11.0, 4.0, 9.0, -26.0, 2.0, "#9aa");
            g.limb(6.0, -26.0, 12.0, -26.0, 2.0, "#9aa");
        } else {
            g.rr(-3.0, -6.0, 6.0, 16.0, 2.0);
            g.blob("#555", 1.2);
            if view == View::Front {
                g.limb(0.0, 6.0, 0.0, -26.0, 2.0, "#9aa");
                g.limb(-7.0, -26.0, 7.0, -26.0, 2.0, "#9aa");
            }
        }
    }
    draw_hair(g, l, view, hy, true);
    if view == View::Side {
        let leg_len = 16.0;
        let hip_y = -16.0 + bob;
        let a1 = if riding { 0.1 } else { sw * 0.55 };
        let a2 = if riding { -0.1 } else { -sw * 0.55 };
        let draw_leg = |g: &mut Canvas, a: f64, col: &str| {
            g.save();
            g.translate(0.0, hip_y);
            g.rotate(a);
            if l.skirt {
                g.rr(-2.5, 0.0, 5.0, leg_len, 2.0);
                g.blob(sk, 1.3);
            } else {
                g.rr(-3.0, 0.0, 6.0, leg_len, 2.5);
                g.blob(col, 1.3);
            }
            g.ell(2.0, leg_len, 4.5, 2.6, 0.0);
            g.blob(l.shoes, 1.2);
            g.restore();
        };
        draw_leg(g, a2, &shade(leg_col, -0.2));
        draw_leg(g, a1, leg_col);
        if l.skirt {
            g.begin_path();
            g.move_to(-7.0, hip_y - 3.0);
            g.line_to(8.0, hip_y - 3.0);
            g.line_to(10.0, hip_y + 6.0);
            g.line_to(-9.0, hip_y + 6.0);
            g.close_path();
            g.blob(l.pants, 1.4);
        }
    } else {
        let lift_l = if riding { 0.0 } else { sw.max(0.0) * 3.0 };
        let lift_r = if riding { 0.0 } else { (-sw).max(0.0) * 3.0 };
        let lc = if l.skirt { sk } else { leg_col };
        g.rr(-6.0, -16.0 + bob, 5.0, 16.0 - lift_l, 2.0);
        g.blob(lc, 1.3);
        g.rr(1.0, -16.0 + bob, 5.0, 16.0 - lift_r, 2.0);
        g.blob(lc, 1.3);
        g.ell(-3.5, -lift_l, 3.6, 2.4, 0.0);
        g.blob(l.shoes, 1.2);
        g.ell(3.5, -lift_r, 3.6, 2.4, 0.0);
        g.blob(l.shoes, 1.2);
        if l.skirt {
            g.begin_path();
            g.move_to(-8.0, -18.0 + bob);
            g.line_to(8.0, -18.0 + bob);
            g.line_to(10.0, -9.0 + bob);
            g.line_to(-10.0, -9.0 + bob);
            g.close_path();
            g.blob(l.pants, 1.4);
        }
    }
    let arm_col = l.shirt;
    let hold_up = h.mode == "spray";
    let hands_up = h.mode == "booked" || h.mode == "robbed";
    if view == View::Side {
        let sa = if riding { 0.9 } else { -sw * 0.6 };
        g.save();
        g.translate(0.0, -28.0 + bob);
        g.rotate(if riding { -1.1 } else { sa });
        g.limb(0.0, 0.0, 0.0, 12.0, 4.0, &shade(arm_col, -0.15));
        g.restore();
        torso_fill(g, l, -6.5, -32.0 + bob, 13.0, 18.0);
        if let Some(bag) = l.bag {
            g.rr(-10.0, -26.0 + bob, 7.0, 9.0, 2.0);
            g.blob(bag, 1.2);
        }
        g.save();
        g.translate(0.0, -28.0 + bob);
        g.rotate(if hold_up { -1.6 } else if riding { -1.1 } else { -sa });
        g.limb(0.0, 0.0, 0.0, 12.0, 4.0, arm_col);
        g.circ(0.0, 13.0, 2.4);
        g.blob(sk, 1.0);
        if let Some(sp) = l.spray {
            if h.mode == "spray" || h.role == "tagger" {
                g.rr(-2.5, 12.0, 5.0, 9.0, 1.5);
                g.blob(sp, 1.0);
            }
        }
        if h.carry == Some("fish") {
            draw_fish(g, 0.0, 16.0, 0.6, "#7fb3d5", PI / 2.0);
        }
        if h.carry == Some("wallet") {
            g.rr(-3.0, 12.0, 6.0, 5.0, 1.0);
            g.blob("#7a4a2e", 1.0);
        }
        if let (Some(sn), true) = (l.snack, h.has_snack) {
            g.rr(-3.0, 12.0, 6.0, 7.0, 1.0);
            g.blob(sn, 1.0);
        }
        g.restore();
    } else {
        let sw_a = if riding { 0.0 } else { sw * 3.0 };
        torso_fill(g, l, -8.5, -32.0 + bob, 17.0, 18.0);
        if let (Some(bag), View::Back) = (l.bag, view) {
            g.rr(-6.0, -30.0 + bob, 12.0, 13.0, 3.0);
            g.blob(bag, 1.3);
        }
        if hands_up {
            g.limb(-8.0, -29.0 + bob, -11.0, -40.0 + bob, 4.0, arm_col);
            g.limb(8.0, -29.0 + bob, 11.0, -40.0 + bob, 4.0, arm_col);
            g.circ(-11.0, -41.0 + bob, 2.4);
            g.blob(sk, 1.0);
            g.circ(11.0, -41.0 + bob, 2.4);
            g.blob(sk, 1.0);
        } else {
            g.limb(-8.0, -29.0 + bob, -10.5, -17.0 + bob + sw_a, 4.0, arm_col);
            g.limb(8.0, -29.0 + bob, if hold_up { 10.0 } else { 10.5 }, (if hold_up { -40.0 } else { -17.0 - sw_a }) + bob, 4.0, arm_col);
            g.circ(-10.5, -16.0 + bob + sw_a, 2.4);
            g.blob(sk, 1.0);
            g.circ(if hold_up { 10.0 } else { 10.5 }, (if hold_up { -41.0 } else { -16.0 - sw_a }) + bob, 2.4);
            g.blob(sk, 1.0);
            if let Some(sp) = l.spray {
                if h.role == "tagger" {
                    g.rr(if hold_up { 7.5 } else { 8.0 }, (if hold_up { -50.0 } else { -15.0 - sw_a }) + bob, 5.0, 9.0, 1.5);
                    g.blob(sp, 1.0);
                }
            }
            if h.carry == Some("fish") {
                draw_fish(g, 12.0, -12.0 + bob, 0.6, "#7fb3d5", PI / 2.0);
            }
            if h.carry == Some("wallet") {
                g.rr(8.0, -16.0 + bob, 6.0, 5.0, 1.0);
                g.blob("#7a4a2e", 1.0);
            }
            if let (Some(sn), true) = (l.snack, h.has_snack) {
                g.rr(-14.0, -18.0 + bob + sw_a, 6.0, 7.0, 1.0);
                g.blob(sn, 1.0);
            }
        }
        if l.bag.is_some() && view == View::Front {
            g.stroke_style(INK);
            g.line_width(1.2);
            g.begin_path();
            g.move_to(-7.0, -31.0 + bob);
            g.line_to(6.0, -20.0 + bob);
            g.stroke();
        }
    }
    if l.cape && view == View::Front {
        g.fill_style("#5a2a8a");
        g.fill_rect(-9.0, -32.0 + bob, 3.0, 4.0);
        g.fill_rect(6.0, -32.0 + bob, 3.0, 4.0);
    }
    if h.carry == Some("sack") && view == View::Back {
        g.circ(6.0, hy + 14.0, 9.0);
        g.blob("#a8844f", 1.6);
    }
    g.circ(if view == View::Side { 1.0 } else { 0.0 }, hy, 8.5);
    g.blob(sk, 1.6);
    if view == View::Side {
        g.circ(9.0, hy + 1.0, 2.0);
        g.blob(sk, 0.0);
        g.stroke_style(INK);
        g.line_width(1.2);
        g.begin_path();
        g.arc(9.0, hy + 1.0, 2.0, -1.2, 1.4);
        g.stroke();
    }
    draw_hair(g, l, view, hy, false);
    let angry = h.angry;
    let shocked = h.shocked > 0.0;
    if view == View::Front {
        let look = h.glance * 2.0;
        g.fill_style(INK);
        if sit {
            g.fill_rect(-4.5, hy, 3.0, 1.3);
            g.fill_rect(1.5, hy, 3.0, 1.3);
        } else {
            g.ell(-3.2 + look, hy, 1.3, if shocked { 2.0 } else { 1.6 }, 0.0);
            g.fill();
            g.ell(3.2 + look, hy, 1.3, if shocked { 2.0 } else { 1.6 }, 0.0);
            g.fill();
        }
        if angry {
            g.stroke_style(INK);
            g.line_width(1.4);
            g.begin_path();
            g.move_to(-5.5, hy - 4.0);
            g.line_to(-1.5, hy - 2.5);
            g.move_to(5.5, hy - 4.0);
            g.line_to(1.5, hy - 2.5);
            g.stroke();
        }
        g.stroke_style(INK);
        g.line_width(1.2);
        g.begin_path();
        if shocked {
            g.circ(0.0, hy + 4.5, 1.8);
            g.stroke();
        } else if sit || tired {
            g.arc(0.0, hy + 6.0, 2.5, PI * 1.15, PI * 1.85);
            g.stroke();
        } else if h.happy {
            g.arc(0.0, hy + 3.0, 2.5, 0.2, PI - 0.2);
            g.stroke();
        } else {
            g.move_to(-1.5, hy + 4.0);
            g.line_to(1.5, hy + 4.0);
            g.stroke();
        }
        if l.glasses {
            g.stroke_style(INK);
            g.line_width(1.1);
            g.circ(-3.2, hy, 2.6);
            g.stroke();
            g.circ(3.2, hy, 2.6);
            g.stroke();
        }
        if l.mask {
            g.rr(-8.5, hy - 3.0, 17.0, 5.0, 2.0);
            g.fill_style("#1c1c24");
            g.fill();
            g.circ(-3.2, hy - 0.5, 1.6);
            g.fill_style("#fff");
            g.fill();
            g.circ(3.2, hy - 0.5, 1.6);
            g.fill();
            g.fill_style(INK);
            g.circ(-3.2 + h.glance, hy - 0.5, 0.8);
            g.fill();
            g.circ(3.2 + h.glance, hy - 0.5, 0.8);
            g.fill();
        }
    } else if view == View::Side {
        g.fill_style(INK);
        g.ell(5.0, hy - 0.5, 1.2, if sit { 0.5 } else { 1.6 }, 0.0);
        g.fill();
        if angry {
            g.stroke_style(INK);
            g.line_width(1.3);
            g.begin_path();
            g.move_to(2.5, hy - 4.5);
            g.line_to(7.0, hy - 3.0);
            g.stroke();
        }
        if l.mask {
            g.rr(-1.0, hy - 3.0, 11.0, 4.5, 2.0);
            g.fill_style("#1c1c24");
            g.fill();
            g.circ(5.5, hy - 1.0, 1.5);
            g.fill_style("#fff");
            g.fill();
        }
        if l.glasses {
            g.stroke_style(INK);
            g.line_width(1.1);
            g.circ(5.0, hy - 0.5, 2.6);
            g.stroke();
        }
    }
    draw_hat(g, l, view, hy);
    g.restore();
}

// ---------- the cat (Officer Whiskers) ----------
#[derive(Clone, Copy)]
pub struct CatColors {
    pub name: &'static str,
    pub fur: &'static str,
    pub fur_d: &'static str,
    pub stripe: &'static str,
    pub cream: &'static str,
}
pub const CAP: &str = "#2747c9";
pub const CAP_D: &str = "#1a2f8a";
pub const BADGE: &str = "#ffd23f";
pub const EYE: &str = "#5ad17a";
pub const NOSE: &str = "#ff8fa3";
pub const CAT_LOOKS: [(&str, CatColors); 4] = [
    ("tabby", CatColors { name: "Tabby", fur: "#554a40", fur_d: "#2e2722", stripe: "#1f1915", cream: "#b8a793" }),
    ("ginger", CatColors { name: "Ginger", fur: "#f2973a", fur_d: "#cf7426", stripe: "#7a3812", cream: "#fff1dc" }),
    ("silver", CatColors { name: "Silver", fur: "#9aa3ad", fur_d: "#6a727d", stripe: "#3a3f47", cream: "#e8ebef" }),
    ("smoke", CatColors { name: "Smoke", fur: "#6d6a70", fur_d: "#45434a", stripe: "#24232a", cream: "#c9c6cc" }),
];
pub fn cat_look(name: &str) -> CatColors {
    CAT_LOOKS.iter().find(|(k, _)| *k == name).map(|(_, v)| *v).unwrap_or(CAT_LOOKS[0].1)
}

fn draw_cat_ears(g: &mut Canvas, cc: &CatColors, view: View, flat: bool) {
    let lift = if flat { 4.0 } else { 0.0 };
    let fl = if flat { 1.0 } else { 0.0 };
    if view == View::Side {
        g.begin_path();
        g.move_to(6.0, -24.0 + lift);
        g.line_to(5.0 - 4.0 * fl, -34.0 + lift * 1.5);
        g.line_to(12.0, -27.0 + lift);
        g.close_path();
        g.blob(cc.fur, 1.5);
        g.begin_path();
        g.move_to(7.0, -26.0 + lift);
        g.line_to(6.5 - 3.0 * fl, -31.0 + lift * 1.5);
        g.line_to(10.0, -27.0 + lift);
        g.close_path();
        g.fill_style(NOSE);
        g.fill();
    } else {
        for sx in [-1.0, 1.0] {
            g.begin_path();
            g.move_to(sx * 9.0, -26.0 + lift);
            g.line_to(sx * (8.5 + 5.0 * fl), -37.0 + lift * 1.8);
            g.line_to(sx * 2.5, -31.0 + lift * 0.5);
            g.close_path();
            g.blob(cc.fur, 1.5);
            if view == View::Front {
                g.begin_path();
                g.move_to(sx * 7.5, -28.0 + lift);
                g.line_to(sx * (8.0 + 4.0 * fl), -34.0 + lift * 1.8);
                g.line_to(sx * 4.0, -31.0 + lift * 0.5);
                g.close_path();
                g.fill_style(NOSE);
                g.fill();
            }
        }
    }
}
fn draw_cat_cap(g: &mut Canvas, view: View) {
    if view == View::Side {
        g.ell(11.0, -27.5, 8.5, 4.2, 0.0);
        g.blob(CAP, 1.6);
        g.fill_style(CAP_D);
        g.fill_rect(3.5, -27.0, 15.0, 2.5);
        g.ell(19.0, -25.0, 5.0, 1.8, 0.0);
        g.blob("#14161f", 1.2);
        g.circ(15.0, -28.5, 1.9);
        g.blob(BADGE, 1.0);
    } else {
        g.ell(0.0, -31.5, 10.5, 4.8, 0.0);
        g.blob(CAP, 1.6);
        g.fill_style(CAP_D);
        g.fill_rect(-9.0, -30.5, 18.0, 2.6);
        if view == View::Front {
            g.ell(0.0, -27.8, 8.5, 2.2, 0.0);
            g.blob("#14161f", 1.2);
            g.star5(0.0, -32.5, 3.0, 1.3);
            g.blob(BADGE, 0.9);
        }
    }
}

pub fn draw_cat(g: &mut Canvas, c: &Cat, cc: &CatColors, time: f64) {
    let view = match c.face {
        Face::Down => View::Front,
        Face::Up => View::Back,
        _ => View::Side,
    };
    let flip = if c.face == Face::Left { -1.0 } else { 1.0 };
    let ph = c.phase;
    let moving = c.spd > 8.0 && c.state == "move";
    let st = c.state;
    let z = c.z;
    g.save();
    g.translate(c.x, c.y);
    g.scale(1.3, 1.3);
    let sh = 1.0 - (z / 60.0).min(0.5);
    g.ell(0.0, 0.0, 13.0 * sh, 5.0 * sh, 0.0);
    g.fill_style("rgba(25,20,50,0.3)");
    g.fill();
    if c.zoom > 0.0 {
        g.ell(0.0, -12.0, 20.0, 16.0, 0.0);
        g.fill_style(&format!("hsla({},90%,65%,0.25)", (time * 400.0) % 360.0));
        g.fill();
    }
    g.translate(0.0, -z);
    let sx = c.sx;
    let mut sy = c.sy;
    if c.sneak && st == "move" {
        sy *= 0.84;
    }
    if view == View::Side {
        g.scale(flip * sx, sy);
    } else {
        g.scale(sx, sy);
    }
    if st == "windup" {
        g.translate((time * 60.0).sin() * 1.4, 0.0);
    }
    if c.spin != 0.0 {
        g.rotate(c.spin);
    }
    let leg = |g: &mut Canvas, x: f64, y: f64, a: f64, col: &str| {
        let len = 8.0;
        g.save();
        g.translate(x, y);
        g.rotate(a);
        g.rr(-2.4, 0.0, 4.8, len, 2.2);
        g.blob(col, 1.3);
        g.fill_style(cc.stripe);
        g.fill_rect(-2.0, 1.8, 4.0, 1.4);
        g.fill_rect(-2.0, 4.6, 4.0, 1.4);
        g.ell(0.5, len, 3.0, 2.0, 0.0);
        g.blob(cc.cream, 1.1);
        g.restore();
    };
    fn tabby(g: &mut Canvas, cc: &CatColors, cx: f64, cy: f64, rx: f64, ry: f64, draw: &dyn Fn(&mut Canvas)) {
        g.save();
        g.ell(cx, cy, rx - 0.8, ry - 0.8, 0.0);
        g.clip();
        g.stroke_style(cc.stripe);
        g.line_cap_round();
        draw(g);
        g.restore();
    }
    let tail_rings = |g: &mut Canvas, path: &dyn Fn(&mut Canvas), w: f64| {
        g.stroke_style(cc.stripe);
        g.line_width(w);
        g.line_cap_butt();
        g.set_line_dash(&[2.4, 3.6], 0.0);
        path(g);
        g.stroke();
        g.set_line_dash(&[], 0.0);
        g.line_cap_round();
    };
    let tail_sw = (time * if c.alert { 9.0 } else { 3.0 } + c.seed).sin() * if moving { 3.0 } else { 6.0 };
    let flat_ears = c.sneak || st == "windup";
    let blink = (time * 1.3 + c.seed).sin() > 0.985;
    let eye_col = if c.dizzy > 0.0 { "#ffd23f" } else { EYE };
    if view == View::Side {
        let (tx, ty) = (-11.0, -11.0);
        let pounce_lift = if st == "pounce" { -12.0 } else { 0.0 };
        let tail_path = |g: &mut Canvas| {
            g.begin_path();
            g.move_to(tx, ty);
            g.bezier_to(tx - 10.0, ty - 2.0, tx - 12.0 + tail_sw * 0.4, ty - 14.0, tx - 6.0 + tail_sw, ty - 22.0 - pounce_lift);
        };
        g.line_cap_round();
        tail_path(g);
        g.stroke_style(INK);
        g.line_width(7.5);
        g.stroke();
        tail_path(g);
        g.stroke_style(cc.fur);
        g.line_width(4.8);
        g.stroke();
        tail_rings(g, &tail_path, 4.8);
        let stride = if moving { ph.sin() * if c.sprinting { 0.75 } else { 0.5 } } else { 0.0 };
        let air = st == "pounce";
        leg(g, -8.0, -7.0, if air { 1.1 } else { -stride }, cc.fur_d);
        leg(g, 8.0, -7.0, if air { -1.1 } else { stride }, cc.fur_d);
        g.ell(0.0, -11.0, 13.0, 7.6, 0.0);
        g.blob(cc.fur, 1.7);
        g.ell(1.0, -7.5, 8.0, 3.2, 0.0);
        g.fill_style(cc.cream);
        g.fill();
        tabby(g, cc, 0.0, -11.0, 13.0, 7.6, &|g| {
            g.line_width(3.0);
            g.begin_path();
            g.move_to(-12.0, -17.5);
            g.quad_to(0.0, -19.5, 10.0, -17.5);
            g.stroke();
            g.line_width(2.4);
            for ox in [-10.0, -5.5, -1.0, 3.5] {
                g.begin_path();
                g.move_to(ox - 1.0, -19.0);
                g.quad_to(ox + 2.2, -14.0, ox + 0.5, -9.5);
                g.stroke();
            }
        });
        leg(g, -6.0, -7.0, if air { 1.2 } else { stride }, cc.fur);
        leg(g, 9.5, -7.0, if air { -1.2 } else { -stride }, cc.fur);
        g.rr(5.5, -18.0, 4.0, 9.0, 2.0);
        g.blob(CAP, 1.2);
        g.star5(9.0, -10.5, 2.8, 1.2);
        g.blob(BADGE, 0.8);
        draw_cat_ears(g, cc, View::Side, flat_ears);
        g.circ(11.0, -19.0, 9.4);
        g.blob(cc.fur, 1.7);
        g.stroke_style(cc.stripe);
        g.line_width(1.6);
        g.line_cap_round();
        for (x1, y1, x2, y2) in [(6.5, -21.0, 9.5, -20.0), (6.0, -18.0, 9.0, -17.5), (5.5, -15.0, 8.5, -15.0)] {
            g.begin_path();
            g.move_to(x1, y1);
            g.line_to(x2, y2);
            g.stroke();
        }
        g.ell(16.0, -16.5, 4.4, 3.2, 0.0);
        g.fill_style(cc.cream);
        g.fill();
        g.begin_path();
        g.move_to(19.6, -18.8);
        g.line_to(18.0, -17.0);
        g.line_to(17.0, -19.0);
        g.close_path();
        g.fill_style(NOSE);
        g.fill();
        if blink || c.happy_t > 0.0 {
            g.stroke_style(INK);
            g.line_width(1.4);
            g.begin_path();
            g.arc(13.5, -20.0, 2.2, PI * 1.1, PI * 1.9);
            g.stroke();
        } else {
            g.ell(13.5, -20.5, 3.1, 3.7, 0.0);
            g.blob("#fff", 1.1);
            g.ell(14.2, -20.5, 2.3, 3.0, 0.0);
            g.fill_style(eye_col);
            g.fill();
            g.ell(14.5, -20.5, 1.0, 2.5, 0.0);
            g.fill_style(INK);
            g.fill();
            g.circ(13.6, -21.8, 0.9);
            g.fill_style("#fff");
            g.fill();
        }
        g.stroke_style(INK);
        g.line_width(0.9);
        g.begin_path();
        for a in [-0.25f64, 0.0, 0.25] {
            g.move_to(17.0, -16.5);
            g.line_to(17.0 + a.cos() * 9.0, -16.5 + a.sin() * 4.0);
        }
        g.stroke();
        draw_cat_cap(g, View::Side);
    } else {
        let back = view == View::Back;
        let stride = if moving { ph.sin() } else { 0.0 };
        let tail_path = |g: &mut Canvas| {
            g.begin_path();
            if back {
                g.move_to(0.0, -8.0);
                g.bezier_to(tail_sw, -18.0, 6.0 + tail_sw, -26.0, 2.0 + tail_sw * 1.2, -32.0);
            } else {
                g.move_to(7.0, -6.0);
                g.bezier_to(14.0, -6.0, 16.0 + tail_sw * 0.5, -14.0, 13.0 + tail_sw, -22.0);
            }
        };
        g.line_cap_round();
        let draw_tail = |g: &mut Canvas| {
            tail_path(g);
            g.stroke_style(INK);
            g.line_width(7.5);
            g.stroke();
            tail_path(g);
            g.stroke_style(cc.fur);
            g.line_width(4.8);
            g.stroke();
            tail_rings(g, &tail_path, 4.8);
        };
        if !back {
            draw_tail(g);
        }
        g.ell(-6.0, -2.0 - stride.max(0.0) * 2.0, 3.4, 2.4, 0.0);
        g.blob(cc.cream, 1.2);
        g.ell(6.0, -2.0 - (-stride).max(0.0) * 2.0, 3.4, 2.4, 0.0);
        g.blob(cc.cream, 1.2);
        let bry = if st == "pounce" { 11.0 } else { 9.2 };
        g.ell(0.0, -11.0, 9.5, bry, 0.0);
        g.blob(cc.fur, 1.7);
        if back {
            tabby(g, cc, 0.0, -11.0, 9.5, bry, &|g| {
                g.line_width(2.8);
                g.begin_path();
                g.move_to(0.0, -20.0);
                g.line_to(0.0, -3.0);
                g.stroke();
                g.line_width(2.3);
                for oy in [-17.0, -12.5, -8.0, -3.5] {
                    g.begin_path();
                    g.move_to(-10.0, oy + 1.5);
                    g.quad_to(-4.0, oy - 1.0, 0.0, oy + 1.0);
                    g.quad_to(4.0, oy - 1.0, 10.0, oy + 1.5);
                    g.stroke();
                }
            });
        } else {
            tabby(g, cc, 0.0, -11.0, 9.5, bry, &|g| {
                g.line_width(2.2);
                for oy in [-15.0, -10.5, -6.0] {
                    for sx2 in [-1.0, 1.0] {
                        g.begin_path();
                        g.move_to(sx2 * 10.0, oy);
                        g.quad_to(sx2 * 7.0, oy - 1.5, sx2 * 5.5, oy + 1.0);
                        g.stroke();
                    }
                }
            });
            g.ell(0.0, -9.0, 5.5, 6.0, 0.0);
            g.fill_style(cc.cream);
            g.fill();
        }
        if back {
            draw_tail(g);
        }
        if !back {
            g.ell(-3.8, -1.5 - (-stride).max(0.0) * 2.5, 3.0, 2.4, 0.0);
            g.blob(cc.cream, 1.2);
            g.ell(3.8, -1.5 - stride.max(0.0) * 2.5, 3.0, 2.4, 0.0);
            g.blob(cc.cream, 1.2);
            g.rr(-6.0, -19.0, 12.0, 3.4, 1.5);
            g.blob(CAP, 1.1);
            g.star5(0.0, -15.5, 3.0, 1.3);
            g.blob(BADGE, 0.8);
        }
        draw_cat_ears(g, cc, view, flat_ears);
        g.circ(0.0, -23.0, 11.2);
        g.blob(cc.fur, 1.7);
        if back {
            tabby(g, cc, 0.0, -23.0, 9.6, 9.6, &|g| {
                g.line_width(2.2);
                for ox in [-4.5, 0.0, 4.5] {
                    g.begin_path();
                    g.move_to(ox, -28.0);
                    g.line_to(ox * 0.9, -19.0);
                    g.stroke();
                }
                for sx2 in [-1.0, 1.0] {
                    g.begin_path();
                    g.move_to(sx2 * 9.5, -23.0);
                    g.line_to(sx2 * 7.0, -22.0);
                    g.move_to(sx2 * 9.5, -19.5);
                    g.line_to(sx2 * 7.0, -19.0);
                    g.stroke();
                }
            });
        } else {
            g.stroke_style(cc.stripe);
            g.line_cap_round();
            g.line_width(1.5);
            g.begin_path();
            g.move_to(-1.6, -27.6);
            g.line_to(-0.9, -25.6);
            g.move_to(1.6, -27.6);
            g.line_to(0.9, -25.6);
            g.stroke();
            g.line_width(1.7);
            for sx2 in [-1.0, 1.0] {
                g.begin_path();
                g.move_to(sx2 * 9.2, -24.0);
                g.line_to(sx2 * 7.2, -23.2);
                g.move_to(sx2 * 9.4, -21.2);
                g.line_to(sx2 * 7.0, -20.8);
                g.stroke();
            }
            g.ell(0.0, -19.5, 5.8, 3.8, 0.0);
            g.fill_style(cc.cream);
            g.fill();
            for sx2 in [-1.0, 1.0] {
                let ex = sx2 * 4.4;
                let ey = -24.0;
                if blink || c.happy_t > 0.0 {
                    g.stroke_style(INK);
                    g.line_width(1.4);
                    g.begin_path();
                    g.arc(ex, ey + 1.0, 2.4, PI * 1.1, PI * 1.9);
                    g.stroke();
                } else {
                    g.ell(ex, ey, 3.3, 3.9, 0.0);
                    g.blob("#fff", 1.1);
                    g.ell(ex + 0.3, ey, 2.5, 3.2, 0.0);
                    g.fill_style(eye_col);
                    g.fill();
                    g.ell(ex + 0.3, ey, 1.0, 2.7, 0.0);
                    g.fill_style(INK);
                    g.fill();
                    g.circ(ex - 0.7, ey - 1.4, 0.95);
                    g.fill_style("#fff");
                    g.fill();
                }
            }
            g.begin_path();
            g.move_to(-1.5, -21.0);
            g.line_to(1.5, -21.0);
            g.line_to(0.0, -19.4);
            g.close_path();
            g.fill_style(NOSE);
            g.fill();
            g.stroke_style(INK);
            g.line_width(1.0);
            g.begin_path();
            g.move_to(0.0, -19.4);
            g.quad_to(-1.5, -17.5, -3.0, -18.4);
            g.move_to(0.0, -19.4);
            g.quad_to(1.5, -17.5, 3.0, -18.4);
            g.stroke();
            g.line_width(0.9);
            g.begin_path();
            for sx2 in [-1.0, 1.0] {
                for a in [-0.2f64, 0.05, 0.3] {
                    g.move_to(sx2 * 4.5, -19.5);
                    g.line_to(sx2 * (4.5 + a.cos() * 10.0), -19.5 + a.sin() * 4.0);
                }
            }
            g.stroke();
        }
        draw_cat_cap(g, view);
    }
    g.restore();
}

pub fn draw_hidden_cat(g: &mut Canvas, c: &Cat, cc: &CatColors, time: f64, kind: u8) {
    let blink = (time * 1.7).sin() > 0.95;
    g.save();
    g.translate(c.x, c.y - if kind == 1 { 14.0 } else { 8.0 });
    for sx in [-1.0, 1.0] {
        if blink {
            g.stroke_style("#ffd23f");
            g.line_width(1.5);
            g.begin_path();
            g.move_to(sx * 5.0 - 2.5, 0.0);
            g.line_to(sx * 5.0 + 2.5, 0.0);
            g.stroke();
        } else {
            g.ell(sx * 5.0, 0.0, 2.6, 3.0, 0.0);
            g.fill_style("#d6ff7a");
            g.fill();
            g.ell(sx * 5.0, 0.0, 0.8, 2.4, 0.0);
            g.fill_style(INK);
            g.fill();
        }
    }
    if kind == 1 {
        for s in [-1.0, 1.0] {
            g.begin_path();
            g.move_to(s * 9.0, -6.0);
            g.line_to(s * 7.0, -13.0);
            g.line_to(s * 3.0, -7.0);
            g.close_path();
            g.blob(cc.fur, 1.2);
        }
        g.ell(0.0, -7.0, 7.0, 3.0, 0.0);
        g.blob(CAP, 1.2);
    }
    g.restore();
}

pub fn draw_pigeon(g: &mut Canvas, p: &Pigeon, time: f64) {
    g.save();
    g.translate(p.x, p.y);
    if p.z > 0.0 {
        g.ell(0.0, 0.0, 5.0, 2.0, 0.0);
        g.fill_style("rgba(25,20,50,0.2)");
        g.fill();
    }
    g.translate(0.0, -p.z - 4.0);
    g.scale(if p.vx < 0.0 { -1.0 } else { 1.0 }, 1.0);
    let flap = if p.z > 0.0 { (time * 40.0 + p.seed).sin() * 6.0 } else { 0.0 };
    if p.z > 0.0 {
        g.begin_path();
        g.move_to(-2.0, -1.0);
        g.line_to(-6.0, -6.0 - flap);
        g.line_to(3.0, -2.0);
        g.close_path();
        g.blob("#8a92a8", 1.0);
    }
    g.ell(0.0, 0.0, 5.5, 3.6, 0.0);
    g.blob("#9aa2b8", 1.2);
    let peck = if p.z == 0.0 && (time * 6.0 + p.seed).sin() > 0.6 { 2.0 } else { 0.0 };
    g.circ(4.5, -2.5 + peck, 2.6);
    g.blob("#7a8298", 1.1);
    g.fill_style("#6fd1a0");
    g.fill_rect(2.5, -0.5 + peck * 0.5, 3.0, 1.4);
    g.fill_style("#f2a03a");
    g.fill_rect(6.8, -2.5 + peck, 2.0, 1.0);
    if p.z > 0.0 {
        g.begin_path();
        g.move_to(-2.0, -1.0);
        g.line_to(-4.0, -7.0 + flap);
        g.line_to(3.0, -2.0);
        g.close_path();
        g.blob("#a8b0c4", 1.0);
    }
    g.restore();
}

pub struct Litter {
    pub id: u32,
    pub x: f64,
    pub y: f64,
    pub rot: f64,
    pub kind: i64,
    pub col: &'static str,
    pub gone: bool,
}
pub fn draw_litter(g: &mut Canvas, l: &Litter) {
    g.save();
    g.translate(l.x, l.y);
    g.rotate(l.rot);
    if l.kind == 0 {
        g.rr(-5.0, -3.5, 10.0, 7.0, 1.5);
        g.blob(l.col, 1.2);
        g.fill_style("#fff");
        g.fill_rect(-2.0, -1.0, 4.0, 2.0);
    } else if l.kind == 1 {
        g.begin_path();
        g.move_to(-5.0, -4.0);
        g.line_to(5.0, -3.0);
        g.line_to(4.0, 4.0);
        g.line_to(-4.0, 3.0);
        g.close_path();
        g.blob("#f4f4f4", 1.2);
    } else {
        g.rr(-3.0, -6.0, 6.0, 12.0, 2.0);
        g.blob(l.col, 1.2);
    }
    g.restore();
}
