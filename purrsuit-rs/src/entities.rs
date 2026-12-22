//! Cat, people, cars and pigeons, ported from 04_entities.js.

use crate::art::{make_look, Look};
use crate::game::Game;
use crate::util::*;
use crate::world::{tl, Profile};

pub struct CrimeInfo {
    pub name: &'static str,
    pub desc: &'static str,
    pub pts: f64,
    pub minor: bool,
    pub run: f64,
    pub drain: f64,
    pub boss: bool,
}
pub const CRIMES: [(&str, CrimeInfo); 8] = [
    ("litter", CrimeInfo { name: "Litterbug", desc: "Drops wrappers on the pavement. Look for someone snacking who suddenly glances around.", pts: 100.0, minor: true, run: 105.0, drain: 0.16, boss: false }),
    ("jay", CrimeInfo { name: "Jaywalker", desc: "Strolls across the road away from the zebra crossings. Cars have to slam the brakes.", pts: 100.0, minor: true, run: 110.0, drain: 0.16, boss: false }),
    ("tagger", CrimeInfo { name: "Spray Tagger", desc: "Hoodie, spray can, shop walls. Catch them mid-spray for an In-the-Act bonus.", pts: 200.0, minor: true, run: 125.0, drain: 0.13, boss: false }),
    ("scooter", CrimeInfo { name: "Pavement Scooter", desc: "Zooms along the sidewalk scaring people. Very fast but turns wide: cut them off and pounce.", pts: 200.0, minor: true, run: 182.0, drain: 0.0, boss: false }),
    ("pickpocket", CrimeInfo { name: "Pickpocket", desc: "Flat cap, long coat. Tails a shopper, lifts a wallet, then walks off calmly. Reports give a search circle.", pts: 300.0, minor: false, run: 140.0, drain: 0.1, boss: false }),
    ("fish", CrimeInfo { name: "Fish Snatcher", desc: "Yellow rain hat. Grabs fish from market stalls and bolts. An insult to every cat.", pts: 300.0, minor: false, run: 135.0, drain: 0.11, boss: false }),
    ("shoplifter", CrimeInfo { name: "Shoplifter", desc: "Striped shirt, mask, sack. Slips into a shop and runs out with the alarm ringing.", pts: 400.0, minor: false, run: 150.0, drain: 0.09, boss: false }),
    ("magpie", CrimeInfo { name: "The Magpie", desc: "Jewel thief. Smoke bombs, marbles, a cape. Has never been caught. Until tonight.", pts: 2500.0, minor: false, run: 168.0, drain: 0.075, boss: true }),
];
pub fn crime(role: &str) -> Option<&'static CrimeInfo> {
    CRIMES.iter().find(|(k, _)| *k == role).map(|(_, v)| v)
}

pub mod says {
    pub const CAUGHT_MINOR: [&str; 5] = ["Okay, okay!", "Sorry, officer!", "It was an accident!", "I'll pick it up!", "A cat cop?!"];
    pub const CAUGHT_MAJOR: [&str; 5] = ["Curses!", "Not the claws!", "I want my lawyer!", "Outsmarted by a cat...", "Fine, fine!"];
    pub const WRONG: [&str; 4] = ["Hey!", "What did I do?!", "Rude!", "Ow, my groceries!"];
    pub const FLEE: [&str; 5] = ["Uh oh!", "Gotta go!", "Cop!", "Scram!", "Nope!"];
    pub const ROBBED: [&str; 4] = ["My wallet!", "Thief!", "Stop them!", "Help!"];
    pub const REFORM: [&str; 3] = ["My bad!", "Won't happen again", "Bin it!"];
}

#[derive(Clone)]
pub struct Bubble {
    pub text: String,
    pub t: f64,
    pub col: Option<&'static str>,
}

pub struct Trail {
    pub x: f64,
    pub y: f64,
    pub l: f64,
}

pub struct Cat {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub r: f64,
    pub face: Face,
    pub ang: f64,
    pub state: &'static str,
    pub st: f64,
    pub stamina: f64,
    pub focus: f64,
    pub pcd: f64,
    pub mcd: f64,
    pub hidden: u8,
    pub hide_t: f64,
    pub sneak: bool,
    pub sprinting: bool,
    pub exhausted: bool,
    pub noise: f64,
    pub dizzy: f64,
    pub slip: f64,
    pub zoom: f64,
    pub spin: f64,
    pub sx: f64,
    pub sy: f64,
    pub z: f64,
    pub phase: f64,
    pub spd: f64,
    pub seed: f64,
    pub step_acc: f64,
    pub buffer: f64,
    pub happy_t: f64,
    pub pdx: f64,
    pub pdy: f64,
    pub pdur: f64,
    pub trail: Vec<Trail>,
    pub alert: bool,
    pub bubble: Option<Bubble>,
}

impl Cat {
    pub fn new(x: f64, y: f64) -> Cat {
        Cat {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            r: 11.0,
            face: Face::Right,
            ang: 0.0,
            state: "move",
            st: 0.0,
            stamina: 1.0,
            focus: 1.0,
            pcd: 0.0,
            mcd: 0.0,
            hidden: 0,
            hide_t: 0.0,
            sneak: false,
            sprinting: false,
            exhausted: false,
            noise: 0.0,
            dizzy: 0.0,
            slip: 0.0,
            zoom: 0.0,
            spin: 0.0,
            sx: 1.0,
            sy: 1.0,
            z: 0.0,
            phase: 0.0,
            spd: 0.0,
            seed: rand1(10.0),
            step_acc: 0.0,
            buffer: 0.0,
            happy_t: 0.0,
            pdx: 1.0,
            pdy: 0.0,
            pdur: 0.28,
            trail: vec![],
            alert: false,
            bubble: None,
        }
    }

