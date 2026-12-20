//! Procedural city, ported from 02_world.js. Seeded generation uses the same mulberry32
//! call order as the HTML build, so a shift's map layout matches the web version.

use crate::util::*;

pub mod tl {
    pub const WALL: u8 = 0;
    pub const SIDE: u8 = 1;
    pub const ROAD: u8 = 2;
    pub const CROSS: u8 = 3;
    pub const GRASS: u8 = 4;
    pub const PLAZA: u8 = 5;
    pub const ALLEY: u8 = 6;
    pub const BLDG: u8 = 7;
    pub const WATER: u8 = 8;
    pub const PATH: u8 = 9;
    pub const PIER: u8 = 10;
    pub const LOT: u8 = 11;
    pub const ISECT: u8 = 12;
}
use tl::*;

pub const NBX: i32 = 4;
pub const NBY: i32 = 3;
pub const BS: i32 = 11;
pub const RW: i32 = 2;
pub const SHOP_NAMES: [&str; 16] = [
    "BAKERY", "BOOKS", "GROCER", "TOYS", "CAFE", "FLOWERS", "PHARMACY", "ARCADE", "DELI", "HATS", "RECORDS", "YARN", "NOODLES", "BIKES", "PIZZA", "TEA",
];
pub const BLDG_COLORS: [&str; 10] = ["#e8836b", "#f0b85a", "#7fb7d6", "#b79ad6", "#e9a3b8", "#9fcf8a", "#f2d17a", "#d98c5f", "#8fc9c0", "#c4a57f"];
pub const ROOF_COLORS: [&str; 6] = ["#8a4f4a", "#5b6475", "#6d5a8a", "#4f7a6a", "#9a6a3a", "#7a4a5f"];

pub struct Theme {
    pub blocks: [&'static str; 12],
    pub fixed: bool,
    pub homes: f64,
    pub towers: f64,
    pub grass: &'static str,
    pub jewel: bool,
}
pub fn theme(name: &str) -> Theme {
    match name {
        "maple" => Theme { blocks: ["bldg", "park", "bldg", "bldg", "bldg", "plaza", "park", "bldg", "bldg", "bldg", "lot", "bldg"], fixed: false, homes: 0.6, towers: 0.0, grass: "#8cc866", jewel: false },
        "market" => Theme { blocks: ["market", "bldg", "market", "bldg", "bldg", "plaza", "bldg", "park", "bldg", "market", "bldg", "lot"], fixed: false, homes: 0.15, towers: 0.0, grass: "#86c45e", jewel: false },
        "harbor" => Theme { blocks: ["bldg", "fishmarket", "bldg", "park", "bldg", "bldg", "fishmarket", "bldg", "pier", "pier", "pier", "pier"], fixed: true, homes: 0.25, towers: 0.0, grass: "#90c060", jewel: false },
        "downtown" => Theme { blocks: ["bldg", "bldg", "lot", "bldg", "plaza", "bldg", "bldg", "park", "bldg", "lot", "bldg", "bldg"], fixed: false, homes: 0.0, towers: 0.45, grass: "#5f9a4c", jewel: false },
        "heist" => Theme { blocks: ["bldg", "lot", "bldg", "park", "bldg", "plaza", "bldg", "bldg", "bldg", "bldg", "lot", "bldg"], fixed: false, homes: 0.0, towers: 0.4, grass: "#5f9a4c", jewel: true },
        _ => Theme { blocks: ["bldg", "park", "market", "bldg", "bldg", "plaza", "bldg", "fishmarket", "lot", "bldg", "bldg", "park"], fixed: false, homes: 0.3, towers: 0.0, grass: "#88c462", jewel: false },
    }
}

#[derive(Clone, Debug, Default)]
pub struct Prop {
    pub t: &'static str,
    pub tx: i32,
    pub ty: i32,
    pub x: f64,
    pub y: f64,
    pub w: i32,
    pub h: i32,
    pub solid: u8,
    pub hide: u8,
    pub tall: bool,
    pub rot: f64,
    pub size: f64,
    pub color: String,
    pub goods: i32,
    pub hue: f64,
    pub small: bool,
    pub flip: bool,
    pub axis: char,
}

#[derive(Clone, Debug)]
pub struct Building {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub color: &'static str,
    pub roof: &'static str,
    pub kind: &'static str,
    pub seed: u32,
    pub alarm: f64,
    pub door: (i32, i32),
    pub sign: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Profile {
    Lawful,
    Scooter,
    Jay,
    Flee,
}

pub struct Circle {
    pub x: f64,
    pub y: f64,
    pub r: f64,
}
pub struct Pt {
    pub x: f64,
    pub y: f64,
}
pub struct Window {
    pub x: f64,
    pub y: f64,
    pub lit: bool,
}

pub struct World {
    pub theme_name: String,
    pub theme: Theme,
    r: Mulberry32,
    pub w: i32,
    pub h: i32,
    pub t: Vec<u8>,
    pub solid: Vec<u8>,
    pub hide: Vec<u8>,
    pub cross: Vec<u8>,
    pub props: Vec<Prop>,
    pub tall: Vec<usize>,
    pub circles: Vec<Circle>,
    pub buildings: Vec<Building>,
    pub stalls: Vec<usize>,
    pub lamps: Vec<usize>,
    pub windows: Vec<Window>,
    pub vroads: Vec<i32>,
    pub hroads: Vec<i32>,
    pub isects: Vec<(i32, i32)>,
    pub exits: Vec<(i32, i32)>,
    pub pigeon_spots: Vec<Pt>,
    pub fountains: Vec<Pt>,
    pub block_types: Vec<&'static str>,
    pub shops: Vec<usize>,
    pub jewel: Option<usize>,
    pub exit_dist: Vec<i16>,
    pub ped_tiles: Vec<(i32, i32)>,
    pub side_tiles: Vec<(i32, i32)>,
}

impl World {
    pub fn new(theme_name: &str, seed: u32) -> World {
        let w = 2 + NBX * BS + (NBX - 1) * RW;
        let h = 2 + NBY * BS + (NBY - 1) * RW;
        let n = (w * h) as usize;
        let mut wd = World {
            theme_name: theme_name.to_string(),
            theme: theme(theme_name),
            r: Mulberry32::new(seed),
            w,
            h,
            t: vec![WALL; n],
            solid: vec![0; n],
            hide: vec![0; n],
            cross: vec![0; n],
            props: vec![],
            tall: vec![],
            circles: vec![],
            buildings: vec![],
            stalls: vec![],
            lamps: vec![],
            windows: vec![],
            vroads: vec![],
            hroads: vec![],
            isects: vec![],
            exits: vec![],
            pigeon_spots: vec![],
            fountains: vec![],
            block_types: vec![],
            shops: vec![],
            jewel: None,
            exit_dist: vec![],
            ped_tiles: vec![],
            side_tiles: vec![],
        };
        wd.gen();
        wd
    }
    fn r(&mut self) -> f64 {
        self.r.next()
    }
    pub fn idx(&self, x: i32, y: i32) -> usize {
        (y * self.w + x) as usize
    }
    pub fn inb(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }
    pub fn tile(&self, x: i32, y: i32) -> u8 {
        if self.inb(x, y) {
            self.t[self.idx(x, y)]
        } else {
            WALL
        }
    }
    fn set(&mut self, x: i32, y: i32, v: u8) {
        if self.inb(x, y) {
            let i = self.idx(x, y);
            self.t[i] = v;
        }
    }
    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, v: u8) {
        for j in y..y + h {
            for i in x..x + w {
                self.set(i, j, v);
            }
        }
    }
    pub fn walk(&self, x: i32, y: i32) -> bool {
        self.inb(x, y) && self.solid[self.idx(x, y)] == 0
    }
    pub fn tile_at(&self, px: f64, py: f64) -> u8 {
        self.tile((px / T).floor() as i32, (py / T).floor() as i32)
    }