    pub fn update(&mut self, g: &mut Game, dt: f64) {
        let s = g.stats();
        let ax = g.input.axis();
        self.pcd -= dt;
        self.mcd -= dt;
        self.dizzy -= dt;
        self.slip -= dt;
        self.zoom -= dt;
        self.happy_t -= dt;
        if g.input.tap_pounce() {
            self.buffer = 0.15;
        } else {
            self.buffer -= dt;
        }
        self.sneak = g.input.act_sneak();
        let want_sprint = g.input.act_sprint() && ax.2 > 0.1;
        if self.slip > 0.0 {
            self.spin += dt * 14.0;
        } else {
            self.spin = approach(self.spin % TAU, 0.0, dt * 20.0);
        }
        match self.state {
            "move" => {
                let mut max = s.speed * if self.sneak { 0.5 } else { 1.0 };
                self.sprinting = want_sprint && !self.sneak && ((self.stamina > 0.0 && !self.exhausted) || self.zoom > 0.0);
                if self.sprinting {
                    max *= s.sprint_mul;
                }
                if self.zoom > 0.0 {
                    max *= 1.28;
                }
                if g.in_smoke(self.x, self.y) {
                    max *= 0.6;
                }
                if self.dizzy > 0.0 {
                    max = 0.0;
                }
                let accel = if self.slip > 0.0 { 260.0 } else { 2300.0 };
                let tx = ax.0 * max;
                let ty = ax.1 * max;
                let dvx = tx - self.vx;
                let dvy = ty - self.vy;
                let dl = dvx.hypot(dvy);
                let step = accel * dt;
                if dl <= step {
                    self.vx = tx;
                    self.vy = ty;
                } else {
                    self.vx += dvx / dl * step;
                    self.vy += dvy / dl * step;
                }
                if ax.2 > 0.15 && self.dizzy <= 0.0 {
                    self.ang = ax.1.atan2(ax.0);
                    self.face = face_from_angle(self.ang);
                }
                if self.sprinting && self.zoom <= 0.0 {
                    self.stamina -= dt * s.drain;
                    if self.stamina <= 0.0 {
                        self.stamina = 0.0;
                        self.exhausted = true;
                    }
                } else {
                    self.stamina = (self.stamina + dt * if self.sneak { 0.42 } else { 0.3 }).min(1.0);
                    if self.stamina > 0.35 {
                        self.exhausted = false;
                    }
                }
                if self.buffer > 0.0 && self.pcd <= 0.0 && self.dizzy <= 0.0 {
                    self.start_pounce(g, ax);
                }
                if g.input.tap_meow() && self.mcd <= 0.0 && self.dizzy <= 0.0 {
                    g.meow(self);
                }
            }
            "windup" => {
                self.st -= dt;
                self.vx *= 0.7;
                self.vy *= 0.7;
                if self.st <= 0.0 {
                    self.state = "pounce";
                    self.st = self.pdur;
                    let sp = s.pdist / self.pdur;
                    self.vx = self.pdx * sp;
                    self.vy = self.pdy * sp;
                    if self.face == Face::Up || self.face == Face::Down {
                        self.sx = 0.78;
                        self.sy = 1.3;
                    } else {
                        self.sx = 1.32;
                        self.sy = 0.78;
                    }
                    g.sound.play("pounce", None);
                    g.add_noise(self, self.x, self.y, 3.0 * T);
                }
            }
            "pounce" => {
                self.st -= dt;
                let t = 1.0 - self.st / self.pdur;
                self.z = (PI * clamp(t, 0.0, 1.0)).sin() * 18.0;
                self.trail.push(Trail { x: self.x, y: self.y - self.z, l: 0.25 });
                if self.st <= 0.0 {
                    self.land(g);
                }
            }
            "land" => {
                self.st -= dt;
                self.vx *= 0.75;
                self.vy *= 0.75;
                if self.st <= 0.0 {
                    self.state = "move";
                }
            }
            "qte" => {
                self.vx = 0.0;
                self.vy = 0.0;
            }
            _ => {}
        }
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        let air = self.state == "pounce";
        let (mut x, mut y) = (self.x, self.y);
        let hit = g.world.collide(&mut x, &mut y, self.r, air);
        self.x = x;
        self.y = y;
        if hit && air {
            self.land(g);
        }
        if !air {
            let (mut x, mut y) = (self.x, self.y);
            g.push_from_cars(&mut x, &mut y, self.r);
            self.x = x;
            self.y = y;
        }
        for tr in self.trail.iter_mut() {
            tr.l -= dt;
        }
        self.trail.retain(|t| t.l > 0.0);
        self.spd = self.vx.hypot(self.vy);
        self.phase += self.spd * dt * 0.11;
        self.sx += (1.0 - self.sx) * (dt * 10.0).min(1.0);
        self.sy += (1.0 - self.sy) * (dt * 10.0).min(1.0);
        let w = &g.world;
        let tx = (self.x / T).floor() as i32;
        let ty = (self.y / T).floor() as i32;
        let hk = if w.inb(tx, ty) { w.hide[w.idx(tx, ty)] } else { 0 };
        if hk > 0 && self.state == "move" && self.spd < 20.0 {
            self.hide_t += dt;
            if self.hide_t > 0.25 && self.hidden == 0 {
                self.hidden = hk;
                g.on_hide();
            }
        } else {
            self.hide_t = 0.0;
            self.hidden = 0;
        }
        self.noise = if self.hidden > 0 {
            0.0
        } else if self.sprinting {
            5.0 * T
        } else if self.sneak {
            0.6 * T
        } else if self.spd > 20.0 {
            2.4 * T
        } else {
            0.0
        };
        if self.state == "move" && self.spd > 20.0 {
            self.step_acc += self.spd * dt;
            if self.step_acc > if self.sprinting { 34.0 } else { 44.0 } {
                self.step_acc = 0.0;
                if !self.sneak {
                    g.sound.play("step", None);
                }
                if self.sprinting {
                    g.fx.dust(self.x - self.vx * 0.04, self.y, 2);
                }
            }
        }
        if self.zoom > 0.0 && rnd() < 0.6 {
            let c = format!("hsl({},90%,65%)", rand1(360.0));
            g.fx.spark(self.x + rand(-6.0, 6.0), self.y - rand(4.0, 20.0), c);
        }
    }

    fn start_pounce(&mut self, g: &mut Game, ax: (f64, f64, f64)) {
        let s = g.stats();
        self.buffer = 0.0;
        let mut a = if ax.2 > 0.2 { ax.1.atan2(ax.0) } else { self.ang };
        let sp = s.pdist / self.pdur;
        let mut best: Option<usize> = None;
        let mut best_score = 1e9;
        for (i, h) in g.humans.iter().enumerate() {
            if !h.catchable() || !(h.guilty && h.flag > 0) {
                continue;
            }
            let d = dist(self.x, self.y, h.x, h.y);
            if d > s.pdist * 1.35 {
                continue;
            }
            let ah = (h.y - self.y).atan2(h.x - self.x);
            let dd = ang_diff(a, ah).abs();
            if dd > 0.65 {
                continue;
            }
            let sc = dd * 120.0 + d * 0.3;
            if sc < best_score {
                best_score = sc;
                best = Some(i);
            }
        }
        if let Some(bi) = best {
            let b = &g.humans[bi];
            let tp = dist(self.x, self.y, b.x, b.y) / sp + 0.1;
            let px = b.x + b.vx * tp;
            let py = b.y + b.vy * tp;
            a = (py - self.y).atan2(px - self.x);
        }
        self.ang = a;
        self.face = face_from_angle(a);
        self.pdx = a.cos();
        self.pdy = a.sin();
        self.state = "windup";
        self.st = 0.1;
        if self.face == Face::Up || self.face == Face::Down {
            self.sx = 1.2;
            self.sy = 0.8;
        } else {
            self.sx = 0.85;
            self.sy = 0.82;
        }
        g.sound.play("windup", None);
        self.hidden = 0;
        self.hide_t = 0.0;
    }

    pub fn land(&mut self, g: &mut Game) {
        self.state = "land";
        self.st = 0.12;
        self.z = 0.0;
        self.pcd = g.stats().pcd;
        if self.face == Face::Up || self.face == Face::Down {
            self.sx = 1.25;
            self.sy = 0.8;
        } else {
            self.sx = 1.2;
            self.sy = 0.82;
        }
        g.fx.dust(self.x, self.y, 7);
        g.sound.play("land", None);
        g.add_noise(self, self.x, self.y, 3.5 * T);
    }
}