    fn gen(&mut self) {
        let mut blocks: Vec<&'static str> = self.theme.blocks.to_vec();
        if !self.theme.fixed {
            let mut r = self.r.clone();
            shuffle_with(&mut blocks, &mut || r.next());
            self.r = r;
        }
        self.block_types = blocks.clone();
        for j in 0..NBY {
            for i in 0..NBX {
                self.gen_block(i, j, blocks[(j * NBX + i) as usize]);
            }
        }
        for i in 0..NBX - 1 {
            self.vroads.push(1 + (i + 1) * BS + i * RW);
        }
        for j in 0..NBY - 1 {
            self.hroads.push(1 + (j + 1) * BS + j * RW);
        }
        let (vr, hr) = (self.vroads.clone(), self.hroads.clone());
        for &cx in &vr {
            for y in 0..self.h {
                self.set(cx, y, ROAD);
                self.set(cx + 1, y, ROAD);
            }
        }
        for &cy in &hr {
            for x in 0..self.w {
                for yy in [cy, cy + 1] {
                    let v = if vr.iter().any(|&c| x == c || x == c + 1) { ISECT } else { ROAD };
                    self.set(x, yy, v);
                }
            }
        }
        for &cx in &vr {
            for &cy in &hr {
                self.isects.push((cx, cy));
                for (x, y) in [(cx, cy - 1), (cx + 1, cy - 1), (cx, cy + 2), (cx + 1, cy + 2)] {
                    self.set(x, y, CROSS);
                    let k = self.idx(x, y);
                    self.cross[k] = 1;
                }
                for (x, y) in [(cx - 1, cy), (cx - 1, cy + 1), (cx + 2, cy), (cx + 2, cy + 1)] {
                    self.set(x, y, CROSS);
                    let k = self.idx(x, y);
                    self.cross[k] = 2;
                }
            }
        }
        for &cx in &vr {
            for j in 0..NBY {
                let y = 1 + j * (BS + RW) + 5;
                for x in [cx, cx + 1] {
                    self.set(x, y, CROSS);
                    let k = self.idx(x, y);
                    self.cross[k] = 1;
                }
            }
        }
        for &cy in &hr {
            for i in 0..NBX {
                let x = 1 + i * (BS + RW) + 5;
                for y in [cy, cy + 1] {
                    self.set(x, y, CROSS);
                    let k = self.idx(x, y);
                    self.cross[k] = 2;
                }
            }
        }
        for &cx in &vr {
            for y in [0, self.h - 1] {
                for x in [cx, cx + 1] {
                    self.exits.push((x, y));
                }
            }
        }
        for &cy in &hr {
            for x in [0, self.w - 1] {
                for y in [cy, cy + 1] {
                    self.exits.push((x, y));
                }
            }
        }
        if self.theme_name == "harbor" {
            for x in 0..self.w {
                if self.tile(x, self.h - 1) == WALL {
                    self.set(x, self.h - 1, WATER);
                }
            }
        }
        for i in 0..self.t.len() {
            let t = self.t[i];
            if t == WALL || t == BLDG || t == WATER {
                self.solid[i] = 2;
            }
        }
        for pi in 0..self.props.len() {
            let p = self.props[pi].clone();
            if p.solid > 0 {
                for j in 0..p.h.max(1) {
                    for i in 0..p.w.max(1) {
                        let k = self.idx(p.tx + i, p.ty + j);
                        self.solid[k] = self.solid[k].max(p.solid);
                    }
                }
            }
            if p.hide > 0 {
                let k = self.idx(p.tx, p.ty);
                self.hide[k] = p.hide;
            }
        }
        self.gen_street_furniture();
        self.assign_buildings();
        let ex: Vec<(i32, i32)> = self.exits.clone();
        self.exit_dist = self.bfs(&ex);
        for y in 0..self.h {
            for x in 0..self.w {
                let t = self.tile(x, y);
                if self.walk(x, y) && self.hide[self.idx(x, y)] == 0 && matches!(t, SIDE | PLAZA | PATH | ALLEY | PIER | LOT | GRASS) {
                    self.ped_tiles.push((x, y));
                }
            }
        }
        self.side_tiles = self.ped_tiles.iter().copied().filter(|&(x, y)| matches!(self.tile(x, y), SIDE | PLAZA)).collect();
    }

    fn add_prop(&mut self, p: Prop) -> usize {
        let tall = p.tall;
        self.props.push(p);
        let i = self.props.len() - 1;
        if tall {
            self.tall.push(i);
        }
        i
    }
    fn p(&mut self, t: &'static str, x: i32, y: i32, f: impl FnOnce(&mut Prop)) -> usize {
        let mut p = Prop { t, tx: x, ty: y, x: (x as f64 + 0.5) * T, y: (y as f64 + 0.5) * T, size: 0.0, ..Default::default() };
        f(&mut p);
        self.add_prop(p)
    }
    fn has_prop_at(&self, x: i32, y: i32) -> bool {
        self.props.iter().any(|p| p.tx == x && p.ty == y)
    }