#[derive(Clone, Copy, Default)]
pub struct Ping {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub t: f64,
}

#[derive(Default)]
pub struct Human {
    pub id: u32,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub r: f64,
    pub role: &'static str,
    pub look: Look,
    pub face: Face,
    pub ang: f64,
    pub phase: f64,
    pub spd: f64,
    pub mode: &'static str,
    pub path: Option<Vec<(i32, i32)>>,
    pub pi: usize,
    pub idle: f64,
    pub timer: f64,
    pub aware: f64,
    pub guilty: bool,
    pub flag: u8,
    pub ping: Option<Ping>,
    pub lost: f64,
    pub seen_t: f64,
    pub plan: &'static str,
    pub crime_t: f64,
    pub walk: f64,
    pub info: Option<&'static CrimeInfo>,
    pub run: f64,
    pub stamina: f64,
    pub stun: f64,
    pub hop: f64,
    pub hop_v: f64,
    pub bubble: Option<Bubble>,
    pub dead: bool,
    pub off: (f64, f64),
    pub stuck: f64,
    pub has_snack: bool,
    pub hearts: i32,
    /// hearts the Magpie starts with (3, or 4 in the rematch)
    pub max_hearts: i32,
    pub profile: Option<Profile>,
    pub juke: f64,
    pub smoke_cd: f64,
    pub marble_cd: f64,
    pub alerted_once: bool,
    pub inside: bool,
    pub carry: Option<&'static str>,
    pub offense_at: Option<(f64, f64, f64)>,
    pub label: String,
    pub shocked: f64,
    pub angry: bool,
    pub happy: bool,
    pub glance: f64,
    pub glance_t: f64,
    pub repath: f64,
    pub victim: Option<u32>,
    pub shop: Option<usize>,
    pub stall: Option<usize>,
    pub wall: Option<(i32, i32)>,
    pub gr: Option<usize>,
    pub litter_ref: Option<u32>,
    pub cross_plan: Vec<(i32, i32)>,
    pub flee_t: f64,
    pub flee_next: f64,
    pub flee_target: Option<(f64, f64)>,
    pub lay_low: bool,
    pub boost: f64,
    pub reformed: f64,
}

impl Default for Face {
    fn default() -> Self {
        Face::Down
    }
}