    fn gen_block(&mut self, i: i32, j: i32, kind: &'static str) {
        let x0 = 1 + i * (BS + RW);
        let y0 = 1 + j * (BS + RW);
        let ix = x0 + 1;
        let iy = y0 + 1;
        self.fill(x0, y0, BS, BS, SIDE);
        match kind {
            "bldg" => {
                for ry in [iy, iy + 5] {
                    let mut x = 0;
                    while x < 9 {
                        let rem = 9 - x;
                        if x > 0 && rem >= 3 && self.r() < 0.2 {
                            self.fill(ix + x, ry, 1, 4, ALLEY);
                            x += 1;
                            continue;
                        }
                        let mut w = rem.min(2 + (self.r() * 3.0).floor() as i32);
                        if rem - w == 1 {
                            w = if w < 4 { w + 1 } else { w - 1 };
                        }
                        self.add_building(ix + x, ry, w, 4);
                        x += w;
                    }
                    if ry == iy {
                        self.fill(ix, iy + 4, 9, 1, ALLEY);
                    }
                }
                for x in 0..9 {
                    let rr = self.r();
                    if rr < 0.22 {
                        let rot = self.r() * 0.4 - 0.2;
                        let size = 0.8 + self.r() * 0.3;
                        self.p("box", ix + x, iy + 4, |p| {
                            p.hide = 1;
                            p.rot = rot;
                            p.size = size;
                        });
                    } else if rr < 0.36 {
                        let c = pick(&["#3f7a52", "#2f5f8a", "#6b5a3a"]);
                        self.p("dumpster", ix + x, iy + 4, |p| p.color = c.to_string());
                    } else if rr < 0.44 {
                        self.p("bin", ix + x, iy + 4, |_| {});
                    }
                }
            }
            "park" | "plaza" | "market" | "fishmarket" => {
                let is_park = kind == "park";
                self.fill(ix, iy, 9, 9, if is_park { GRASS } else { PLAZA });
                if is_park {
                    self.fill(ix, iy + 4, 9, 1, PATH);
                    self.fill(ix + 4, iy, 1, 9, PATH);
                }
                let cxp = (ix as f64 + 4.5) * T;
                let cyp = (iy as f64 + 4.5) * T;
                let pond = is_park && self.r() < 0.5;
                if pond {
                    let qx = ix + if self.r() < 0.5 { 1 } else { 6 };
                    let qy = iy + if self.r() < 0.5 { 1 } else { 6 };
                    self.fill(qx, qy, 2, 2, WATER);
                    self.fill(ix + 3, iy + 3, 3, 3, PATH);
                    self.p("flowerbed", ix + 4, iy + 4, |p| p.solid = 1);
                } else {
                    if is_park {
                        self.fill(ix + 3, iy + 3, 3, 3, PATH);
                    }
                    self.p("fountain", ix + 4, iy + 4, |p| p.solid = 1);
                    self.fountains.push(Pt { x: cxp, y: cyp });
                    self.circles.push(Circle { x: cxp, y: cyp, r: 34.0 });
                }
                let px = cxp + (self.r() - 0.5) * 3.0 * T;
                self.pigeon_spots.push(Pt { x: px, y: cyp + T * 2.0 });
                if is_park {
                    for _ in 0..40 {
                        let x = ix + (self.r() * 9.0).floor() as i32;
                        let y = iy + (self.r() * 9.0).floor() as i32;
                        if self.tile(x, y) != GRASS {
                            continue;
                        }
                        if self.has_prop_at(x, y) {
                            continue;
                        }
                        let rr = self.r();
                        if rr < 0.4 {
                            let size = 0.85 + self.r() * 0.35;
                            let hue = self.r();
                            self.p("tree", x, y, |p| {
                                p.tall = true;
                                p.solid = 2;
                                p.size = size;
                                p.hue = hue;
                            });
                        } else if rr < 0.75 {
                            let size = 0.8 + self.r() * 0.3;
                            self.p("bush", x, y, |p| {
                                p.hide = 2;
                                p.size = size;
                            });
                        } else if rr < 0.85 {
                            self.p("flowers", x, y, |_| {});
                        }
                    }
                    for (x, y) in [(ix + 2, iy + 3), (ix + 6, iy + 5), (ix + 3, iy + 6)] {
                        if self.tile(x, y) == GRASS && !self.has_prop_at(x, y) {
                            self.p("bench", x, y, |p| p.solid = 1);
                        }
                    }
                } else {
                    for (x, y) in [(ix, iy), (ix + 8, iy), (ix, iy + 8), (ix + 8, iy + 8)] {
                        self.p("planter", x, y, |p| {
                            p.hide = 2;
                            p.size = 1.0;
                        });
                    }
                    if kind == "plaza" {
                        for (x, y) in [(ix + 2, iy + 2), (ix + 6, iy + 2), (ix + 2, iy + 6), (ix + 6, iy + 6)] {
                            self.p("bench", x, y, |p| p.solid = 1);
                        }
                        for (x, y) in [(ix + 4, iy + 1), (ix + 4, iy + 7), (ix + 1, iy + 4), (ix + 7, iy + 4)] {
                            let hue = self.r();
                            self.p("tree", x, y, |p| {
                                p.tall = true;
                                p.solid = 2;
                                p.size = 0.8;
                                p.hue = hue;
                            });
                        }
                    } else {
                        let k = if kind == "fishmarket" { "fishstall" } else { "stall" };
                        for (x, y) in [(ix + 1, iy + 1), (ix + 5, iy + 1), (ix + 1, iy + 7), (ix + 5, iy + 7)] {
                            let c = pick(&["#e94e4e", "#3b8fd9", "#f2a93b", "#4fb06d", "#c05fd0"]);
                            let goods = (self.r() * 4.0).floor() as i32;
                            let si = self.p(k, x, y, |p| {
                                p.w = 3;
                                p.h = 1;
                                p.solid = 1;
                                p.color = c.to_string();
                                p.goods = goods;
                                p.x = (x as f64 + 1.5) * T;
                                p.y = (y as f64 + 0.5) * T;
                            });
                            self.stalls.push(si);
                        }
                        self.p("crate", ix + 4, iy + 1, |p| p.hide = 1);
                        self.p("crate", ix + 4, iy + 7, |p| p.hide = 1);
                    }
                }
            }
            "lot" => {
                self.fill(ix, iy, 9, 9, LOT);
                for yy in [iy, iy + 7] {
                    for x in 0..9 {
                        if self.r() < 0.75 {
                            let c = pick(&["#d94b4b", "#3e7bd6", "#f2c14e", "#e8e8e8", "#5aa06a", "#8a5ad6", "#333a44"]);
                            self.p("parked", ix + x, yy, |p| {
                                p.h = 2;
                                p.solid = 1;
                                p.color = c.to_string();
                                p.flip = yy != iy;
                                p.y = (yy as f64 + 1.0) * T;
                            });
                        }
                    }
                }
                self.p("booth", ix + 4, iy + 4, |p| p.solid = 1);
                self.p("box", ix + 1, iy + 4, |p| {
                    p.hide = 1;
                    p.size = 0.9;
                });
                self.p("bush", ix + 7, iy + 4, |p| {
                    p.hide = 2;
                    p.size = 0.9;
                });
            }
            "pier" => {
                self.fill(x0, y0, BS, BS, WATER);
                self.fill(x0, y0, BS, 1, SIDE);
                self.fill(x0, y0 + 1, BS, 3, PIER);
                for fx in [ix + 1, ix + 4, ix + 7] {
                    self.fill(fx, iy + 3, 1, 6, PIER);
                }
                for _ in 0..6 {
                    let x = ix + (self.r() * 9.0).floor() as i32;
                    let y = iy + (self.r() * 2.0).floor() as i32;
                    if !self.has_prop_at(x, y) {
                        let k = if self.r() < 0.6 { "crate" } else { "box" };
                        self.p(k, x, y, |p| {
                            p.hide = 1;
                            p.size = 0.9;
                        });
                    }
                }
                for fx in [ix + 1, ix + 4, ix + 7] {
                    self.p("bollard", fx, iy + 8, |_| {});
                }
                self.pigeon_spots.push(Pt { x: (ix as f64 + 4.5) * T, y: (iy as f64 + 1.0) * T });
            }
            _ => {}
        }
    }

    fn add_building(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let color = pick(&BLDG_COLORS);
        let roof = pick(&ROOF_COLORS);
        let seed = (self.r() * 1e9).floor() as u32;
        self.fill(x, y, w, h, BLDG);
        self.buildings.push(Building { x, y, w, h, color, roof, kind: "home", seed, alarm: 0.0, door: (x + w / 2, y + h), sign: None });
    }

    fn assign_buildings(&mut self) {
        let mut bs: Vec<usize> = (0..self.buildings.len()).filter(|&i| self.walk(self.buildings[i].door.0, self.buildings[i].door.1)).collect();
        let mut r = self.r.clone();
        shuffle_with(&mut bs, &mut || r.next());
        let mut names: Vec<&str> = SHOP_NAMES.to_vec();
        shuffle_with(&mut names, &mut || r.next());
        self.r = r;
        let mut ni = 0usize;
        let towers = self.theme.towers;
        let homes = self.theme.homes;
        for &b in &bs {
            let roll = self.r();
            let bw = self.buildings[b].w;
            if towers > 0.0 && roll < towers && bw >= 3 {
                self.buildings[b].kind = "tower";
            } else if roll < homes {
                self.buildings[b].kind = "home";
            } else {
                self.buildings[b].kind = "shop";
                self.buildings[b].sign = Some(names[ni % names.len()].to_string());
                ni += 1;
            }
        }
        let mut shops: Vec<usize> = bs.iter().copied().filter(|&b| self.buildings[b].kind == "shop").collect();
        for &b in &bs {
            if shops.len() >= 6 {
                break;
            }
            if self.buildings[b].kind != "shop" {
                self.buildings[b].kind = "shop";
                self.buildings[b].sign = Some(names[ni % names.len()].to_string());
                ni += 1;
                shops.push(b);
            }
        }
        if self.theme_name == "harbor" || self.theme_name == "patrol" {
            if let Some(&b) = shops.iter().find(|&&s| self.buildings[s].w >= 2) {
                self.buildings[b].kind = "fish";
                self.buildings[b].sign = Some("FISH".into());
            }
        }
        if self.theme_name == "downtown" || self.theme_name == "heist" {
            if let Some(&b) = bs.iter().find(|&&s| self.buildings[s].w >= 3 && self.buildings[s].kind != "jewel") {
                self.buildings[b].kind = "bank";
                self.buildings[b].sign = Some("BANK".into());
            }
        }
        if self.theme.jewel {
            let cx = self.w as f64 / 2.0;
            let cy = self.h as f64 / 2.0;
            let mut cand: Vec<usize> = bs.iter().copied().filter(|&b| self.buildings[b].kind != "bank" && self.buildings[b].w >= 3).collect();
            cand.sort_by(|&a, &b| {
                let (ba, bb) = (&self.buildings[a], &self.buildings[b]);
                dist2(ba.x as f64, ba.y as f64, cx, cy).partial_cmp(&dist2(bb.x as f64, bb.y as f64, cx, cy)).unwrap()
            });
            if let Some(&jb) = cand.first().or(bs.first()) {
                self.buildings[jb].kind = "jewel";
                self.buildings[jb].sign = Some("GEMS".into());
                self.jewel = Some(jb);
            }
        }
        self.shops = (0..self.buildings.len())
            .filter(|&i| {
                let b = &self.buildings[i];
                matches!(b.kind, "shop" | "fish" | "bank" | "jewel") && self.walk(b.door.0, b.door.1)
            })
            .collect();
        for bi in 0..self.buildings.len() {
            let b = self.buildings[bi].clone();
            let fy = (b.y + b.h) as f64 * T;
            for k in 0..b.w {
                if b.x + k != b.door.0 {
                    let lit = self.r() < 0.6;
                    self.windows.push(Window { x: ((b.x + k) as f64 + 0.5) * T, y: fy - 34.0, lit });
                }
            }
        }
    }