impl Human {
    pub fn new(id: u32, x: f64, y: f64, role: &'static str) -> Human {
        let info = crime(role);
        let mut h = Human {
            id,
            x,
            y,
            r: 10.0,
            role,
            look: make_look(role),
            face: Face::Down,
            ang: PI / 2.0,
            phase: rand1(10.0),
            mode: "walk",
            idle: rand(0.0, 1.5),
            plan: "wander",
            crime_t: rand(4.0, 9.0),
            walk: if role == "scooter" { 112.0 } else { rand(50.0, 68.0) },
            info,
            run: info.map(|i| i.run).unwrap_or(120.0),
            stamina: 1.0,
            off: (rand(-9.0, 9.0), rand(-9.0, 9.0)),
            has_snack: role == "litter",
            hearts: if role == "magpie" { 3 } else { 1 },
            max_hearts: if role == "magpie" { 3 } else { 1 },
            profile: Some(if role == "scooter" { Profile::Scooter } else { Profile::Lawful }),
            smoke_cd: 3.0,
            marble_cd: 4.0,
            ..Default::default()
        };
        if role == "scooter" {
            h.guilty = true;
            h.walk = 115.0;
        }
        h
    }
    pub fn is_offender(&self) -> bool {
        self.role != "civ"
    }
    pub fn catchable(&self) -> bool {
        !self.dead && !self.inside && self.mode != "booked" && self.mode != "reform"
    }
    pub fn say(&mut self, text: &str, t: f64, col: Option<&'static str>) {
        self.bubble = Some(Bubble { text: text.to_string(), t, col });
    }
    pub fn tile(&self) -> (i32, i32) {
        ((self.x / T).floor() as i32, (self.y / T).floor() as i32)
    }
    pub fn hop_up(&mut self, v: f64) {
        if self.hop <= 0.01 {
            self.hop_v = v;
        }
    }
    fn name(&self) -> &'static str {
        self.info.map(|i| i.name).unwrap_or("Suspect")
    }

    pub fn new_dest(&mut self, g: &Game, min_d: f64, max_d: f64) {
        let w = &g.world;
        let mut tgt = None;
        if self.role == "scooter" {
            for _ in 0..30 {
                let t = pick(&w.side_tiles);
                let d = ((t.0 as f64 + 0.5) * T - self.x).hypot((t.1 as f64 + 0.5) * T - self.y);
                if d > min_d && d < max_d {
                    tgt = Some(t);
                    break;
                }
            }
        }
        let tgt = tgt.unwrap_or_else(|| w.random_ped_tile(Some((self.x, self.y)), min_d, max_d, None));
        self.go_to(g, tgt.0, tgt.1, None);
    }
    pub fn go_to(&mut self, g: &Game, tx: i32, ty: i32, profile: Option<Profile>) -> bool {
        let (sx, sy) = self.tile();
        self.path = g.world.astar(sx, sy, tx, ty, profile.or(self.profile).unwrap_or(Profile::Lawful));
        self.pi = 0;
        self.path.is_some()
    }
    fn steer(&mut self, nx: f64, ny: f64, speed: f64, dt: f64, accel: f64) {
        let tx = nx * speed;
        let ty = ny * speed;
        let dvx = tx - self.vx;
        let dvy = ty - self.vy;
        let dl = dvx.hypot(dvy);
        let st = accel * dt;
        if dl <= st {
            self.vx = tx;
            self.vy = ty;
        } else {
            self.vx += dvx / dl * st;
            self.vy += dvy / dl * st;
        }
    }
    fn follow_path(&mut self, dt: f64, speed: f64, accel: f64) -> bool {
        let len = self.path.as_ref().map(|p| p.len()).unwrap_or(0);
        if self.path.is_none() || self.pi >= len {
            self.steer(0.0, 0.0, 0.0, dt, 900.0);
            return true;
        }
        let (tx, ty) = self.path.as_ref().unwrap()[self.pi];
        let last = self.pi == len - 1;
        let cx = (tx as f64 + 0.5) * T + if last { 0.0 } else { self.off.0 };
        let cy = (ty as f64 + 0.5) * T + if last { 0.0 } else { self.off.1 };
        let dx = cx - self.x;
        let dy = cy - self.y;
        let d = dx.hypot(dy);
        if d < if last { 6.0 } else { 14.0 } {
            self.pi += 1;
        }
        if d > 0.01 {
            self.steer(dx / d, dy / d, speed, dt, accel);
        }
        false
    }

    pub fn update(&mut self, g: &mut Game, dt: f64) {
        if self.dead {
            return;
        }
        if let Some(b) = &mut self.bubble {
            b.t -= dt;
            if b.t <= 0.0 {
                self.bubble = None;
            }
        }
        if self.hop_v != 0.0 || self.hop > 0.0 {
            self.hop_v -= 900.0 * dt;
            self.hop += self.hop_v * dt;
            if self.hop <= 0.0 {
                self.hop = 0.0;
                self.hop_v = 0.0;
            }
        }
        self.shocked = (self.shocked - dt).max(0.0);
        if self.mode == "inside" {
            self.timer -= dt;
            if self.timer <= 0.0 {
                self.exit_shop(g);
            }
            return;
        }
        if self.is_offender() && self.mode != "booked" && self.mode != "reform" {
            self.update_awareness(g, dt);
        }
        match self.mode {
            "booked" => {
                self.vx *= 0.8;
                self.vy *= 0.8;
                self.timer -= dt;
                if self.timer <= 0.0 {
                    g.finish_booking(self);
                }
            }
            "stunned" => {
                self.vx *= 0.85;
                self.vy *= 0.85;
                self.stun -= dt;
                if self.stun <= 0.0 {
                    self.mode = if self.guilty { "flee" } else { "walk" };
                    if self.guilty {
                        self.say(pick(&says::FLEE), 1.6, None);
                    }
                }
            }
            "tired" => {
                self.timer -= dt;
                let (nx, ny) = self.flee_dir(g, dt);
                let sp = self.run * 0.3;
                self.steer(nx, ny, sp, dt, 500.0);
                if rnd() < dt * 3.0 {
                    g.fx.sweat(self.x, self.y - 44.0);
                }
                if self.timer <= 0.0 {
                    self.stamina = if self.role == "magpie" { 0.8 } else { 0.65 };
                    self.mode = "flee";
                }
            }
            "flee" => self.update_flee(g, dt),
            "spray" => self.update_spray(g, dt),
            "robbed" => {
                self.vx *= 0.8;
                self.vy *= 0.8;
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.mode = "walk";
                    self.shocked = 0.0;
                }
            }
            "fallen" => {
                self.vx *= 0.8;
                self.vy *= 0.8;
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.mode = "walk";
                    self.angry = false;
                }
            }
            "reform" => self.update_reform(g, dt),
            "held" => {
                self.vx = 0.0;
                self.vy = 0.0;
            }
            _ => self.update_walk(g, dt),
        }
        if self.dead {
            return;
        }
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        let (mut x, mut y) = (self.x, self.y);
        g.world.collide(&mut x, &mut y, self.r, false);
        self.x = x;
        self.y = y;
        self.spd = self.vx.hypot(self.vy);
        if self.spd > 5.0 {
            self.ang = self.vy.atan2(self.vx);
            if self.mode != "spray" && self.plan != "shifty" {
                self.face = face_from_angle(self.ang);
            }
        }
        self.phase += self.spd * dt * 0.12;
        let plen = self.path.as_ref().map(|p| p.len()).unwrap_or(0);
        if self.mode == "walk" && self.path.is_some() && self.pi < plen && self.spd < 8.0 {
            self.stuck += dt;
            if self.stuck > 1.6 {
                self.stuck = 0.0;
                self.path = None;
                self.idle = 0.2;
            }
        } else {
            self.stuck = 0.0;
        }
        if (self.role == "scooter" || self.role == "magpie") && self.flag == 0 && self.mode != "booked" && g.cat_sees(self) {
            let label = if self.role == "magpie" { "Wanted jewel thief" } else { "Riding on the pavement" };
            g.flag(self, 2, label);
        }
        if self.role == "jay" && self.plan == "crossing" {
            let t = g.world.tile_at(self.x, self.y);
            if (t == tl::ROAD || t == tl::ISECT) && !self.guilty {
                self.guilty = true;
                g.offense(self, "Jaywalking", None, None);
            }
        }
    }

    fn update_awareness(&mut self, g: &mut Game, dt: f64) {
        if self.mode == "stunned" {
            return;
        }
        let mut rate = 0.0;
        let c = g.cat.as_ref().unwrap();
        if c.hidden == 0 {
            let dx = c.x - self.x;
            let dy = c.y - self.y;
            let d = dx.hypot(dy);
            let vr = if g.night { 5.5 } else { 7.0 } * T * if self.role == "magpie" { 1.25 } else { 1.0 };
            if d < vr {
                let facing = if self.plan == "shifty" { 1.6 } else { 0.95 };
                if ang_diff(self.ang, dy.atan2(dx)).abs() < facing && g.world.los(self.x, self.y - 20.0, c.x, c.y - 10.0) && !g.smoke_between(self.x, self.y, c.x, c.y) {
                    rate += (1.25 - d / vr) * 2.3;
                }
            }
            if d < 2.2 * T {
                rate += if c.sneak { 0.22 } else { 1.4 };
            }
            if d < c.noise {
                rate += 0.9;
            }
            if c.sneak {
                rate *= 0.45;
            }
            if !g.on_screen(self.x, self.y, 0.0) {
                rate *= 0.5;
            }
        }
        let prev = self.aware;
        if rate > 0.0 {
            self.aware = (self.aware + rate * dt).min(1.2);
        } else {
            self.aware = (self.aware - 0.22 * dt).max(0.0);
        }
        if prev < 1.0 && self.aware >= 1.0 {
            self.on_alert(g);
        }
    }
    pub fn on_alert(&mut self, g: &mut Game) {
        if self.mode == "flee" || self.mode == "tired" || self.mode == "booked" {
            return;
        }
        if self.guilty {
            self.start_flee(g);
            if self.flag == 0 && g.cat_sees(self) {
                g.flag(self, 2, "Acting suspicious");
            }
        } else if self.role != "scooter" {
            self.plan = "wander";
            self.crime_t = rand(7.0, 13.0);
            self.path = None;
            self.idle = 0.6;
            self.say("♪ ~", 1.4, Some("#5a7cff"));
            self.happy = true;
            g.stats_.deterred += 1;
        }
    }
    pub fn start_flee(&mut self, g: &mut Game) {
        if self.mode == "booked" || self.dead {
            return;
        }
        let first = !self.alerted_once;
        self.mode = "flee";
        self.angry = true;
        self.alerted_once = true;
        self.plan = "flee";
        self.happy = false;
        if first {
            self.say(pick(&says::FLEE), 1.2, Some("#ff4a3a"));
            self.hop_up(160.0);
            g.sound.play("shout", Some((self.x, self.y)));
        }
        self.flee_t = 0.0;
        self.flee_next = 0.0;
    }
    fn flee_dir(&mut self, g: &Game, dt: f64) -> (f64, f64) {
        let w = &g.world;
        self.flee_next -= dt;
        if self.flee_next <= 0.0 || self.flee_target.is_none() {
            self.flee_next = 0.18;
            let (tx, ty) = self.tile();
            let cf = &g.cat_field;
            let ex = &w.exit_dist;
            let mut best = None;
            let mut bs = -1e9;
            let k0 = if w.inb(tx, ty) { w.idx(tx, ty) } else { 0 };
            let ex_w = if self.role == "magpie" {
                if self.flee_t > 22.0 {
                    0.4
                } else {
                    0.06
                }
            } else {
                0.3
            };
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = tx + dx;
                    let ny = ty + dy;
                    if !w.walk(nx, ny) {
                        continue;
                    }
                    if dx != 0 && dy != 0 && (!w.walk(tx + dx, ty) || !w.walk(tx, ty + dy)) {
                        continue;
                    }
                    let k = w.idx(nx, ny);
                    let cd = (cf[k] as f64).min(40.0);
                    let ed = (ex[k] as f64).min(200.0);
                    let mut sc = cd - ed * ex_w + rnd() * 0.5;
                    if cf[k0] < 4 {
                        sc += cd * 0.8;
                    }
                    if w.hide[k] > 0 {
                        sc -= 0.4;
                    }
                    if sc > bs {
                        bs = sc;
                        best = Some((nx, ny));
                    }
                }
            }
            if let Some((bx, by)) = best {
                self.flee_target = Some(((bx as f64 + 0.5) * T, (by as f64 + 0.5) * T));
            }
        }
        match self.flee_target {
            None => (0.0, 0.0),
            Some((fx, fy)) => {
                let dx = fx - self.x;
                let dy = fy - self.y;
                let d = dx.hypot(dy);
                let d = if d == 0.0 { 1.0 } else { d };
                (dx / d, dy / d)
            }
        }
    }
    fn update_flee(&mut self, g: &mut Game, dt: f64) {
        self.flee_t += dt;
        let cat_sprinting = g.cat.as_ref().unwrap().sprinting;
        if let Some(info) = self.info {
            if info.drain > 0.0 && !self.lay_low {
                self.stamina -= dt * info.drain * if cat_sprinting { 1.1 } else { 0.85 };
            }
        }
        if self.stamina <= 0.0 {
            self.mode = "tired";
            self.timer = if self.role == "magpie" { 2.6 } else { 2.2 };
            self.stamina = 0.0;
            let t = if self.role == "magpie" { "Huff... huff..." } else { "*pant*" };
            self.say(t, 1.5, Some("#5a7cff"));
            return;
        }
        let (nx, ny) = self.flee_dir(g, dt);
        let mut speed = self.run * if self.boost > 0.0 { 1.55 } else { 1.0 };
        let (ctx, cty) = self.tile();
        let w = &g.world;
        let k = if w.inb(ctx, cty) { w.idx(ctx, cty) } else { 0 };
        let far = g.cat_field[k] > 13 && self.role != "scooter";
        self.lay_low = far;
        if far && self.boost <= 0.0 {
            speed = self.walk * 1.4;
            self.stamina = (self.stamina + dt * self.info.map(|i| i.drain).unwrap_or(0.1) * 1.6).min(1.0);
        }
        if self.boost > 0.0 {
            self.boost -= dt;
        }
        if g.in_smoke(self.x, self.y) && self.role != "magpie" {
            speed *= 0.7;
        }
        self.juke -= dt;
        let c = g.cat.as_ref().unwrap();
        let minor = self.info.map(|i| i.minor).unwrap_or(true);
        if c.state == "windup" && self.juke <= 0.0 && dist(self.x, self.y, c.x, c.y) < 3.2 * T && (!minor || self.role == "scooter") {
            if rnd() < if self.role == "magpie" { 0.75 } else { 0.35 } {
                let px = -ny;
                let py = nx;
                let s = if rnd() < 0.5 { 1.0 } else { -1.0 };
                self.vx += px * s * 260.0;
                self.vy += py * s * 260.0;
                g.fx.dust(self.x, self.y, 4);
                let t = if self.role == "magpie" { "Too slow!" } else { "Whoa!" };
                self.say(t, 0.8, None);
            }
            self.juke = 1.5;
        }
        let accel = if self.role == "scooter" { 330.0 } else { 1000.0 };
        self.steer(nx, ny, speed, dt, accel);
        let (tx, ty) = self.tile();
        let w = &g.world;
        let edge = tx <= 0 || ty <= 0 || tx >= w.w - 1 || ty >= w.h - 1;
        let cf_here = if w.inb(tx, ty) { g.cat_field[w.idx(tx, ty)] } else { 32000 };
        if edge && (self.role != "magpie" || (self.flee_t > 22.0 && cf_here > 8)) {
            g.escape(self, "left town");
        }
    }

    fn update_walk(&mut self, g: &mut Game, dt: f64) {
        if self.is_offender() && self.role != "scooter" {
            self.think_crime(g, dt);
        }
        let mut sp = self.walk;
        if self.plan == "getaway" {
            sp *= 1.45;
        }
        if self.plan == "stalk" {
            sp *= 1.25;
        }
        if self.plan == "shifty" {
            self.timer -= dt;
            self.steer(0.0, 0.0, 0.0, dt, 600.0);
            self.glance_t -= dt;
            if self.glance_t <= 0.0 {
                self.glance_t = 0.35;
                self.glance = if self.glance == 1.0 { -1.0 } else { 1.0 };
                self.face = pick(&[Face::Left, Face::Right, Face::Down, Face::Up]);
                self.ang = match self.face {
                    Face::Left => PI,
                    Face::Right => 0.0,
                    Face::Down => PI / 2.0,
                    Face::Up => -PI / 2.0,
                };
            }
            if self.aware > 0.6 {
                self.on_alert_abort(g);
                return;
            }
            if self.timer <= 0.0 {
                self.glance = 0.0;
                self.commit(g);
            }
            return;
        }
        if self.plan == "stalk" {
            if let Some(vid) = self.victim {
                let v = g.humans.iter().find(|h| h.id == vid);
                match v {
                    Some(v) if !v.dead && v.mode != "robbed" => {
                        let (vx, vy, vt) = (v.x, v.y, v.tile());
                        self.repath -= dt;
                        if self.repath <= 0.0 {
                            self.repath = 0.6;
                            self.go_to(g, vt.0, vt.1, Some(Profile::Flee));
                        }
                        if dist(self.x, self.y, vx, vy) < 22.0 && self.aware < 0.5 {
                            self.commit(g);
                            return;
                        }
                    }
                    _ => {
                        self.plan = "wander";
                        self.victim = None;
                        self.crime_t = rand(3.0, 6.0);
                    }
                }
            }
        }
        let arrived = self.follow_path(dt, sp, 700.0);
        if arrived {
            if self.plan != "wander" && self.plan != "getaway" {
                self.arrive();
                return;
            }
            if self.plan == "getaway" {
                self.plan = "wander";
            }
            self.idle -= dt;
            if self.idle <= 0.0 {
                self.idle = rand(0.5, 3.5);
                self.new_dest(g, 5.0 * T, 22.0 * T);
            }
        }
        let c = g.cat.as_ref().unwrap();
        if self.role == "civ" && c.sprinting && dist(self.x, self.y, c.x, c.y) < 30.0 && self.shocked == 0.0 {
            self.shocked = 0.8;
            self.hop_up(120.0);
        }
    }
    fn on_alert_abort(&mut self, g: &mut Game) {
        self.plan = "wander";
        self.crime_t = rand(7.0, 12.0);
        self.path = None;
        self.idle = 0.5;
        self.glance = 0.0;
        self.say("♪ ~", 1.4, Some("#5a7cff"));
        g.stats_.deterred += 1;
    }

    fn think_crime(&mut self, g: &mut Game, dt: f64) {
        if self.plan != "wander" {
            return;
        }
        self.crime_t -= dt;
        if self.crime_t > 0.0 || self.aware > 0.4 {
            return;
        }
        match self.role {
            "litter" => {
                if self.has_snack {
                    self.plan = "shifty";
                    self.timer = rand(1.0, 1.5);
                } else {
                    self.has_snack = true;
                    self.crime_t = rand(5.0, 9.0);
                }
            }
            "jay" => {
                let w = &g.world;
                let (tx, ty) = self.tile();
                let mut best: Option<((i32, i32), (i32, i32), [(i32, i32); 2])> = None;
                let mut bd = 1e9;
                for &cx in &w.vroads {
                    for y in 1..w.h - 1 {
                        if w.tile(cx - 1, y) != tl::SIDE || w.tile(cx + 2, y) != tl::SIDE || w.tile(cx, y) != tl::ROAD || w.tile(cx + 1, y) != tl::ROAD {
                            continue;
                        }
                        let d = ((cx - tx).abs() + (y - ty).abs()) as f64;
                        if d < bd {
                            bd = d;
                            best = Some(((cx - 1, y), (cx + 2, y), [(cx, y), (cx + 1, y)]));
                        }
                    }
                }
                for &cy in &w.hroads {
                    for x in 1..w.w - 1 {
                        if w.tile(x, cy - 1) != tl::SIDE || w.tile(x, cy + 2) != tl::SIDE || w.tile(x, cy) != tl::ROAD || w.tile(x, cy + 1) != tl::ROAD {
                            continue;
                        }
                        let d = ((x - tx).abs() + (cy - ty).abs()) as f64 + rand(0.0, 3.0);
                        if d < bd {
                            bd = d;
                            best = Some(((x, cy - 1), (x, cy + 2), [(x, cy), (x, cy + 1)]));
                        }
                    }
                }
                if let Some((a, b, mid)) = best {
                    let da = (a.0 - tx).abs() + (a.1 - ty).abs();
                    let db = (b.0 - tx).abs() + (b.1 - ty).abs();
                    let (s, e, mid) = if da < db { (a, b, mid.to_vec()) } else { (b, a, vec![mid[1], mid[0]]) };
                    let mut plan = mid;
                    plan.push(e);
                    self.cross_plan = plan;
                    if self.go_to(g, s.0, s.1, None) {
                        self.plan = "toCross";
                    } else {
                        self.crime_t = 3.0;
                    }
                } else {
                    self.crime_t = 5.0;
                }
            }
            "tagger" => {
                let w = &g.world;
                let mut cands = vec![];
                for b in &w.buildings {
                    for k in 0..b.w {
                        let fx = b.x + k;
                        let fy = b.y + b.h;
                        if fx == b.door.0 || !w.walk(fx, fy) || g.graffiti.iter().any(|gr| gr.tx == fx && gr.ty == fy - 1) {
                            continue;
                        }
                        let d = ((fx as f64 + 0.5) * T - self.x).hypot((fy as f64 + 0.5) * T - self.y);
                        if d < 14.0 * T {
                            cands.push((fx, fy));
                        }
                    }
                }
                if !cands.is_empty() {
                    let c = pick(&cands);
                    self.wall = Some(c);
                    if self.go_to(g, c.0, c.1, None) {
                        self.plan = "toWall";
                    } else {
                        self.crime_t = 3.0;
                    }
                } else {
                    self.crime_t = 4.0;
                }
            }
            "pickpocket" => {
                let vs: Vec<u32> = g
                    .humans
                    .iter()
                    .filter(|h| {
                        let d = dist(h.x, h.y, self.x, self.y);
                        h.role == "civ" && h.mode == "walk" && !h.dead && d < 12.0 * T && d > 2.0 * T
                    })
                    .map(|h| h.id)
                    .collect();
                if !vs.is_empty() {
                    self.victim = Some(pick(&vs));
                    self.plan = "stalk";
                    self.repath = 0.0;
                } else {
                    self.crime_t = 3.0;
                }
            }
            "fish" => {
                let w = &g.world;
                let fishstalls: Vec<usize> = w.stalls.iter().copied().filter(|&s| w.props[s].t == "fishstall").collect();
                let pool = if fishstalls.is_empty() { w.stalls.clone() } else { fishstalls };
                let st = pool.iter().copied().min_by(|&a, &b| {
                    let (pa, pb) = (&w.props[a], &w.props[b]);
                    dist(pa.x, pa.y, self.x, self.y).partial_cmp(&dist(pb.x, pb.y, self.x, self.y)).unwrap()
                });
                if let Some(si) = st {
                    let p = &w.props[si];
                    let fronts = [(p.tx + 1, p.ty + 1), (p.tx + 1, p.ty - 1), (p.tx, p.ty + 1), (p.tx + 2, p.ty + 1)];
                    let f = fronts.iter().copied().find(|&(x, y)| w.walk(x, y));
                    if let Some(f) = f {
                        if self.go_to(g, f.0, f.1, None) {
                            self.plan = "toStall";
                            self.stall = Some(si);
                        } else {
                            self.crime_t = 4.0;
                        }
                    } else {
                        self.crime_t = 4.0;
                    }
                } else {
                    self.crime_t = 6.0;
                }
            }
            "magpie" => {
                if let Some(j) = g.world.jewel {
                    let d = g.world.buildings[j].door;
                    if self.go_to(g, d.0, d.1, None) {
                        self.plan = "toShop";
                        self.shop = Some(j);
                        return;
                    }
                }
                self.crime_t = 3.0;
            }
            "shoplifter" => {
                let w = &g.world;
                let mut shops: Vec<usize> = w.shops.iter().copied().filter(|&s| w.buildings[s].kind != "jewel").collect();
                let dd = |s: usize| {
                    let d = w.buildings[s].door;
                    dist2((d.0 as f64 + 0.5) * T, (d.1 as f64 + 0.5) * T, self.x, self.y)
                };
                shops.sort_by(|&a, &b| dd(a).partial_cmp(&dd(b)).unwrap());
                if shops.is_empty() {
                    self.crime_t = 4.0;
                    return;
                }
                let s = shops[(rnd() * (shops.len().min(3)) as f64).floor() as usize];
                let d = w.buildings[s].door;
                if self.go_to(g, d.0, d.1, None) {
                    self.plan = "toShop";
                    self.shop = Some(s);
                } else {
                    self.crime_t = 4.0;
                }
            }
            _ => {}
        }
    }
    fn arrive(&mut self) {
        match self.plan {
            "toCross" => {
                self.path = Some(self.cross_plan.clone());
                self.pi = 0;
                self.plan = "crossing";
            }
            "crossing" => {
                self.plan = "wander";
                self.crime_t = rand(10.0, 18.0);
                self.idle = 0.5;
                self.path = None;
            }
            "toWall" => {
                self.plan = "shifty";
                self.timer = rand(0.9, 1.4);
            }
            "toStall" => {
                self.plan = "shifty";
                self.timer = rand(0.6, 1.1);
            }
            "toShop" => {
                self.plan = "shifty";
                self.timer = rand(0.5, 0.9);
            }
            "stalk" => {
                self.repath = 0.0;
            }
            _ => {
                self.plan = "wander";
                self.path = None;
            }
        }
    }
    fn commit(&mut self, g: &mut Game) {
        match self.role {
            "litter" => {
                self.has_snack = false;
                self.guilty = true;
                self.plan = "wander";
                self.crime_t = rand(14.0, 22.0);
                self.litter_ref = Some(g.drop_litter(self.x + rand(-6.0, 6.0), self.y + rand(2.0, 8.0)));
                g.offense(self, "Littering", None, None);
                self.idle = 0.3;
                self.path = None;
            }
            "tagger" => {
                self.plan = "spraying";
                self.mode = "spray";
                self.timer = 4.5;
                self.face = Face::Up;
                self.ang = -PI / 2.0;
                self.guilty = true;
                let (fx, fy) = self.wall.unwrap_or(self.tile());
                self.gr = Some(g.add_graffiti(fx, fy - 1, self.look.spray.unwrap_or("#ff4ad0")));
                g.offense(self, "Graffiti", None, None);
            }
            "pickpocket" => {
                self.guilty = true;
                self.carry = Some("wallet");
                self.plan = "getaway";
                let vid = self.victim;
                if let Some(v) = vid.and_then(|id| g.humans.iter_mut().find(|h| h.id == id)) {
                    v.mode = "robbed";
                    v.timer = 2.2;
                    v.shocked = 2.0;
                    v.say(pick(&says::ROBBED), 2.2, Some("#ff4a3a"));
                    v.hop_up(150.0);
                    let p = (v.x, v.y);
                    g.sound.play("shout", Some(p));
                }
                self.new_dest(g, 10.0 * T, 25.0 * T);
                g.offense(self, "Pickpocketing", Some(0.6), vid);
            }
            "fish" => {
                self.guilty = true;
                self.carry = Some("fish");
                g.offense(self, "Stealing fish", Some(0.4), None);
                self.start_flee(g);
            }
            "magpie" | "shoplifter" => {
                self.mode = "inside";
                self.inside = true;
                self.timer = rand(2.5, 4.0);
                self.plan = "inside";
                self.vx = 0.0;
                self.vy = 0.0;
                g.fx.puff(self.x, self.y - 14.0, 4, "#ffffff");
            }
            _ => {}
        }
    }
    fn exit_shop(&mut self, g: &mut Game) {
        let Some(si) = self.shop else {
            self.inside = false;
            self.mode = "walk";
            return;
        };
        self.inside = false;
        self.carry = Some("sack");
        self.guilty = true;
        let door = g.world.buildings[si].door;
        self.x = (door.0 as f64 + 0.5) * T;
        self.y = (door.1 as f64 + 0.5) * T;
        g.world.buildings[si].alarm = 6.0;
        g.sound.play("alarm", Some((self.x, self.y)));
        let label = if self.role == "magpie" { "Jewel heist" } else { "Shoplifting" };
        g.offense(self, label, Some(0.2), None);
        if self.role == "magpie" {
            g.flag(self, 2, "Jewel heist");
            g.toast("ALARM at the GEMS store!", "#b05aff", "The Magpie struck. Chase her down!");
            g.shake(0.3);
        }
        self.mode = "walk";
        self.start_flee(g);
        self.stamina = 1.0;
    }
    fn update_spray(&mut self, g: &mut Game, dt: f64) {
        self.vx *= 0.7;
        self.vy *= 0.7;
        self.timer -= dt;
        if let Some(gi) = self.gr {
            if let Some(gr) = g.graffiti.get_mut(gi) {
                gr.p = (gr.p + dt / 4.5).min(1.0);
            }
        }
        if rnd() < dt * 25.0 {
            g.fx.spray(self.x + rand(-8.0, 8.0), self.y - 48.0, self.look.spray.unwrap_or("#ff4ad0"));
        }
        g.sound.play("spray", Some((self.x, self.y)));
        if self.timer <= 0.0 {
            self.mode = "walk";
            self.plan = "getaway";
            self.new_dest(g, 8.0 * T, 20.0 * T);
            self.crime_t = rand(14.0, 20.0);
        }
    }
    fn update_reform(&mut self, g: &mut Game, dt: f64) {
        let target = self.litter_ref.and_then(|id| g.litter.iter().position(|l| l.id == id && !l.gone));
        if let Some(li) = target {
            let (lx, ly) = (g.litter[li].x, g.litter[li].y);
            let dx = lx - self.x;
            let dy = ly - self.y;
            let d = dx.hypot(dy);
            if d < 10.0 {
                g.litter[li].gone = true;
                g.fx.heart(self.x, self.y - 50.0);
                self.say(pick(&says::REFORM), 1.6, Some("#3ab06a"));
                self.finish_reform();
            } else {
                let w = self.walk;
                self.steer(dx / d, dy / d, w, dt, 700.0);
            }
        } else {
            self.timer -= dt;
            self.steer(0.0, 0.0, 0.0, dt, 700.0);
            if self.timer <= 0.0 {
                self.finish_reform();
            }
        }
    }
    fn finish_reform(&mut self) {
        self.role = "civ";
        self.mode = "walk";
        self.guilty = false;
        self.flag = 0;
        self.plan = "wander";
        self.angry = false;
        self.happy = true;
        self.info = None;
        self.reformed = 8.0;
        self.path = None;
        self.idle = 0.5;
        self.aware = 0.0;
        self.litter_ref = None;
    }
    pub fn name_for_toast(&self) -> &'static str {
        self.name()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Lane {
    pub axis: char,
    pub c: f64,
    pub dir: f64,
    pub id: usize,
}