    fn gen_street_furniture(&mut self) {
        for y in 0..self.h {
            for x in 0..self.w {
                if self.tile(x, y) != SIDE {
                    continue;
                }
                let mut rd: Option<(i32, i32)> = None;
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let t = self.tile(x + dx, y + dy);
                    if t == ROAD || t == CROSS {
                        rd = Some((dx, dy));
                        break;
                    }
                }
                let Some(rd) = rd else { continue };
                let along = if rd.0 != 0 { y } else { x };
                let px = (x as f64 + 0.5) * T + rd.0 as f64 * 17.0;
                let py = (y as f64 + 0.5) * T + rd.1 as f64 * 17.0;
                if along % 5 == 2 && self.tile(x + rd.0, y + rd.1) == ROAD {
                    let i = self.add_prop(Prop { t: "lamp", tx: x, ty: y, x: px, y: py, tall: true, ..Default::default() });
                    self.lamps.push(i);
                } else if self.r() < 0.12 && self.tile(x + rd.0, y + rd.1) == ROAD {
                    let k = pick(&["bin", "hydrant", "mailbox", "bin", "tree"]);
                    if k == "tree" {
                        let hue = self.r();
                        self.add_prop(Prop { t: "tree", tx: x, ty: y, x: px, y: py, tall: true, size: 0.62, hue, small: true, ..Default::default() });
                        self.circles.push(Circle { x: px, y: py, r: 6.0 });
                    } else {
                        self.add_prop(Prop { t: k, tx: x, ty: y, x: px, y: py, ..Default::default() });
                        self.circles.push(Circle { x: px, y: py, r: 7.0 });
                    }
                }
            }
        }
        for &(cx, cy) in &self.isects.clone() {
            for (x, y, ax) in [(cx - 1, cy - 1, 'h'), (cx + 2, cy + 2, 'h'), (cx + 2, cy - 1, 'v'), (cx - 1, cy + 2, 'v')] {
                let px = (x as f64 + 0.5) * T + if x < cx { 14.0 } else { -14.0 };
                let py = (y as f64 + 0.5) * T + if y < cy { 14.0 } else { -14.0 };
                self.add_prop(Prop { t: "tlight", tx: x, ty: y, x: px, y: py, tall: true, axis: ax, ..Default::default() });
            }
        }
    }

    pub fn bfs(&self, sources: &[(i32, i32)]) -> Vec<i16> {
        let (w, h) = (self.w as usize, self.h as usize);
        let mut d = vec![32000i16; w * h];
        let mut q: Vec<usize> = Vec::with_capacity(w * h);
        for &(x, y) in sources {
            if !self.inb(x, y) {
                continue;
            }
            let k = self.idx(x, y);
            if d[k] == 0 {
                continue;
            }
            d[k] = 0;
            q.push(k);
        }
        let mut qh = 0;
        while qh < q.len() {
            let k = q[qh];
            qh += 1;
            let (x, y) = (k % w, k / w);
            let nd = d[k] + 1;
            let visit = |n: usize, d: &mut Vec<i16>, q: &mut Vec<usize>| {
                if self.solid[n] == 0 && d[n] > nd {
                    d[n] = nd;
                    q.push(n);
                }
            };
            if x > 0 {
                visit(k - 1, &mut d, &mut q);
            }
            if x < w - 1 {
                visit(k + 1, &mut d, &mut q);
            }
            if y > 0 {
                visit(k - w, &mut d, &mut q);
            }
            if y < h - 1 {
                visit(k + w, &mut d, &mut q);
            }
        }
        d
    }

    pub fn cost(&self, profile: Profile, x: i32, y: i32) -> f64 {
        let k = self.idx(x, y);
        let t = self.t[k];
        let mut c = match t {
            SIDE | PLAZA | PATH | PIER => 1.0,
            CROSS => 1.0,
            ALLEY => {
                if profile == Profile::Flee {
                    1.0
                } else {
                    1.5
                }
            }
            LOT => 1.4,
            GRASS => {
                if profile == Profile::Scooter {
                    6.0
                } else {
                    1.8
                }
            }
            ROAD => match profile {
                Profile::Lawful => 60.0,
                Profile::Scooter => 40.0,
                Profile::Jay => 0.6,
                Profile::Flee => 1.1,
            },
            ISECT => match profile {
                Profile::Lawful => 60.0,
                Profile::Scooter => 40.0,
                _ => 2.0,
            },
            _ => 2.0,
        };
        if self.hide[k] > 0 {
            c += if profile == Profile::Flee { 0.5 } else { 3.0 };
        }
        c
    }