pub struct Car {
    pub lane: Lane,
    pub pos: f64,
    pub kind: &'static str,
    pub color: &'static str,
    pub l: f64,
    pub max: f64,
    pub speed: f64,
    pub wait: f64,
    pub braking: bool,
    pub honk: f64,
    pub x: f64,
    pub y: f64,
    pub ang: f64,
}

impl Car {
    pub fn new(lane: Lane, pos: f64) -> Car {
        let kind = if rnd() < 0.12 {
            "van"
        } else if rnd() < 0.12 {
            "taxi"
        } else if rnd() < 0.05 {
            "bus"
        } else {
            "sedan"
        };
        let color = match kind {
            "taxi" => "#f6c63a",
            "bus" => "#e8603a",
            _ => pick(&["#d94b4b", "#3e7bd6", "#e8e8e8", "#5aa06a", "#8a5ad6", "#333a44", "#f28c3a", "#4ac0c0", "#c0c0c8"]),
        };
        let l = match kind {
            "van" => 72.0,
            "bus" => 92.0,
            _ => 62.0,
        };
        let max = rand(105.0, 145.0) * if kind == "bus" { 0.8 } else { 1.0 };
        let mut c = Car { lane, pos, kind, color, l, max, speed: max * 0.8, wait: 0.0, braking: false, honk: 0.0, x: 0.0, y: 0.0, ang: 0.0 };
        c.place();
        c
    }
    fn place(&mut self) {
        let l = self.lane;
        if l.axis == 'v' {
            self.x = l.c;
            self.y = self.pos;
            self.ang = if l.dir > 0.0 { PI / 2.0 } else { -PI / 2.0 };
        } else {
            self.y = l.c;
            self.x = self.pos;
            self.ang = if l.dir > 0.0 { 0.0 } else { PI };
        }
    }
    fn front(&self) -> f64 {
        self.pos + self.lane.dir * self.l / 2.0
    }
    pub fn rect(&self) -> (f64, f64, f64, f64) {
        let hl = self.l / 2.0;
        let hw = if self.kind == "bus" { 18.0 } else { 16.0 };
        if self.lane.axis == 'v' {
            (self.x - hw, self.x + hw, self.y - hl, self.y + hl)
        } else {
            (self.x - hl, self.x + hl, self.y - hw, self.y + hw)
        }
    }
    /// others: (lane id, pos, L) of every other car
    pub fn update(&mut self, g: &mut Game, others: &[(usize, f64, f64)], dt: f64) {
        let l = self.lane;
        let w = &g.world;
        let mut want = self.max;
        let f = self.front();
        let ls = g.light_state(l.axis);
        if ls != 'g' {
            let roads = if l.axis == 'v' { &w.hroads } else { &w.vroads };
            for &r in roads {
                let near = if l.dir > 0.0 { r as f64 * T - 4.0 } else { (r + 2) as f64 * T + 4.0 };
                let dd = (near - f) * l.dir;
                if dd > 0.0 && dd < if ls == 'y' { 40.0 } else { 70.0 } {
                    want = want.min(((dd - 6.0) * 2.2).max(0.0));
                }
            }
        }
        let look = 34.0 + self.speed * 0.45;
        let mut blocked_by: Option<bool> = None; // Some(true) = cat or offender
        let mut check = |ex: f64, ey: f64, rad: f64, is_cat_or_role: bool, want: &mut f64| {
            let along = if l.axis == 'v' { ey } else { ex };
            let lat = if l.axis == 'v' { ex - l.c } else { ey - l.c };
            if lat.abs() > 16.0 + rad {
                return;
            }
            let dd = (along - f) * l.dir;
            if dd > -rad && dd < look + rad {
                *want = want.min(((dd - rad - 4.0) * 2.5).max(0.0));
                if blocked_by.is_none() {
                    blocked_by = Some(is_cat_or_role);
                }
            }
        };
        if let Some(c) = &g.cat {
            if c.state != "pounce" {
                check(c.x, c.y, 12.0, true, &mut want);
            }
        }
        for h in &g.humans {
            if !h.inside && !h.dead {
                // JS: blockedBy.role is truthy for every human
                check(h.x, h.y, 12.0, true, &mut want);
            }
        }
        for &(lid, pos, ol) in others {
            if lid == l.id {
                let dd = (pos - self.pos) * l.dir;
                if dd > 0.0 && dd < (self.l + ol) / 2.0 + 26.0 + self.speed * 0.3 {
                    want = want.min(((dd - (self.l + ol) / 2.0 - 10.0) * 2.0).max(0.0));
                }
            }
        }
        self.braking = want < self.speed - 5.0;
        self.speed = approach(self.speed, want, if want < self.speed { 520.0 } else { 150.0 } * dt);
        if blocked_by.is_some() && self.speed < 10.0 {
            self.wait += dt;
            if self.wait > 1.1 && blocked_by == Some(true) && g.sound.sv(Some((self.x, self.y)), 9.0 * T) > 0.1 {
                g.sound.play("honk", Some((self.x, self.y)));
                self.wait = -1.5;
                self.honk = 0.5;
            }
        } else {
            self.wait = (self.wait - dt).max(0.0);
        }
        self.honk = (self.honk - dt).max(0.0);
        self.pos += self.speed * l.dir * dt;
        let max_p = if l.axis == 'v' { g.world.h } else { g.world.w } as f64 * T;
        if self.pos > max_p + 60.0 {
            self.pos = -60.0;
        }
        if self.pos < -60.0 {
            self.pos = max_p + 60.0;
        }
        self.place();
    }
}