    pub fn astar(&self, sx: i32, sy: i32, gx: i32, gy: i32, profile: Profile) -> Option<Vec<(i32, i32)>> {
        if !self.walk(gx, gy) || !self.inb(sx, sy) {
            return None;
        }
        use std::cmp::Ordering;
        use std::collections::BinaryHeap;
        #[derive(PartialEq)]
        struct N(f64, usize, u64);
        impl Eq for N {}
        impl PartialOrd for N {
            fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
                Some(self.cmp(o))
            }
        }
        impl Ord for N {
            fn cmp(&self, o: &Self) -> Ordering {
                o.0.partial_cmp(&self.0).unwrap_or(Ordering::Equal).then(o.2.cmp(&self.2))
            }
        }
        let w = self.w;
        let n = (w * self.h) as usize;
        let mut g = vec![1e9f64; n];
        let mut from = vec![-1i64; n];
        let mut closed = vec![false; n];
        let mut heap = BinaryHeap::new();
        let hfn = |x: i32, y: i32| {
            let dx = (x - gx).abs() as f64;
            let dy = (y - gy).abs() as f64;
            (dx + dy) + (1.414 - 2.0) * dx.min(dy)
        };
        let s = (sy * w + sx) as usize;
        let goal = (gy * w + gx) as usize;
        g[s] = 0.0;
        let mut seq = 0u64;
        heap.push(N(hfn(sx, sy), s, seq));
        let mut it = 0;
        while let Some(N(_, k, _)) = heap.pop() {
            it += 1;
            if it > 6000 {
                break;
            }
            if k == goal {
                break;
            }
            if closed[k] {
                continue;
            }
            closed[k] = true;
            let x = (k as i32) % w;
            let y = (k as i32) / w;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = x + dx;
                    let ny = y + dy;
                    if !self.walk(nx, ny) {
                        continue;
                    }
                    if dx != 0 && dy != 0 && (!self.walk(x + dx, y) || !self.walk(x, y + dy)) {
                        continue;
                    }
                    let nk = (ny * w + nx) as usize;
                    if closed[nk] {
                        continue;
                    }
                    let ng = g[k] + self.cost(profile, nx, ny) * if dx != 0 && dy != 0 { 1.414 } else { 1.0 };
                    if ng < g[nk] {
                        g[nk] = ng;
                        from[nk] = k as i64;
                        seq += 1;
                        heap.push(N(ng + hfn(nx, ny), nk, seq));
                    }
                }
            }
        }
        if from[goal] == -1 && goal != s {
            return None;
        }
        let mut path = vec![];
        let mut k = goal as i64;
        while k != -1 && k as usize != s {
            path.push(((k as i32) % w, (k as i32) / w));
            k = from[k as usize];
        }
        path.reverse();
        Some(path)
    }

    pub fn los(&self, ax: f64, ay: f64, bx: f64, by: f64) -> bool {
        let d = (bx - ax).hypot(by - ay);
        let n = (d / 14.0).ceil() as i32;
        for i in 1..n {
            let f = i as f64 / n as f64;
            let t = self.tile_at(ax + (bx - ax) * f, ay + (by - ay) * f);
            if t == BLDG || t == WALL {
                return false;
            }
        }
        true
    }

    pub fn random_ped_tile(&self, near: Option<(f64, f64)>, min_d: f64, max_d: f64, filter: Option<&dyn Fn(i32, i32) -> bool>) -> (i32, i32) {
        for _ in 0..80 {
            let (x, y) = pick(&self.ped_tiles);
            if let Some((nx, ny)) = near {
                let d = ((x as f64 + 0.5) * T - nx).hypot((y as f64 + 0.5) * T - ny);
                if d < min_d || d > max_d {
                    continue;
                }
            }
            if let Some(f) = filter {
                if !f(x, y) {
                    continue;
                }
            }
            return (x, y);
        }
        pick(&self.ped_tiles)
    }

    /// Push a circle out of solid tiles; ignore_low lets pounces fly over benches.
    pub fn collide(&self, ex: &mut f64, ey: &mut f64, r: f64, ignore_low: bool) -> bool {
        let x0 = ((*ex - r) / T).floor() as i32;
        let x1 = ((*ex + r) / T).floor() as i32;
        let y0 = ((*ey - r) / T).floor() as i32;
        let y1 = ((*ey + r) / T).floor() as i32;
        let mut hit = false;
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                let s = if self.inb(tx, ty) { self.solid[self.idx(tx, ty)] } else { 2 };
                if s == 0 || (ignore_low && s == 1) {
                    continue;
                }
                let (tx0, ty0) = (tx as f64 * T, ty as f64 * T);
                let cx = clamp(*ex, tx0, tx0 + T);
                let cy = clamp(*ey, ty0, ty0 + T);
                let dx = *ex - cx;
                let dy = *ey - cy;
                let d2 = dx * dx + dy * dy;
                if d2 < r * r {
                    hit = true;
                    if d2 < 0.0001 {
                        let l = *ex - tx0;
                        let rr = tx0 + T - *ex;
                        let u = *ey - ty0;
                        let b = ty0 + T - *ey;
                        let m = l.min(rr).min(u).min(b);
                        if m == l {
                            *ex = tx0 - r;
                        } else if m == rr {
                            *ex = tx0 + T + r;
                        } else if m == u {
                            *ey = ty0 - r;
                        } else {
                            *ey = ty0 + T + r;
                        }
                    } else {
                        let d = d2.sqrt();
                        let p = (r - d) / d;
                        *ex += dx * p;
                        *ey += dy * p;
                    }
                }
            }
        }
        if !ignore_low {
            for c in &self.circles {
                let dx = *ex - c.x;
                let dy = *ey - c.y;
                let rr = r + c.r;
                let d2 = dx * dx + dy * dy;
                if d2 < rr * rr && d2 > 0.0001 {
                    let d = d2.sqrt();
                    let p = (rr - d) / d;
                    *ex += dx * p;
                    *ey += dy * p;
                    hit = true;
                }
            }
        }
        hit
    }
}