pub struct Pigeon {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub vx: f64,
    pub vy: f64,
    pub vz: f64,
    pub seed: f64,
    pub fly: bool,
    pub t: f64,
    pub hop_t: f64,
    pub dead: bool,
}
impl Pigeon {
    pub fn new(x: f64, y: f64) -> Pigeon {
        Pigeon { x, y, z: 0.0, vx: rand(-1.0, 1.0), vy: 0.0, vz: 0.0, seed: rand1(100.0), fly: false, t: 0.0, hop_t: rand(0.5, 2.0), dead: false }
    }
    pub fn update(&mut self, g: &mut Game, dt: f64) {
        if self.fly {
            self.t += dt;
            self.x += self.vx * dt;
            self.y += self.vy * dt;
            self.z += self.vz * dt;
            self.vz = (self.vz - 200.0 * dt).max(50.0);
            if self.t > 3.0 {
                self.dead = true;
            }
            return;
        }
        self.hop_t -= dt;
        if self.hop_t <= 0.0 {
            self.hop_t = rand(0.6, 2.2);
            self.x += rand(-8.0, 8.0);
            self.y += rand(-6.0, 6.0);
            self.vx = rand(-1.0, 1.0);
        }
        let Some(c) = g.cat.as_ref() else { return };
        let d = dist(self.x, self.y, c.x, c.y);
        let r = if c.sprinting {
            120.0
        } else if c.sneak {
            28.0
        } else {
            64.0
        };
        if d < r && c.hidden == 0 && (c.spd > 30.0 || d < 30.0) {
            let (cx, cy) = (c.x, c.y);
            self.scare(cx, cy, g);
        } else {
            let mut src = None;
            for h in &g.humans {
                if h.mode == "flee" && dist(h.x, h.y, self.x, self.y) < 60.0 {
                    src = Some((h.x, h.y));
                    break;
                }
            }
            if let Some((hx, hy)) = src {
                self.scare(hx, hy, g);
            }
        }
    }
    pub fn scare(&mut self, fx: f64, fy: f64, g: &mut Game) {
        if self.fly {
            return;
        }
        self.fly = true;
        let a = (self.y - fy).atan2(self.x - fx) + rand(-0.6, 0.6);
        self.vx = a.cos() * rand(120.0, 180.0);
        self.vy = a.sin() * rand(120.0, 180.0) - 40.0;
        self.vz = 160.0;
        g.sound.play("flap", Some((self.x, self.y)));
        g.stats_.pigeons += 1;
        g.fx.feather(self.x, self.y - 6.0);
    }
}
