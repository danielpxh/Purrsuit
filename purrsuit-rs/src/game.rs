//! Game rules, director, camera and in-world rendering, ported from 06_game.js.

use crate::art::{self, cat_look, draw_human, draw_litter, draw_pigeon, Litter};
use crate::audio::{Mood, Sound};
use crate::canvas::{Align, Baseline, Canvas, FontId};
use crate::entities::{crime, says, Car, Cat, Human, Lane, Pigeon, Ping};
use crate::fx::Fx;
use crate::input::{self, Input};
use crate::save::{self, Save};
use crate::sprites::{self, SpriteCache};
use crate::util::*;
use crate::world::{tl, World};
use tiny_skia::Pixmap;

pub struct ShiftDef {
    pub name: &'static str,
    pub sub: &'static str,
    pub theme: &'static str,
    pub time: f64,
    pub quota: i64,
    pub crimes: &'static [(&'static str, f64)],
    pub rate: (f64, f64),
    pub max_off: i64,
    pub civ: usize,
    pub stars: (i64, i64),
    pub tod: &'static str,
    pub seed: u32,
    pub tutorial: bool,
    pub boss: bool,
    pub endless: bool,
    /// harder rematch: the Magpie has four hearts and works faster
    pub hard: bool,
}

/// Fish treats each coat costs, in the same order as CAT_LOOKS in art.rs. Tabby is free.
pub const COAT_COSTS: [i64; 4] = [0, 40, 60, 80];

/// Bonus mission text for each shift, by shift name. Same missions as the web build.
pub fn mission_text(name: &str) -> Option<&'static str> {
    Some(match name {
        "Maple Street" => "Catch 3 or more with no wrong tackles",
        "Market Square" => "Catch 2 suspects with Silent Paws",
        "Harbor Row" => "Pick up 5 fish treats on the street",
        "Downtown Lights" => "Reach a combo of 4",
        "The Midnight Heist" => "Win with at least 60 city trust left",
        "Magpie's Return" => "Win with at least 80 city trust left",
        _ => return None,
    })
}

pub const SHIFTS: [ShiftDef; 6] = [
    ShiftDef { name: "Maple Street", sub: "Morning Patrol", theme: "maple", time: 180.0, quota: 5, crimes: &[("litter", 3.0), ("jay", 2.0)], rate: (10.0, 6.5), max_off: 3, civ: 30, stars: (1000, 1900), tod: "morning", seed: 11, tutorial: true, boss: false, endless: false, hard: false },
    ShiftDef { name: "Market Square", sub: "Noon rush", theme: "market", time: 200.0, quota: 7, crimes: &[("litter", 2.0), ("jay", 1.0), ("tagger", 2.0), ("scooter", 1.4)], rate: (9.0, 5.5), max_off: 4, civ: 36, stars: (2200, 3800), tod: "noon", seed: 23, tutorial: false, boss: false, endless: false, hard: false },
    ShiftDef { name: "Harbor Row", sub: "Afternoon tide", theme: "harbor", time: 210.0, quota: 8, crimes: &[("litter", 1.0), ("tagger", 1.0), ("pickpocket", 2.0), ("fish", 2.2), ("scooter", 0.8)], rate: (8.5, 5.0), max_off: 4, civ: 34, stars: (3000, 5000), tod: "afternoon", seed: 37, tutorial: false, boss: false, endless: false, hard: false },
    ShiftDef { name: "Downtown Lights", sub: "Night watch", theme: "downtown", time: 220.0, quota: 8, crimes: &[("tagger", 1.5), ("pickpocket", 1.5), ("shoplifter", 2.2), ("scooter", 0.8), ("jay", 1.0)], rate: (8.5, 5.0), max_off: 5, civ: 26, stars: (3600, 6000), tod: "night", seed: 51, tutorial: false, boss: false, endless: false, hard: false },
    ShiftDef { name: "The Midnight Heist", sub: "Catch the Magpie", theme: "heist", time: 240.0, quota: 1, crimes: &[("shoplifter", 1.0), ("pickpocket", 1.0), ("tagger", 0.6)], rate: (16.0, 10.0), max_off: 3, civ: 22, stars: (5200, 8000), tod: "night", seed: 67, tutorial: false, boss: true, endless: false, hard: false },
    ShiftDef { name: "Magpie's Return", sub: "Rematch at the GEMS store", theme: "heist", time: 240.0, quota: 1, crimes: &[("shoplifter", 1.2), ("pickpocket", 1.2), ("tagger", 0.6)], rate: (18.0, 11.0), max_off: 4, civ: 22, stars: (6500, 9500), tod: "night", seed: 71, tutorial: false, boss: true, endless: false, hard: true },
];
pub const PATROL: ShiftDef = ShiftDef { name: "Free Patrol", sub: "Endless Patrol", theme: "patrol", time: f64::INFINITY, quota: 0, crimes: &[("litter", 2.0), ("jay", 1.5), ("tagger", 1.5), ("scooter", 1.0), ("pickpocket", 1.5), ("fish", 1.0), ("shoplifter", 1.5)], rate: (9.0, 3.2), max_off: 6, civ: 34, stars: (5000, 12000), tod: "noon", seed: 0, tutorial: false, boss: false, endless: true, hard: false };

pub struct Upgrade {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub cost: [i64; 3],
}
pub const UPGRADES: [Upgrade; 6] = [
    Upgrade { id: "speed", name: "Swift Paws", desc: "Run 8% faster per level", cost: [25, 55, 95] },
    Upgrade { id: "lungs", name: "Big Lungs", desc: "Sprint 25% longer per level", cost: [20, 45, 80] },
    Upgrade { id: "spring", name: "Spring Legs", desc: "Longer pounce, quicker recovery", cost: [30, 60, 100] },
    Upgrade { id: "meow", name: "Mighty Meow", desc: "Wider stun, shorter cooldown", cost: [25, 50, 90] },
    Upgrade { id: "eyes", name: "Night Eyes", desc: "Cat Eyes lasts 35% longer", cost: [20, 45, 80] },
    Upgrade { id: "luck", name: "Lucky Bell", desc: "Combo window +2 s per level", cost: [20, 40, 70] },
];

#[derive(Clone, Copy)]
pub struct Stats {
    pub speed: f64,
    pub sprint_mul: f64,
    pub drain: f64,
    pub pdist: f64,
    pub pcd: f64,
    pub meow_r: f64,
    pub mcd: f64,
    pub eyes_drain: f64,
    pub combo: f64,
}

#[derive(Default)]
pub struct RunStats {
    pub by_type: Vec<(&'static str, i64)>,
    pub silent: i64,
    pub in_act: i64,
    pub wrong: i64,
    pub escaped: i64,
    pub litter: i64,
    pub pigeons: i64,
    pub deterred: i64,
    pub max_combo: i64,
}

pub struct Graffiti {
    pub tx: i32,
    pub ty: i32,
    pub p: f64,
    pub col: &'static str,
    pub seed: u32,
}
pub struct Pickup {
    pub k: &'static str,
    pub x: f64,
    pub y: f64,
    pub t: f64,
    pub got: bool,
}
pub struct Smoke {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub t: f64,
}
pub struct Marble {
    pub x: f64,
    pub y: f64,
    pub t: f64,
    pub seed: u32,
}
pub struct Report {
    pub h: u32,
    pub t: f64,
    pub label: String,
    pub by: Option<u32>,
    pub done: bool,
}
pub struct Toast {
    pub text: String,
    pub col: &'static str,
    pub sub: String,
    pub t: f64,
}
pub struct Tip {
    pub text: String,
    pub t: f64,
}
pub struct Banner {
    pub text: String,
    pub sub: String,
    pub t: f64,
    pub m: f64,
}
pub struct Qte {
    pub h: u32,
    pub need: i32,
    pub hits: i32,
    pub ang: f64,
    pub travelled: f64,
    pub speed: f64,
    pub zone: f64,
    pub size: f64,
    pub flash: f64,
    pub result: Option<&'static str>,
    pub rt: f64,
}
pub struct ShiftResult {
    pub win: bool,
    pub why: String,
    pub stars: i64,
    pub fish: i64,
    pub new_best: bool,
    /// names of badges unlocked by this shift
    pub earned: Vec<&'static str>,
    /// the bonus mission was finished for the first time on this shift
    pub mission_now: bool,
}

/// Same badges as ACHIEVEMENTS in the web build (06_game.js). Ids, names and hints match.
pub const BADGES: [(&str, &str, &str); 7] = [
    ("first", "First Ticket", "Catch your first rule-breaker"),
    ("sneaky", "Silent Paws", "Catch someone before they notice you"),
    ("combo5", "On a Roll", "Reach a combo of 5"),
    ("clean", "Clean Beat", "Finish a shift with full city trust"),
    ("three", "Gold Star", "Earn three stars on a shift"),
    ("fish", "Fish Hoarder", "Earn 200 fish treats in total"),
    ("magpie", "Magpie Caught", "Win the night heist"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Title,
    Play,
    Paused,
    Results,
}

pub struct Cam {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub punch: f64,
}

pub struct Game {
    pub state: State,
    pub save: Save,
    pub time: f64,
    pub cam: Cam,
    pub trauma: f64,
    pub fx: Fx,
    pub sound: Sound,
    pub input: Input,
    pub vw: f64,
    pub vh: f64,
    pub dpr: f64,
    pub base_zoom: f64,
    pub mobile: bool,
    /// set by the window layer each frame, for the Fullscreen menu chip
    pub fullscreen: bool,
    pub def: &'static ShiftDef,
    pub shift_idx: Option<usize>,
    pub world: World,
    pub world_dirty: bool,
    pub minimap: Option<Pixmap>,
    pub night: bool,
    pub humans: Vec<Human>,
    pub next_id: u32,
    pub cars: Vec<Car>,
    pub pigeons: Vec<Pigeon>,
    pub litter: Vec<Litter>,
    pub next_litter: u32,
    pub graffiti: Vec<Graffiti>,
    pub pickups: Vec<Pickup>,
    pub smokes: Vec<Smoke>,
    pub marbles: Vec<Marble>,
    pub reports: Vec<Report>,
    pub light_t: f64,
    pub cat: Option<Cat>,
    pub cat_xy: (f64, f64),
    pub cat_field: Vec<i16>,
    pub cat_field_t: f64,
    pub flock_t: f64,
    pub clock: f64,
    pub elapsed: f64,
    pub score: i64,
    pub caught: i64,
    pub trust: f64,
    pub combo: i64,
    pub last_catch: f64,
    pub fish_earned: i64,
    pub stats_: RunStats,
    pub spawn_t: f64,
    pub pick_t: f64,
    pub catnip_t: f64,
    pub toasts: Vec<Toast>,
    pub tip_q: Vec<Tip>,
    pub tip_cur: Option<Tip>,
    pub banner: Option<Banner>,
    pub tips_shown: Vec<&'static str>,
    pub qte: Option<Qte>,
    pub hitstop: f64,
    pub slowmo: f64,
    pub time_scale: f64,
    pub quota_met: bool,
    pub ending: f64,
    pub end_win: bool,
    pub end_why: String,
    pub eyes_on: bool,
    pub boss_h: Option<u32>,
    pub boss_t: f64,
    pub result: Option<ShiftResult>,
    pub results_delay: f64,
    pub cat_colors: art::CatColors,
    /// pre-drawn people, cars, trees and lamps (see sprites.rs)
    pub sprites: SpriteCache,
}

/// Everything that changes how a person is drawn, with the walk phase rounded to 12 steps.
fn human_sprite_key(h: &Human) -> u64 {
    let moving = h.spd > 6.0 && h.mode != "booked";
    let step = if moving { ((h.phase.rem_euclid(TAU) / TAU * 12.0).round() as i32) % 12 } else { -1 };
    let face = h.face as u8;
    sprites::key((h.id, h.role, face, step, h.mode, h.carry, h.has_snack, h.angry, h.shocked > 0.0, h.happy, (h.glance * 4.0).round() as i32, (h.hop * 2.0).round() as i32))
}

fn placeholder() -> Human {
    Human { dead: true, role: "civ", mode: "walk", plan: "wander", ..Default::default() }
}

impl Game {
    pub fn new(sound: Sound, save: Save) -> Game {
        let world = World::new("maple", 11);
        let cat_colors = cat_look(&save.look);
        Game {
            state: State::Title,
            save,
            time: 0.0,
            cam: Cam { x: 0.0, y: 0.0, z: 1.0, punch: 0.0 },
            trauma: 0.0,
            fx: Fx::default(),
            sound,
            input: Input::default(),
            vw: 1280.0,
            vh: 720.0,
            dpr: 1.0,
            base_zoom: 1.0,
            mobile: false,
            fullscreen: false,
            def: &SHIFTS[0],
            shift_idx: None,
            world,
            world_dirty: true,
            minimap: None,
            night: false,
            humans: vec![],
            next_id: 1,
            cars: vec![],
            pigeons: vec![],
            litter: vec![],
            next_litter: 1,
            graffiti: vec![],
            pickups: vec![],
            smokes: vec![],
            marbles: vec![],
            reports: vec![],
            light_t: 0.0,
            cat: None,
            cat_xy: (-9999.0, -9999.0),
            cat_field: vec![],
            cat_field_t: 0.0,
            flock_t: 20.0,
            clock: 0.0,
            elapsed: 0.0,
            score: 0,
            caught: 0,
            trust: 100.0,
            combo: 0,
            last_catch: -99.0,
            fish_earned: 0,
            stats_: RunStats::default(),
            spawn_t: 0.0,
            pick_t: 0.0,
            catnip_t: 35.0,
            toasts: vec![],
            tip_q: vec![],
            tip_cur: None,
            banner: None,
            tips_shown: vec![],
            qte: None,
            hitstop: 0.0,
            slowmo: 0.0,
            time_scale: 1.0,
            quota_met: false,
            ending: 0.0,
            end_win: false,
            end_why: String::new(),
            eyes_on: false,
            boss_h: None,
            boss_t: 6.0,
            result: None,
            results_delay: 0.0,
            cat_colors,
            sprites: SpriteCache::default(),
        }
    }

    pub fn persist(&self) {
        save::persist(&self.save);
    }
    /// Controls setting: "auto" (switch on first touch or key), "touch" or "keys".
    /// Kept as an extra save key so the default save stays identical to the HTML build's.
    pub fn controls_mode(&self) -> &str {
        match self.save.extra.get("controls").and_then(|v| v.as_str()) {
            Some("touch") => "touch",
            Some("keys") => "keys",
            _ => "auto",
        }
    }
    pub fn cycle_controls(&mut self) {
        let next = match self.controls_mode() {
            "auto" => "touch",
            "touch" => "keys",
            _ => "auto",
        };
        if next == "auto" {
            self.save.extra.remove("controls");
        } else {
            self.save.extra.insert("controls".into(), serde_json::Value::String(next.into()));
        }
        match next {
            "touch" => self.input.using_touch = true,
            "keys" => self.input.using_touch = false,
            _ => {}
        }
        self.persist();
    }
    pub fn stats(&self) -> Stats {
        let u = |k| self.save.upg(k) as f64;
        Stats {
            speed: 150.0 * (1.0 + 0.08 * u("speed")),
            sprint_mul: 1.55,
            drain: 0.3 / (1.0 + 0.25 * u("lungs")),
            pdist: 150.0 * (1.0 + 0.15 * u("spring")),
            pcd: 0.85 * (1.0 - 0.15 * u("spring")),
            meow_r: 3.6 * T * (1.0 + 0.2 * u("meow")),
            mcd: 7.0 * (1.0 - 0.15 * u("meow")),
            eyes_drain: 0.26 / (1.0 + 0.35 * u("eyes")),
            combo: 7.0 + 2.0 * u("luck"),
        }
    }
    pub fn resize(&mut self, vw: f64, vh: f64, dpr: f64) {
        self.vw = vw;
        self.vh = vh;
        self.dpr = dpr;
        self.base_zoom = clamp((vw / (19.0 * T)).min(vh / (12.5 * T)), 0.55, 1.5);
        self.mobile = vw < 700.0;
    }

    // ---------- world setup ----------
    pub fn build_world(&mut self, def: &'static ShiftDef, seed: u32) {
        self.def = def;
        self.world = World::new(def.theme, seed);
        self.world_dirty = true;
        self.minimap = Some(self.render_minimap());
        self.night = def.tod == "night";
        self.humans.clear();
        self.cars.clear();
        self.pigeons.clear();
        self.litter.clear();
        self.graffiti.clear();
        self.pickups.clear();
        self.smokes.clear();
        self.marbles.clear();
        self.reports.clear();
        self.fx = Fx::default();
        self.light_t = 0.0;
        let w = &self.world;
        let mut lanes = vec![];
        for &cx in &w.vroads {
            lanes.push(('v', (cx as f64 + 0.5) * T, 1.0));
            lanes.push(('v', (cx as f64 + 1.5) * T, -1.0));
        }
        for &cy in &w.hroads {
            lanes.push(('h', (cy as f64 + 0.5) * T, -1.0));
            lanes.push(('h', (cy as f64 + 1.5) * T, 1.0));
        }
        let (ww, wh) = (w.w, w.h);
        for (id, (axis, c, dir)) in lanes.into_iter().enumerate() {
            let lane = Lane { axis, c, dir, id };
            let len = if axis == 'v' { wh } else { ww } as f64 * T;
            for i in 0..2 {
                self.cars.push(Car::new(lane, (i as f64 + rnd() * 0.5) * len / 2.0));
            }
        }
        for _ in 0..def.civ {
            let (x, y) = pick(&self.world.ped_tiles);
            let id = self.new_id();
            self.humans.push(Human::new(id, (x as f64 + 0.5) * T, (y as f64 + 0.5) * T, "civ"));
        }
        let spots: Vec<(f64, f64)> = self.world.pigeon_spots.iter().map(|p| (p.x, p.y)).collect();
        for s in spots {
            self.spawn_flock(s);
        }
        self.flock_t = 20.0;
    }
    fn new_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }
    fn spawn_flock(&mut self, s: (f64, f64)) {
        let n = randi(4, 7);
        for _ in 0..n {
            self.pigeons.push(Pigeon::new(s.0 + rand(-40.0, 40.0), s.1 + rand(-20.0, 20.0)));
        }
    }

    /// Title-screen backdrop: the first city, people walking, camera drifting.
    pub fn enter_title(&mut self) {
        self.state = State::Title;
        if self.shift_idx.is_some() || self.humans.is_empty() {
            self.build_world(&SHIFTS[0], 99);
            self.shift_idx = None;
        }
        self.cat = None;
        self.cat_field.clear();
        self.sound.music_start(Mood::Menu);
        self.sound.music_intensity(0.0);
    }

    pub fn start_shift(&mut self, idx: Option<usize>) {
        let def: &'static ShiftDef = match idx {
            Some(i) => &SHIFTS[i],
            None => &PATROL,
        };
        self.shift_idx = idx;
        let seed = if idx.is_none() { (rnd() * 1e6).floor() as u32 } else { def.seed };
        self.build_world(def, seed);
        let w = &self.world;
        let filt = |x: i32, y: i32| w.tile(x, y) == tl::SIDE;
        let (sx, sy) = w.random_ped_tile(Some((w.w as f64 * T / 2.0, w.h as f64 * T / 2.0)), 0.0, 5.0 * T, Some(&filt));
        self.cat = Some(Cat::new((sx as f64 + 0.5) * T, (sy as f64 + 0.5) * T));
        self.cat_xy = ((sx as f64 + 0.5) * T, (sy as f64 + 0.5) * T);
        self.cam.x = self.cat_xy.0;
        self.cam.y = self.cat_xy.1;
        self.cam.z = self.base_zoom;
        self.clock = if def.endless { 0.0 } else { def.time };
        self.elapsed = 0.0;
        self.score = 0;
        self.caught = 0;
        self.trust = 100.0;
        self.combo = 0;
        self.last_catch = -99.0;
        self.fish_earned = 0;
        self.stats_ = RunStats::default();
        self.spawn_t = if def.tutorial { 2.5 } else { 4.0 };
        self.pick_t = 0.0;
        self.catnip_t = 35.0;
        self.toasts.clear();
        self.tip_q.clear();
        self.tip_cur = None;
        self.banner = None;
        self.tips_shown.clear();
        self.qte = None;
        self.hitstop = 0.0;
        self.slowmo = 0.0;
        self.time_scale = 1.0;
        self.quota_met = false;
        self.ending = 0.0;
        self.eyes_on = false;
        self.cat_field_t = 0.0;
        self.cat_field = self.world.bfs(&[(sx, sy)]);
        self.boss_h = None;
        self.boss_t = 6.0;
        self.result = None;
        self.state = State::Play;
        for _ in 0..5 {
            self.spawn_pickup("fish", None);
        }
        self.set_banner(if def.endless { "Free patrol!" } else { "On duty!" }, def.name);
        self.sound.play("whistle", None);
        self.sound.music_start(if def.boss {
            Mood::Boss
        } else if self.night {
            Mood::Night
        } else {
            Mood::Day
        });
        self.sound.music_intensity(0.0);
        if def.tutorial {
            self.tip("move", if self.input.using_touch { "Drag on the left side to move. Hold Sprint to run." } else { "Move with WASD or the arrow keys. Hold Shift to sprint." });
            self.tip("spot", "Watch for people acting shifty. Catch rule-breakers in the act!");
        }
        if def.boss {
            self.tip("boss", "The Magpie is after the GEMS store. Stop her before she escapes the city!");
        }
        if self.night {
            self.tip("night", "It's dark out. Hold Q (Eyes) for Cat Eyes: slow time and spot guilty faces.");
        }
        if def.theme == "harbor" {
            self.tip("report", "A report draws a search circle. Get close or use Cat Eyes to identify the suspect.");
        }
    }

    // ---------- helpers used by entities ----------
    pub fn light_state(&self, axis: char) -> char {
        let t = self.light_t % 16.0;
        if axis == 'v' {
            if t < 6.5 {
                'g'
            } else if t < 8.0 {
                'y'
            } else {
                'r'
            }
        } else if (8.0..14.5).contains(&t) {
            'g'
        } else if t >= 14.5 {
            'y'
        } else {
            'r'
        }
    }
    pub fn on_screen(&self, x: f64, y: f64, m: f64) -> bool {
        let z = self.cam.z;
        let hw = self.vw / 2.0 / z + m;
        let hh = self.vh / 2.0 / z + m;
        (x - self.cam.x).abs() < hw && (y - self.cam.y).abs() < hh
    }
    pub fn sight_r(&self) -> f64 {
        (if self.eyes_on {
            12.0
        } else if self.night {
            7.5
        } else {
            9.0
        }) * T
    }
    fn cxy(&self) -> (f64, f64) {
        self.cat.as_ref().map(|c| (c.x, c.y)).unwrap_or(self.cat_xy)
    }
    pub fn cat_sees(&self, h: &Human) -> bool {
        if h.inside || h.dead {
            return false;
        }
        let (cx, cy) = self.cxy();
        let d = dist(cx, cy, h.x, h.y);
        d < self.sight_r() && self.world.los(cx, cy - 12.0, h.x, h.y - 20.0) && !self.smoke_between(cx, cy, h.x, h.y)
    }
    pub fn in_smoke(&self, x: f64, y: f64) -> bool {
        self.smokes.iter().any(|s| dist2(x, y, s.x, s.y) < s.r * s.r)
    }
    pub fn smoke_between(&self, ax: f64, ay: f64, bx: f64, by: f64) -> bool {
        for s in &self.smokes {
            let dx = bx - ax;
            let dy = by - ay;
            let l2 = dx * dx + dy * dy;
            let l2 = if l2 == 0.0 { 1.0 } else { l2 };
            let t = clamp(((s.x - ax) * dx + (s.y - ay) * dy) / l2, 0.0, 1.0);
            if dist2(ax + dx * t, ay + dy * t, s.x, s.y) < s.r * s.r * 0.8 {
                return true;
            }
        }
        false
    }
    pub fn push_from_cars(&self, ex: &mut f64, ey: &mut f64, er: f64) {
        for c in &self.cars {
            if (c.x - *ex).abs() > 60.0 || (c.y - *ey).abs() > 60.0 {
                continue;
            }
            let (x0, x1, y0, y1) = c.rect();
            let cx = clamp(*ex, x0, x1);
            let cy = clamp(*ey, y0, y1);
            let dx = *ex - cx;
            let dy = *ey - cy;
            let d2 = dx * dx + dy * dy;
            if d2 < er * er {
                if d2 < 0.01 {
                    if c.lane.axis == 'v' {
                        *ex = if *ex < c.x { x0 - er } else { x1 + er };
                    } else {
                        *ey = if *ey < c.y { y0 - er } else { y1 + er };
                    }
                } else {
                    let d = d2.sqrt();
                    let p = (er - d) / d;
                    *ex += dx * p;
                    *ey += dy * p;
                }
            }
        }
    }
    fn with_h<R>(&mut self, i: usize, f: impl FnOnce(&mut Game, &mut Human) -> R) -> R {
        let mut h = std::mem::replace(&mut self.humans[i], placeholder());
        let r = f(self, &mut h);
        self.humans[i] = h;
        r
    }
    pub fn add_noise(&mut self, c: &Cat, x: f64, y: f64, r: f64) {
        if c.hidden > 0 {
            return;
        }
        self.cat_xy = (c.x, c.y);
        for i in 0..self.humans.len() {
            let h = &self.humans[i];
            if h.is_offender() && h.mode != "booked" && !h.dead && dist2(h.x, h.y, x, y) < r * r {
                self.with_h(i, |g, h| {
                    let before = h.aware;
                    h.aware = (h.aware + 0.45).min(1.2);
                    if before < 1.0 && h.aware >= 1.0 {
                        h.on_alert(g);
                    }
                });
            }
        }
    }
    pub fn drop_litter(&mut self, x: f64, y: f64) -> u32 {
        self.next_litter += 1;
        let id = self.next_litter;
        self.litter.push(Litter { id, x, y, rot: rand1(TAU), kind: randi(0, 2), col: pick(&["#f24a4a", "#f2c94c", "#4ab0f2", "#7ad04a"]), gone: false });
        self.sound.play("litter", Some((x, y)));
        id
    }
    pub fn add_graffiti(&mut self, tx: i32, ty: i32, col: &'static str) -> usize {
        self.graffiti.push(Graffiti { tx, ty, p: 0.0, col, seed: randi(1, 1_000_000) as u32 });
        self.graffiti.len() - 1
    }
    pub fn spawn_pickup(&mut self, k: &'static str, at: Option<(f64, f64)>) {
        let (x, y) = match at {
            Some(p) => p,
            None => {
                let near = self.cat.as_ref().map(|c| (c.x, c.y));
                let (tx, ty) = self.world.random_ped_tile(near, 6.0 * T, 30.0 * T, None);
                ((tx as f64 + 0.5) * T, (ty as f64 + 0.5) * T)
            }
        };
        self.pickups.push(Pickup { k, x, y, t: 0.0, got: false });
    }
    pub fn on_hide(&mut self) {
        self.tip("hidden", "Hidden! Suspects can't see you while you sit still in a box or bush.");
    }

    // ---------- crime & justice ----------
    pub fn offense(&mut self, h: &mut Human, label: &str, report: Option<f64>, by: Option<u32>) {
        h.offense_at = Some((h.x, h.y, self.elapsed));
        h.label = label.to_string();
        if self.cat_sees(h) {
            self.flag(h, 2, label);
            return;
        }
        if let Some(t) = report {
            self.reports.push(Report { h: h.id, t, label: label.to_string(), by, done: false });
            return;
        }
        for c in &self.humans {
            if c.role != "civ" || c.dead || c.id == h.id || dist(c.x, c.y, h.x, h.y) > 6.0 * T || !self.world.los(c.x, c.y - 20.0, h.x, h.y - 20.0) {
                continue;
            }
            let by = c.id;
            self.reports.push(Report { h: h.id, t: rand(1.2, 2.6), label: label.to_string(), by: Some(by), done: false });
            return;
        }
    }
    pub fn flag(&mut self, h: &mut Human, level: u8, label: &str) {
        if h.dead || h.mode == "booked" || level <= h.flag {
            return;
        }
        let was = h.flag;
        h.flag = level;
        let name = h.name_for_toast();
        if level == 2 {
            h.lost = 0.0;
            self.sound.play("alert", None);
            let t = if was == 1 { format!("Got eyes on the {}!", name.to_lowercase()) } else { format!("Spotted: {}", name) };
            self.toast(&t, "#ff4a3a", label);
            if self.def.tutorial && h.role == "litter" {
                self.tip("litterbug", "A litterbug! Run up and touch them to write a ticket.");
            }
            if h.role == "jay" {
                self.tip("jay", "Jaywalker! Tickets for anyone crossing away from the zebra stripes.");
            }
            if h.role == "magpie" && !h.guilty {
                self.tip("tail", "That's the Magpie! Tail her without being seen. Once she robs the GEMS store, pounce!");
            }
            if !h.info.map(|i| i.minor).unwrap_or(true) {
                self.tip("struggle", "Big crooks struggle. When the ring appears, hit Pounce as the needle crosses the gold zone.");
            }
        } else {
            h.ping = Some(Ping { x: h.x + rand(-1.5, 1.5) * T, y: h.y + rand(-1.5, 1.5) * T, r: 3.6 * T, t: 4.0 });
            h.lost = 0.0;
            self.sound.play("report", None);
            let d = self.describe(h);
            self.toast(&format!("Report: {}", name), "#ff9a2a", &d);
        }
    }
    fn describe(&self, h: &Human) -> String {
        let l = &h.look;
        let cn = |c: &str| -> &'static str {
            match c {
                "#e85d5d" => "red",
                "#5d8de8" => "blue",
                "#f2c14e" => "yellow",
                "#6cc46c" => "green",
                "#b07ad9" => "purple",
                "#f28c3a" => "orange",
                "#4ac0c0" => "teal",
                "#ef6fa6" => "pink",
                "#ffffff" => "white",
                "#7a8a9a" => "grey",
                "#3a5a8a" => "navy",
                "#c9a27a" => "tan",
                "#f4f4f4" => "striped",
                "#3a3a4a" => "dark",
                "#5a2a6a" => "purple",
                "#2a4a3a" => "green",
                "#6a3a2a" => "brown",
                "#6a7a5a" => "olive",
                "#5a5a6a" => "grey",
                "#7a6a5a" => "brown",
                "#e8e8e8" => "white",
                "#1c1c24" => "black",
                _ => "odd",
            }
        };
        let mut bits = vec![];
        if l.hood {
            bits.push(format!("{} hoodie", cn(l.shirt)));
        } else if l.coat {
            bits.push("long coat, flat cap".into());
        } else if l.stripes {
            bits.push("striped shirt, mask".into());
        } else {
            bits.push(format!("{} top", cn(l.shirt)));
        }
        if l.hat == Some("rain") {
            bits.push("yellow rain hat".into());
        }
        if l.helmet.is_some() {
            bits.push("helmet".into());
        }
        bits.join(", ")
    }
    pub fn escape(&mut self, h: &mut Human, why: &str) {
        if h.dead {
            return;
        }
        h.dead = true;
        if h.flag == 0 {
            return;
        }
        self.trust -= if h.flag == 1 {
            4.0
        } else if h.info.map(|i| i.minor).unwrap_or(false) {
            6.0
        } else {
            10.0
        };
        self.stats_.escaped += 1;
        self.toast(&format!("{} got away", h.name_for_toast()), "#8a8aa0", if why == "left town" { "Left the district" } else { "Lost in the crowd" });
        self.sound.play("escape", None);
        self.fx.puff(h.x, h.y - 16.0, 8, "#c8c8d8");
        if h.role == "magpie" {
            self.end_shift(false, Some("The Magpie got away!".into()));
        }
    }
    fn tackle(&mut self, c: &mut Cat, h: &mut Human, pounce: bool) {
        if !h.guilty && h.role == "magpie" {
            if !pounce {
                return;
            }
            c.dizzy = 0.4;
            c.state = "land";
            c.st = 0.1;
            self.shake(0.2);
            h.aware = 1.2;
            h.on_alert(self);
            h.say("Can I help you, kitty?", 1.8, Some("#b05aff"));
            self.toast("No evidence yet!", "#b05aff", "Let her strike first, then pounce");
            return;
        }
        if !h.guilty {
            if !pounce {
                return;
            }
            h.mode = "fallen";
            h.timer = 1.6;
            h.angry = true;
            h.say(pick(&says::WRONG), 1.6, Some("#ff4a3a"));
            h.hop_up(120.0);
            self.trust -= 12.0;
            self.score = (self.score - 150).max(0);
            self.stats_.wrong += 1;
            self.combo = 0;
            self.sound.play("wrong", None);
            self.shake(0.35);
            c.dizzy = 0.6;
            c.state = "land";
            c.st = 0.1;
            self.fx.text(h.x, h.y - 56.0, "Wrong cat-ch! -150", "#ff6a6a", 18.0, 1.3);
            self.toast("That was an innocent citizen!", "#ff4a3a", "City trust drops");
            self.tip("innocent", "Only pounce people you saw breaking a rule. Wrong tackles cost City Trust.");
            return;
        }
        let silent = h.mode != "flee" && h.mode != "tired" && h.mode != "stunned" && h.aware < 1.0 && !h.alerted_once;
        self.hitstop = 0.085;
        self.shake(if pounce { 0.45 } else { 0.3 });
        self.cam.punch = 0.06;
        self.sound.play("tackle", None);
        self.fx.stars(h.x, h.y - 20.0, 8);
        self.fx.dust(h.x, h.y, 6);
        c.vx *= 0.2;
        c.vy *= 0.2;
        if c.state == "pounce" {
            c.state = "land";
            c.st = 0.14;
            c.z = 0.0;
            c.pcd = self.stats().pcd * 0.5;
        }
        if h.role == "magpie" {
            self.start_qte(c, h, pounce);
            return;
        }
        if h.info.map(|i| i.minor).unwrap_or(true) || silent || h.mode == "tired" || h.mode == "stunned" {
            self.book(c, h, silent);
        } else {
            self.start_qte(c, h, pounce);
        }
    }
    fn start_qte(&mut self, c: &mut Cat, h: &mut Human, pounce: bool) {
        let boss = h.role == "magpie";
        let easy = h.mode == "tired" || h.mode == "stunned";
        self.qte = Some(Qte {
            h: h.id,
            need: if boss { 2 + (h.max_hearts - h.hearts) } else { 1 },
            hits: 0,
            ang: -PI / 2.0,
            travelled: 0.0,
            speed: if boss { 5.2 + (h.max_hearts - h.hearts) as f64 * 0.8 } else { 4.4 },
            zone: rand(0.6, TAU - 0.6) - PI / 2.0,
            size: (if pounce { 1.05 } else { 0.8 }) + if easy { 0.35 } else { 0.0 } - if boss { 0.15 } else { 0.0 },
            flash: 0.0,
            result: None,
            rt: 0.0,
        });
        h.mode = "held";
        h.vx = 0.0;
        h.vy = 0.0;
        h.say(if boss { "Unhand me!" } else { "Let go!" }, 1.2, Some("#ff4a3a"));
        c.state = "qte";
        c.vx = 0.0;
        c.vy = 0.0;
        self.tip("struggle", "Hit Pounce when the needle is in the gold zone!");
    }
    fn update_qte(&mut self, dt: f64) {
        let press = self.input.tap_pounce();
        let Some(q) = self.qte.as_mut() else { return };
        if q.result.is_some() {
            q.rt -= dt;
            if q.rt <= 0.0 {
                self.resolve_qte();
            }
            return;
        }
        q.ang += q.speed * dt;
        q.travelled += q.speed * dt;
        q.flash = (q.flash - dt * 4.0).max(0.0);
        let tick = (q.travelled / (TAU / 8.0)).floor() != ((q.travelled - q.speed * dt) / (TAU / 8.0)).floor();
        let mut snd: Vec<&'static str> = vec![];
        let mut shake = 0.0;
        let mut stars_at = None;
        if tick {
            snd.push("qtick");
        }
        if press {
            let d = ang_diff(q.ang, q.zone).abs();
            if d < q.size / 2.0 {
                q.hits += 1;
                q.flash = 1.0;
                snd.push("qhit");
                shake = 0.15;
                stars_at = Some(q.h);
                if q.hits >= q.need {
                    q.result = Some("win");
                    q.rt = 0.25;
                } else {
                    q.zone = q.ang + PI + rand(-1.2, 1.2);
                    q.speed *= 1.14;
                    q.size *= 0.9;
                    q.travelled = 0.0;
                }
            } else {
                q.result = Some("lose");
                q.rt = 0.35;
                snd.push("qmiss");
                shake = 0.2;
            }
        } else if q.travelled > TAU * 2.6 {
            q.result = Some("lose");
            q.rt = 0.35;
            snd.push("qmiss");
        }
        for s in snd {
            self.sound.play(s, None);
        }
        if shake > 0.0 {
            self.shake(shake);
        }
        if let Some(id) = stars_at {
            if let Some(h) = self.humans.iter().find(|h| h.id == id) {
                let (x, y) = (h.x, h.y);
                self.fx.stars(x, y - 24.0, 5);
            }
        }
    }
    fn resolve_qte(&mut self) {
        let Some(q) = self.qte.take() else { return };
        let mut c = self.cat.take().unwrap();
        c.state = "move";
        if let Some(i) = self.humans.iter().position(|h| h.id == q.h) {
            self.with_h(i, |g, h| {
                if q.result == Some("win") {
                    if h.role == "magpie" && h.hearts > 1 {
                        h.hearts -= 1;
                        g.boss_break_free(&mut c, h);
                        return;
                    }
                    g.book(&mut c, h, false);
                } else {
                    h.mode = "flee";
                    h.boost = 1.0;
                    h.stamina = h.stamina.max(0.6);
                    h.say(if h.role == "magpie" { "Ta-ta, kitty!" } else { "Ha! Slippery!" }, 1.2, Some("#ff4a3a"));
                    let a = (h.y - c.y).atan2(h.x - c.x);
                    h.vx = a.cos() * 260.0;
                    h.vy = a.sin() * 260.0;
                    c.dizzy = 0.7;
                    g.fx.puff(h.x, h.y - 10.0, 5, "#ffffff");
                    if h.role == "magpie" {
                        g.smoke_bomb(h.x, h.y);
                    }
                }
            });
        }
        self.cat = Some(c);
    }
    fn boss_break_free(&mut self, c: &mut Cat, h: &mut Human) {
        h.mode = "flee";
        h.boost = 1.4;
        h.stamina = 1.0;
        h.run += 12.0;
        h.aware = 1.2;
        h.flee_t = 0.0;
        self.smoke_bomb(h.x, h.y);
        h.say(if h.hearts == 2 { "Not tonight, kitty!" } else { "You're persistent... for a cat!" }, 2.0, Some("#b05aff"));
        c.dizzy = 0.5;
        self.shake(0.4);
        self.slowmo = 0.5;
        self.spawn_pickup("gem", Some((h.x + rand(-20.0, 20.0), h.y + rand(-20.0, 20.0))));
        self.toast(&format!("The Magpie broke free! {} left", h.hearts), "#b05aff", "She dropped a gem");
        self.sound.play("book", None);
    }
    fn book(&mut self, c: &mut Cat, h: &mut Human, silent: bool) {
        let Some(info) = h.info else { return };
        let mut bonus = 1.0;
        let mut tags: Vec<&str> = vec![];
        if silent {
            bonus *= 2.0;
            tags.push("SILENT PAWS x2");
            self.stats_.silent += 1;
        }
        let in_act = h.mode == "spray" || h.offense_at.map(|o| self.elapsed - o.2 < 2.5).unwrap_or(false);
        if in_act {
            bonus *= 1.5;
            tags.push("IN THE ACT +50%");
            self.stats_.in_act += 1;
        }
        if h.flag == 0 && !in_act {
            bonus *= 1.25;
            tags.push("CAT'S INTUITION");
        }
        let win = self.stats().combo;
        self.combo = if self.elapsed - self.last_catch < win { self.combo + 1 } else { 1 };
        self.last_catch = self.elapsed;
        self.stats_.max_combo = self.stats_.max_combo.max(self.combo);
        let mult = (1.0 + 0.5 * (self.combo - 1) as f64).min(4.0);
        let pts = (info.pts * bonus * mult).round() as i64;
        self.score += pts;
        self.caught += 1;
        self.trust = (self.trust + 3.0).min(100.0);
        if let Some(e) = self.stats_.by_type.iter_mut().find(|e| e.0 == h.role) {
            e.1 += 1;
        } else {
            self.stats_.by_type.push((h.role, 1));
        }
        h.mode = "booked";
        h.timer = 1.4;
        h.angry = false;
        h.shocked = 0.0;
        h.vx = 0.0;
        h.vy = 0.0;
        h.say(if info.minor { pick(&says::CAUGHT_MINOR) } else { pick(&says::CAUGHT_MAJOR) }, 1.4, None);
        c.happy_t = 1.2;
        let verb = if info.minor { "TICKETED" } else { "BOOKED" };
        self.fx.text(h.x, h.y - 62.0, &format!("+{} {}", pts, verb), "#ffd23f", 22.0, 1.5);
        for (i, t) in tags.iter().enumerate() {
            self.fx.text(h.x, h.y - 84.0 - i as f64 * 20.0, t, "#7ae8ff", 15.0, 1.6);
        }
        if self.combo > 1 {
            self.fx.text(c.x, c.y - 48.0, &format!("COMBO x{:.1}", mult), "#ff8ad0", 17.0, 1.2);
        }
        self.sound.play(if info.minor { "ticket" } else { "book" }, None);
        if info.minor {
            self.fx.paper(h.x, h.y - 30.0);
        } else {
            self.fx.confetti(h.x, h.y - 30.0, 24);
        }
        match h.carry {
            Some("sack") => {
                self.fx.coins(h.x, h.y - 10.0, 8);
                for _ in 0..3 {
                    self.spawn_pickup("coin", Some((h.x + rand(-30.0, 30.0), h.y + rand(-20.0, 20.0))));
                }
            }
            Some("fish") => {
                for _ in 0..2 {
                    self.spawn_pickup("fish", Some((h.x + rand(-30.0, 30.0), h.y + rand(-20.0, 20.0))));
                }
                self.fx.text(h.x, h.y - 100.0, "Fish returned!", "#9ae8ff", 14.0, 1.3);
            }
            Some("wallet") => {
                self.spawn_pickup("coin", Some((h.x + rand(-20.0, 20.0), h.y + 10.0)));
                self.fx.text(h.x, h.y - 100.0, "Wallet returned!", "#9ae8ff", 14.0, 1.3);
            }
            _ => {}
        }
        h.carry = None;
        let touch = self.input.using_touch;
        if h.role == "litter" && self.def.tutorial {
            self.tip("pounce", if touch { "Nice! Tap Pounce to leap at fleeing suspects." } else { "Nice! Press Space to pounce. Great for runners." });
        }
        if self.caught == 2 {
            self.tip("sneak", if touch { "Hold Sneak to creep up unnoticed for a Silent Paws bonus." } else { "Hold C (or Ctrl) to sneak. Catch suspects before they notice you for Silent Paws x2." });
        }
        if self.caught == 3 {
            self.tip("meow", if touch { "Tap Meow to freeze runners near you for a moment." } else { "Press E to meow. It freezes nearby runners, but warns everyone you're here." });
        }
        if !self.def.endless && !self.def.boss && !self.quota_met && self.caught >= self.def.quota {
            self.quota_met = true;
            self.slowmo = 0.8;
            self.set_banner("Quota met!", "Keep patrolling for points or clock out");
            self.sound.play("whistle", None);
            self.tip("clockout", if touch { "Tap Clock out (top) to finish the shift, or keep patrolling." } else { "Press Enter to clock out, or keep patrolling for bonus points." });
        }
        if h.role == "magpie" {
            self.slowmo = 1.6;
            self.fx.confetti(h.x, h.y - 30.0, 80);
            self.shake(0.6);
            self.set_banner("Case closed!", "The Magpie is behind bars");
            self.ending = 2.6;
            self.end_win = true;
            self.sound.play("win", None);
        }
    }
    pub fn finish_booking(&mut self, h: &mut Human) {
        if (h.role == "litter" || h.role == "jay") && rnd() < 0.85 {
            h.mode = "reform";
            h.timer = 1.5;
            h.say(pick(&says::REFORM), 1.5, Some("#3ab06a"));
            h.happy = true;
            return;
        }
        h.dead = true;
        self.fx.puff(h.x, h.y - 16.0, 8, "#ffffff");
    }
    pub fn meow(&mut self, c: &mut Cat) {
        let s = self.stats();
        self.cat_xy = (c.x, c.y);
        c.mcd = s.mcd;
        self.sound.meow(0.85, 0.5, None);
        self.fx.ring(c.x, c.y - 12.0, s.meow_r, "#ffffff");
        self.fx.ring(c.x, c.y - 12.0, s.meow_r * 0.6, "#ffd23f");
        self.fx.text(c.x, c.y - 50.0, "MEOW!", "#ffffff", 26.0, 0.9);
        self.shake(0.2);
        c.sy = 1.25;
        c.sx = 0.85;
        c.hidden = 0;
        c.hide_t = -0.5;
        let mut stunned = 0;
        for i in 0..self.humans.len() {
            if !self.humans[i].catchable() {
                continue;
            }
            let (cx, cy) = (c.x, c.y);
            stunned += self.with_h(i, |g, h| {
                let mut st = 0;
                let d = dist(h.x, h.y, cx, cy);
                if d < s.meow_r {
                    if h.guilty && matches!(h.mode, "flee" | "tired" | "walk" | "spray") {
                        h.mode = "stunned";
                        h.stun = if h.role == "magpie" { 0.8 } else { 1.4 };
                        h.shocked = 1.4;
                        h.hop_up(130.0);
                        st = 1;
                        h.alerted_once = true;
                    } else {
                        h.hop_up(110.0);
                        h.shocked = 0.8;
                    }
                }
                if h.is_offender() && d < s.meow_r * 2.0 {
                    h.aware = 1.2;
                    if h.guilty && h.mode != "stunned" && h.mode != "held" {
                        h.on_alert(g);
                    }
                }
                st
            });
        }
        let mut pigeons = std::mem::take(&mut self.pigeons);
        for p in pigeons.iter_mut() {
            if dist(p.x, p.y, c.x, c.y) < s.meow_r * 1.5 {
                p.scare(c.x, c.y, self);
            }
        }
        self.pigeons = pigeons;
        if stunned > 0 {
            let t = if stunned > 1 { format!("{} FROZEN!", stunned) } else { "FROZEN!".to_string() };
            self.fx.text(c.x, c.y - 74.0, &t, "#7ae8ff", 16.0, 1.0);
        }
    }
    pub fn smoke_bomb(&mut self, x: f64, y: f64) {
        self.smokes.push(Smoke { x, y, r: 78.0, t: 3.6 });
        self.fx.smoke(x, y, 22);
        self.sound.play("smoke", Some((x, y)));
        self.shake(0.15);
    }

    // ---------- UI messaging ----------
    pub fn toast(&mut self, text: &str, col: &'static str, sub: &str) {
        self.toasts.insert(0, Toast { text: text.into(), col, sub: sub.into(), t: 3.4 });
        self.toasts.truncate(3);
    }
    pub fn tip(&mut self, key: &'static str, text: &str) {
        if self.tips_shown.contains(&key) {
            return;
        }
        self.tips_shown.push(key);
        self.tip_q.push(Tip { text: text.into(), t: 6.5 });
    }
    pub fn set_banner(&mut self, text: &str, sub: &str) {
        self.banner = Some(Banner { text: text.into(), sub: sub.into(), t: 0.0, m: 2.2 });
    }
    pub fn shake(&mut self, v: f64) {
        if self.save.shake {
            self.trauma = (self.trauma + v).min(1.0);
        }
    }

    // ---------- spawning director ----------
    fn active_offenders(&self) -> i64 {
        self.humans.iter().filter(|h| h.is_offender() && !h.dead && h.mode != "reform").count() as i64
    }
    fn spawn_offender(&mut self) {
        let def = self.def;
        let has_scooter = self.humans.iter().any(|h| h.role == "scooter" && !h.dead);
        let entries: Vec<(&'static str, f64)> = def.crimes.iter().copied().filter(|(k, _)| *k != "scooter" || !has_scooter).collect();
        let sum: f64 = entries.iter().map(|e| e.1).sum();
        let mut r = rnd() * sum;
        let mut role = entries[0].0;
        for (k, v) in &entries {
            r -= v;
            if r <= 0.0 {
                role = k;
                break;
            }
        }
        let near = def.tutorial && self.caught < 2;
        let (cx, cy) = self.cxy();
        let w = &self.world;
        let side = |x: i32, y: i32| w.tile(x, y) == tl::SIDE;
        let mut tile = (0, 0);
        for _ in 0..40 {
            let t = w.random_ped_tile(Some((cx, cy)), if near { 7.0 } else { 9.0 } * T, if near { 12.0 } else { 22.0 } * T, if role == "scooter" { Some(&side) } else { None });
            tile = t;
            let (px, py) = ((t.0 as f64 + 0.5) * T, (t.1 as f64 + 0.5) * T);
            if !self.on_screen(px, py, 30.0) {
                break;
            }
        }
        let id = self.new_id();
        let mut h = Human::new(id, (tile.0 as f64 + 0.5) * T, (tile.1 as f64 + 0.5) * T, role);
        if near {
            h.crime_t = rand(2.5, 4.0);
        }
        self.humans.push(h);
        if !self.save.seen_crimes.contains_key(role) {
            self.save.seen_crimes.insert(role.to_string(), serde_json::Value::from(1));
        }
    }

    // ---------- update ----------
    pub fn update(&mut self, rdt: f64) {
        self.time += rdt;
        self.sound.listener = self.cxy();
        match self.state {
            State::Title => {
                self.update_attract(rdt);
                return;
            }
            State::Results => {
                self.update_messages(rdt);
                self.fx.update(rdt.min(1.0 / 30.0));
                return;
            }
            State::Paused => return,
            State::Play => {}
        }
        if self.input.tap_pause() && self.ending <= 0.0 {
            self.state = State::Paused;
            self.sound.music_intensity(0.0);
            return;
        }
        if self.quota_met && self.input.tap_clockout() && self.ending <= 0.0 {
            self.end_shift(true, None);
            return;
        }
        if self.hitstop > 0.0 {
            self.hitstop -= rdt;
            self.update_camera(rdt);
            return;
        }
        let s = self.stats();
        {
            let c = self.cat.as_mut().unwrap();
            let want_eyes = self.input.act_eyes() && c.focus > 0.02;
            if want_eyes && !self.eyes_on && c.focus < 0.15 {
                self.eyes_on = false;
            } else {
                self.eyes_on = want_eyes;
            }
            if self.eyes_on {
                c.focus = (c.focus - rdt * s.eyes_drain).max(0.0);
            } else {
                c.focus = (c.focus + rdt * 0.07).min(1.0);
            }
        }
        if self.eyes_on && !self.tips_shown.contains(&"eyes2") {
            self.tip("eyes2", "Cat Eyes: guilty people glow red, even if nobody reported them.");
        }
        let mut ts = 1.0;
        if self.slowmo > 0.0 {
            self.slowmo -= rdt;
            ts = 0.3;
        }
        if self.eyes_on {
            ts = f64::min(ts, 0.55);
        }
        self.time_scale = lerp(self.time_scale, ts, 1.0 - (-rdt * 12.0).exp());
        let dt = rdt.min(1.0 / 30.0) * self.time_scale;
        let cat_dt = rdt.min(1.0 / 30.0) * self.time_scale.max(if self.eyes_on { 0.85 } else { 0.0 });
        if self.qte.is_some() {
            self.update_qte(rdt.min(1.0 / 30.0));
            self.fx.update(dt * 0.3);
            self.update_camera(rdt);
            self.update_messages(rdt);
            return;
        }
        self.elapsed += dt;
        if !self.def.endless {
            self.clock -= dt;
        } else {
            self.clock += dt;
        }
        self.light_t += dt;
        let mut c = self.cat.take().unwrap();
        self.cat_xy = (c.x, c.y);
        c.update(self, cat_dt);
        self.cat_xy = (c.x, c.y);
        self.cat = Some(c);
        let (cx, cy) = self.cat_xy;
        self.sound.listener = (cx, cy);
        self.cat_field_t -= dt;
        if self.cat_field_t <= 0.0 {
            self.cat_field_t = 0.25;
            self.cat_field = self.world.bfs(&[((cx / T).floor() as i32, (cy / T).floor() as i32)]);
        }
        for i in 0..self.humans.len() {
            self.with_h(i, |g, h| h.update(g, dt));
        }
        // separation between people
        let n = self.humans.len();
        for i in 0..n {
            if self.humans[i].dead || self.humans[i].inside {
                continue;
            }
            for j in i + 1..n {
                if self.humans[j].dead || self.humans[j].inside {
                    continue;
                }
                let dx = self.humans[j].x - self.humans[i].x;
                let dy = self.humans[j].y - self.humans[i].y;
                let d2 = dx * dx + dy * dy;
                if d2 < 324.0 && d2 > 0.01 {
                    let d = d2.sqrt();
                    let p = (18.0 - d) / d * 0.5;
                    self.humans[i].x -= dx * p * 0.5;
                    self.humans[i].y -= dy * p * 0.5;
                    self.humans[j].x += dx * p * 0.5;
                    self.humans[j].y += dy * p * 0.5;
                }
            }
        }
        // cat vs people
        let mut c = self.cat.take().unwrap();
        if c.state == "pounce" {
            let mut hit = self.humans.iter().position(|h| h.catchable() && h.mode != "held" && h.guilty && dist(c.x, c.y, h.x, h.y) < c.r + h.r + 10.0);
            if hit.is_none() {
                hit = self.humans.iter().position(|h| h.catchable() && h.mode != "held" && !h.guilty && dist(c.x, c.y, h.x, h.y) < c.r + h.r - 2.0);
            }
            if let Some(i) = hit {
                self.with_h(i, |g, h| g.tackle(&mut c, h, true));
            }
        }
        for i in 0..self.humans.len() {
            let h = &self.humans[i];
            if !h.catchable() || h.mode == "held" {
                continue;
            }
            let d = dist(c.x, c.y, h.x, h.y);
            if c.state == "move" && d < c.r + h.r + 3.0 {
                if h.guilty && (h.flag > 0 || h.mode == "spray" || self.eyes_on) {
                    self.with_h(i, |g, h| g.tackle(&mut c, h, false));
                    break;
                }
                if d > 0.01 {
                    let p = (c.r + h.r + 3.0 - d) / d * 0.5;
                    let h = &mut self.humans[i];
                    h.x += (h.x - c.x) * p;
                    h.y += (h.y - c.y) * p;
                }
            }
        }
        self.cat = Some(c);
        let mut cars = std::mem::take(&mut self.cars);
        let others: Vec<(usize, f64, f64)> = cars.iter().map(|c| (c.lane.id, c.pos, c.l)).collect();
        for (i, car) in cars.iter_mut().enumerate() {
            let o: Vec<(usize, f64, f64)> = others.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, v)| *v).collect();
            car.update(self, &o, dt);
        }
        self.cars = cars;
        let mut pigeons = std::mem::take(&mut self.pigeons);
        for p in pigeons.iter_mut() {
            p.update(self, dt);
        }
        pigeons.retain(|p| !p.dead);
        pigeons.extend(std::mem::take(&mut self.pigeons));
        self.pigeons = pigeons;
        self.flock_t -= dt;
        if self.flock_t <= 0.0 {
            self.flock_t = 18.0;
            if !self.world.pigeon_spots.is_empty() {
                let i = (rnd() * self.world.pigeon_spots.len() as f64) as usize % self.world.pigeon_spots.len();
                let s = (self.world.pigeon_spots[i].x, self.world.pigeon_spots[i].y);
                if !self.on_screen(s.0, s.1, 0.0) && self.pigeons.iter().filter(|p| dist(p.x, p.y, s.0, s.1) < 100.0).count() < 2 {
                    self.spawn_flock(s);
                }
            }
        }
        // reports
        for ri in 0..self.reports.len() {
            self.reports[ri].t -= dt;
            if self.reports[ri].t <= 0.0 {
                self.reports[ri].done = true;
                let (hid, label, by) = (self.reports[ri].h, self.reports[ri].label.clone(), self.reports[ri].by);
                if let Some(i) = self.humans.iter().position(|h| h.id == hid) {
                    let ok = { let h = &self.humans[i]; !h.dead && h.guilty && h.mode != "booked" };
                    if ok {
                        self.with_h(i, |g, h| g.flag(h, 1, &label));
                        if let Some(b) = by.and_then(|b| self.humans.iter_mut().find(|h| h.id == b && !h.dead)) {
                            let t = match label.as_str() {
                                "Littering" => "Hey! Litterbug!",
                                "Shoplifting" => "Stop, thief!",
                                _ => "Officer! Over here!",
                            };
                            b.say(t, 1.8, Some("#ff9a2a"));
                            b.hop_up(100.0);
                        }
                    }
                }
            }
        }
        self.reports.retain(|r| !r.done);
        // tracking flagged suspects
        let eyes = self.eyes_on;
        for i in 0..self.humans.len() {
            let h = &self.humans[i];
            if h.dead || !h.guilty || matches!(h.mode, "booked" | "held" | "reform") {
                continue;
            }
            self.with_h(i, |g, h| {
                let sees = g.cat_sees(h);
                let (cx, cy) = g.cxy();
                if h.flag == 1 {
                    if let Some(p) = &mut h.ping {
                        p.t -= dt;
                        if p.t <= 0.0 {
                            *p = Ping { x: h.x + rand(-1.6, 1.6) * T, y: h.y + rand(-1.6, 1.6) * T, r: 3.6 * T, t: 4.0 };
                        }
                    }
                    if sees && (dist(cx, cy, h.x, h.y) < 4.5 * T || eyes) {
                        let l = h.label.clone();
                        g.flag(h, 2, &l);
                    }
                }
                if h.flag > 0 {
                    if sees {
                        h.lost = 0.0;
                        h.seen_t += dt;
                    } else if !h.inside {
                        h.lost += dt;
                        let lim = if h.role == "magpie" {
                            32.0
                        } else if h.flag == 2 {
                            13.0
                        } else {
                            28.0
                        };
                        if h.lost > lim {
                            g.escape(h, "lost");
                        }
                    }
                }
            });
        }
        self.humans.retain(|h| !h.dead);
        // population
        let civs = self.humans.iter().filter(|h| h.role == "civ").count();
        if civs < self.def.civ {
            let (x, y) = self.world.random_ped_tile(Some((cx, cy)), 12.0 * T, 40.0 * T, None);
            let id = self.new_id();
            self.humans.push(Human::new(id, (x as f64 + 0.5) * T, (y as f64 + 0.5) * T, "civ"));
        }
        // offender director
        let prog = if self.def.endless { clamp(self.elapsed / 300.0, 0.0, 1.0) } else { clamp(self.elapsed / self.def.time, 0.0, 1.0) };
        let max_off = if self.def.endless { lerp(3.0, self.def.max_off as f64, prog).round() as i64 } else { self.def.max_off };
        self.spawn_t -= dt;
        if self.spawn_t <= 0.0 {
            self.spawn_t = lerp(self.def.rate.0, self.def.rate.1, prog) * rand(0.8, 1.2);
            if self.active_offenders() < max_off {
                self.spawn_offender();
            }
        }
        if self.def.boss {
            self.update_boss(dt);
        }
        // pickups
        self.pick_t -= dt;
        if self.pick_t <= 0.0 {
            self.pick_t = 6.0;
            if self.pickups.iter().filter(|p| p.k == "fish").count() < 5 {
                self.spawn_pickup("fish", None);
            }
        }
        self.catnip_t -= dt;
        if self.catnip_t <= 0.0 {
            self.catnip_t = rand(45.0, 65.0);
            if !self.pickups.iter().any(|p| p.k == "catnip") {
                self.spawn_pickup("catnip", None);
            }
        }
        let cstate = self.cat.as_ref().unwrap().state;
        let mut got = vec![];
        for (i, p) in self.pickups.iter_mut().enumerate() {
            p.t += dt;
            if dist(p.x, p.y, cx, cy) < 24.0 && cstate != "qte" {
                p.got = true;
                got.push(i);
            }
        }
        for i in got {
            let (k, px, py) = (self.pickups[i].k, self.pickups[i].x, self.pickups[i].y);
            match k {
                "fish" => {
                    self.fish_earned += 1;
                    self.score += 20;
                    self.sound.play("coin", None);
                    self.fx.text(px, py - 20.0, "+1 fish", "#9ae8ff", 14.0, 0.9);
                }
                "coin" => {
                    self.fish_earned += 2;
                    self.score += 50;
                    self.sound.play("coin", None);
                    self.fx.text(px, py - 20.0, "+2 fish", "#ffd23f", 14.0, 0.9);
                }
                "gem" => {
                    self.fish_earned += 5;
                    self.score += 300;
                    self.sound.play("star", None);
                    self.fx.text(px, py - 20.0, "+300 gem", "#a7e8ff", 16.0, 1.0);
                }
                "catnip" => {
                    self.cat.as_mut().unwrap().zoom = 7.0;
                    self.sound.play("catnip", None);
                    self.toast("Catnip zoomies!", "#7ae87a", "Super speed, endless sprint");
                    self.fx.confetti(cx, cy - 20.0, 20);
                }
                _ => {}
            }
        }
        self.pickups.retain(|p| !p.got);
        let mut tidy = vec![];
        for l in self.litter.iter_mut() {
            if !l.gone && dist2(l.x, l.y, cx, cy) < 400.0 {
                l.gone = true;
                tidy.push((l.x, l.y));
            }
        }
        for (x, y) in tidy {
            self.score += 10;
            self.stats_.litter += 1;
            self.sound.play("litter", None);
            self.fx.text(x, y - 16.0, "+10 tidy", "#b4ff9a", 13.0, 0.8);
        }
        self.litter.retain(|l| !l.gone);
        // marbles
        let mut slip = false;
        {
            let c = self.cat.as_mut().unwrap();
            for m in self.marbles.iter_mut() {
                m.t -= dt;
                if m.t > 0.0 && c.state == "move" && c.slip <= 0.0 && dist2(m.x, m.y, c.x, c.y) < 26.0 * 26.0 {
                    c.slip = 0.9;
                    m.t = 0.0;
                    slip = true;
                }
            }
        }
        if slip {
            self.sound.play("slip", None);
            self.fx.text(cx, cy - 40.0, "Whoa!", "#fff", 16.0, 0.8);
            self.tip("marble", "Marbles! Jump over them with a pounce.");
        }
        self.marbles.retain(|m| m.t > 0.0);
        for s in self.smokes.iter_mut() {
            s.t -= dt;
        }
        self.smokes.retain(|s| s.t > 0.0);
        for b in self.world.buildings.iter_mut() {
            if b.alarm > 0.0 {
                b.alarm -= dt;
            }
        }
        self.fx.update(dt);
        let chasing = self.humans.iter().any(|h| h.flag > 0 && (h.mode == "flee" || h.mode == "tired") && dist(h.x, h.y, cx, cy) < 14.0 * T);
        let inten = if chasing {
            1.0
        } else if self.humans.iter().any(|h| h.flag > 0) {
            0.35
        } else {
            0.0
        };
        self.sound.music_intensity(inten);
        self.update_camera(rdt);
        self.update_messages(rdt);
        if self.ending > 0.0 {
            self.ending -= rdt;
            if self.ending <= 0.0 {
                let (w, why) = (self.end_win, self.end_why.clone());
                self.end_shift(w, if why.is_empty() { None } else { Some(why) });
            }
        } else if self.trust <= 0.0 {
            self.end_shift(false, Some("Suspended! City trust hit zero.".into()));
        } else if !self.def.endless && self.clock <= 0.0 {
            let ok = !self.def.boss && self.caught >= self.def.quota;
            let why = if self.def.boss {
                "Time's up! The Magpie slipped away.".to_string()
            } else if ok {
                "Clocked out at the bell.".to_string()
            } else {
                format!("Quota missed: {} of {}.", self.caught, self.def.quota)
            };
            self.end_shift(ok, Some(why));
        }
        if !self.def.endless && self.clock < 10.0 && self.clock > 0.0 && self.clock.floor() != (self.clock + dt).floor() {
            self.sound.play("qtick", None);
        }
    }
    fn update_messages(&mut self, rdt: f64) {
        for t in self.toasts.iter_mut() {
            t.t -= rdt;
        }
        self.toasts.retain(|t| t.t > 0.0);
        if self.tip_cur.is_none() && !self.tip_q.is_empty() {
            self.tip_cur = Some(self.tip_q.remove(0));
        }
        if let Some(t) = &mut self.tip_cur {
            t.t -= rdt;
            if t.t <= 0.0 {
                self.tip_cur = None;
            }
        }
        if let Some(b) = &mut self.banner {
            b.t += rdt;
            if b.t > b.m {
                self.banner = None;
            }
        }
    }
    fn update_boss(&mut self, dt: f64) {
        let Some(jewel) = self.world.jewel else { return };
        let Some(bid) = self.boss_h else {
            self.boss_t -= dt;
            if self.boss_t <= 0.0 {
                let (cx, cy) = self.cxy();
                let t = self.world.random_ped_tile(Some((cx, cy)), 12.0 * T, 30.0 * T, None);
                let id = self.new_id();
                let mut h = Human::new(id, (t.0 as f64 + 0.5) * T, (t.1 as f64 + 0.5) * T, "magpie");
                h.max_hearts = if self.def.hard { 4 } else { 3 };
                h.hearts = h.max_hearts;
                h.walk = 80.0;
                h.shop = Some(jewel);
                let d = self.world.buildings[jewel].door;
                h.go_to(self, d.0, d.1, None);
                h.plan = "toShop";
                self.humans.push(h);
                self.boss_h = Some(id);
                self.toast("Tip-off: the Magpie is in town", "#b05aff", "She's heading for the GEMS store");
            }
            return;
        };
        let Some(i) = self.humans.iter().position(|h| h.id == bid) else { return };
        self.with_h(i, |g, h| {
            if h.mode == "flee" || h.mode == "tired" {
                let (cx, cy) = g.cxy();
                let d = dist(h.x, h.y, cx, cy);
                h.smoke_cd -= dt;
                h.marble_cd -= dt;
                if h.mode == "flee" && d < 3.4 * T && h.smoke_cd <= 0.0 {
                    g.smoke_bomb(h.x, h.y);
                    h.boost = 1.1;
                    h.smoke_cd = rand(5.0, 7.0) - (h.max_hearts - h.hearts) as f64;
                    h.say(pick(&["Poof!", "Catch me if you can!", "Smoke and mirrors!"]), 1.2, Some("#b05aff"));
                    g.tip("smoke", "Smoke blocks your sight and slows you. Go around it!");
                }
                if h.mode == "flee" && d < 8.0 * T && h.marble_cd <= 0.0 {
                    g.marbles.push(Marble { x: h.x, y: h.y, t: 9.0, seed: randi(1, 100000) as u32 });
                    h.marble_cd = if self.def.hard { rand(2.5, 4.0) } else { rand(3.5, 5.5) };
                }
            }
        });
    }
    fn update_camera(&mut self, rdt: f64) {
        let Some(c) = self.cat.as_ref() else { return };
        let mut tx = c.x + c.vx * 0.28;
        let mut ty = c.y - 16.0 + c.vy * 0.28;
        let mut best = None;
        let mut bd = 9.0 * T;
        for h in &self.humans {
            if h.flag == 2 && (h.mode == "flee" || h.mode == "tired") {
                let d = dist(h.x, h.y, c.x, c.y);
                if d < bd {
                    bd = d;
                    best = Some((h.x, h.y));
                }
            }
        }
        if let Some((bx, by)) = best {
            tx = lerp(tx, bx, 0.3);
            ty = lerp(ty, by, 0.3);
        }
        let k = 1.0 - (-rdt * 5.0).exp();
        self.cam.x = lerp(self.cam.x, tx, k);
        self.cam.y = lerp(self.cam.y, ty, k);
        self.cam.punch = (self.cam.punch - rdt * 0.3).max(0.0);
        let want_z = self.base_zoom
            * if self.qte.is_some() {
                1.25
            } else if self.eyes_on {
                0.92
            } else {
                1.0
            }
            + self.cam.punch;
        self.cam.z = lerp(self.cam.z, want_z, 1.0 - (-rdt * 6.0).exp());
        let (ww, wh) = (self.world.w as f64 * T, self.world.h as f64 * T);
        let hw = self.vw / 2.0 / self.cam.z;
        let hh = self.vh / 2.0 / self.cam.z;
        self.cam.x = clamp(self.cam.x, hw.min(ww / 2.0), (ww - hw).max(ww / 2.0));
        self.cam.y = clamp(self.cam.y, hh.min(wh / 2.0), (wh - hh).max(wh / 2.0));
        self.trauma = (self.trauma - rdt * 1.8).max(0.0);
    }
    fn update_attract(&mut self, rdt: f64) {
        let dt = rdt.min(1.0 / 30.0);
        self.light_t += dt;
        let mut fake = Cat::new(-9999.0, -9999.0);
        fake.hidden = 1;
        self.cat = Some(fake);
        self.cat_xy = (-9999.0, -9999.0);
        if self.cat_field.is_empty() {
            self.cat_field = self.world.bfs(&[(1, 1)]);
        }
        for i in 0..self.humans.len() {
            self.with_h(i, |g, h| h.update(g, dt));
        }
        self.humans.retain(|h| !h.dead);
        let mut cars = std::mem::take(&mut self.cars);
        let others: Vec<(usize, f64, f64)> = cars.iter().map(|c| (c.lane.id, c.pos, c.l)).collect();
        for (i, car) in cars.iter_mut().enumerate() {
            let o: Vec<(usize, f64, f64)> = others.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, v)| *v).collect();
            car.update(self, &o, dt);
        }
        self.cars = cars;
        let mut pigeons = std::mem::take(&mut self.pigeons);
        for p in pigeons.iter_mut() {
            p.update(self, dt);
        }
        self.pigeons = pigeons;
        self.fx.update(dt);
        let a = self.time * 0.05;
        let (ww, wh) = (self.world.w as f64 * T, self.world.h as f64 * T);
        self.cam.z = self.base_zoom * 0.9;
        self.cam.x = ww / 2.0 + a.cos() * ww * 0.28;
        self.cam.y = wh / 2.0 + (a * 1.3).sin() * wh * 0.25;
    }

    // ---------- flow ----------
    /// Back to the title screen, keeping the current city as the backdrop (UI.toMenu in the HTML build).
    pub fn to_menu(&mut self) {
        self.state = State::Title;
        self.cat = None;
        self.cat_xy = (-9999.0, -9999.0);
        self.qte = None;
        self.eyes_on = false;
        self.humans.retain(|h| h.role == "civ" && !h.dead);
        self.smokes.clear();
        self.cat_field.clear();
        self.sound.music_start(Mood::Menu);
        self.sound.music_intensity(0.0);
    }
    /// Coat ownership lives in the unknown-key map, like the web build's `owned`.
    pub fn owns_look(&self, look: &str) -> bool {
        if look == "tabby" {
            return true;
        }
        self.save.extra.get("owned").and_then(|v| v.get(look)).and_then(|v| v.as_bool()).unwrap_or(false)
    }

    /// Buy a coat if it is not owned yet (taking its fish treats), then wear it. Returns false if too poor.
    pub fn buy_or_wear_look(&mut self, idx: usize) -> bool {
        let (key, _) = crate::art::CAT_LOOKS[idx];
        if !self.owns_look(key) {
            let cost = COAT_COSTS[idx];
            if self.save.fish < cost {
                return false;
            }
            self.save.fish -= cost;
            let mut owned = self.save.extra.get("owned").and_then(|v| v.as_object().cloned()).unwrap_or_default();
            owned.insert(key.into(), serde_json::Value::Bool(true));
            self.save.extra.insert("owned".into(), serde_json::Value::Object(owned));
        }
        self.set_look(key);
        true
    }

    pub fn set_look(&mut self, look: &str) {
        self.save.look = look.to_string();
        self.cat_colors = cat_look(look);
        self.persist();
    }
    pub fn pause(&mut self) {
        if self.state == State::Play {
            self.state = State::Paused;
            self.sound.music_intensity(0.0);
        }
    }
    /// Screen rect (CSS px) of the green clock-out pill, when it is showing.
    pub fn clock_btn(&self) -> Option<(f64, f64, f64, f64)> {
        if self.state != State::Play || !self.quota_met || self.def.boss || self.cat.is_none() {
            return None;
        }
        let m = self.mobile;
        let pad = if m { 8.0 } else { 14.0 };
        let bw = if m { 120.0 } else { 160.0 };
        Some((self.vw / 2.0 - bw / 2.0, pad + if m { 46.0 } else { 56.0 }, bw, if m { 24.0 } else { 26.0 }))
    }
    pub fn resume(&mut self) {
        self.state = State::Play;
    }
    pub fn end_shift(&mut self, win: bool, why: Option<String>) {
        if self.state != State::Play {
            return;
        }
        self.state = State::Results;
        let def = self.def;
        let mut win = win;
        let mut stars = 0;
        if win {
            stars = 1;
            if self.score >= def.stars.0 {
                stars = 2;
            }
            if self.score >= def.stars.1 {
                stars = 3;
            }
        }
        if def.endless {
            stars = if self.score >= def.stars.1 {
                3
            } else if self.score >= def.stars.0 {
                2
            } else if self.score > 1000 {
                1
            } else {
                0
            };
            win = true;
        }
        let fish = self.score / 45 + self.fish_earned;
        let s = &mut self.save;
        s.fish += fish;
        let mut new_best = false;
        if def.endless {
            if self.score > s.patrol_best {
                s.patrol_best = self.score;
                new_best = true;
            }
        } else if let Some(idx) = self.shift_idx {
            let n = SHIFTS.len() as i64;
            let i = idx as i64;
            if win && i + 1 > s.unlocked - 1 && i + 1 < n {
                s.unlocked = s.unlocked.max(i + 2);
            }
            if win && i == n - 1 {
                s.unlocked = n;
            }
            // Saves hold five entries, like the web build's, so make room for a later shift.
            if s.stars.len() <= idx {
                s.stars.resize(idx + 1, 0);
            }
            if s.best.len() <= idx {
                s.best.resize(idx + 1, 0);
            }
            if stars > s.stars[idx] {
                s.stars[idx] = stars;
            }
            if self.score > s.best[idx] {
                s.best[idx] = self.score;
                new_best = true;
            }
        }
        // Lifetime fish count lives in the unknown-key map, so older and newer builds keep it.
        let fish_total = self.save.extra.get("fishTotal").and_then(|v| v.as_i64()).unwrap_or(0) + fish;
        self.save.extra.insert("fishTotal".into(), serde_json::Value::from(fish_total));
        let mut badges = self.save.extra.get("badges").and_then(|v| v.as_object().cloned()).unwrap_or_default();
        let mut earned = Vec::new();
        for (id, name, _) in BADGES {
            if badges.contains_key(id) {
                continue;
            }
            let got = match id {
                "first" => self.caught >= 1,
                "sneaky" => self.stats_.silent >= 1,
                "combo5" => self.stats_.max_combo >= 5,
                "clean" => win && self.trust >= 100.0,
                "three" => stars == 3,
                "fish" => fish_total >= 200,
                "magpie" => win && def.boss,
                _ => false,
            };
            if got {
                badges.insert(id.into(), serde_json::Value::Bool(true));
                earned.push(name);
            }
        }
        self.save.extra.insert("badges".into(), serde_json::Value::Object(badges));
        // Bonus mission: pays 30 fish treats the first time it is completed.
        let mission_done = match def.name {
            "Maple Street" => self.caught >= 3 && self.stats_.wrong == 0,
            "Market Square" => self.stats_.silent >= 2,
            "Harbor Row" => self.fish_earned >= 5,
            "Downtown Lights" => self.stats_.max_combo >= 4,
            "The Midnight Heist" => win && self.trust >= 60.0,
            "Magpie's Return" => win && self.trust >= 80.0,
            _ => false,
        };
        let mut mission_now = false;
        if mission_done && mission_text(def.name).is_some() {
            let mut done = self.save.extra.get("missions").and_then(|v| v.as_object().cloned()).unwrap_or_default();
            let key = self.shift_idx.map(|i| i.to_string()).unwrap_or_default();
            if !done.contains_key(&key) {
                done.insert(key, serde_json::Value::Bool(true));
                mission_now = true;
                self.save.fish += 30;
                let total = self.save.extra.get("fishTotal").and_then(|v| v.as_i64()).unwrap_or(0) + 30;
                self.save.extra.insert("fishTotal".into(), serde_json::Value::from(total));
            }
            self.save.extra.insert("missions".into(), serde_json::Value::Object(done));
        }
        self.persist();
        let why = why.unwrap_or_else(|| if win { "Shift complete".into() } else { "Shift failed".into() });
        self.result = Some(ShiftResult { win, why, stars, fish, new_best, earned, mission_now });
        self.sound.play(if win { "win" } else { "lose" }, None);
        self.sound.music_intensity(0.0);
        self.results_delay = 0.4;
    }

    // ---------- rendering ----------
    /// Screen-space transform of the world for this frame: (offset x, offset y, zoom), CSS pixels.
    pub fn view(&self) -> (f64, f64, f64) {
        let z = self.cam.z;
        let (mut sx, mut sy) = (0.0, 0.0);
        if self.trauma > 0.0 {
            let t = self.trauma * self.trauma * 16.0;
            sx = ((self.time * 71.0).sin() + (self.time * 37.0).sin()) * 0.5 * t;
            sy = ((self.time * 63.0).cos() + (self.time * 29.0).sin()) * 0.5 * t;
        }
        (self.vw / 2.0 - self.cam.x * z + sx, self.vh / 2.0 - self.cam.y * z + sy, z)
    }

    /// Draws everything that sits on top of the static ground layer, in world space.
    pub fn render_world_overlay(&mut self, g: &mut Canvas) {
        let dpr = self.dpr;
        let (ox, oy, z) = self.view();
        g.clear();
        g.set_transform(dpr * z, 0.0, 0.0, dpr * z, dpr * ox, dpr * oy);
        // sprites are pre-drawn a little sharper than the resting zoom, like the city layer
        self.sprites.begin_frame(dpr * self.base_zoom * 1.15);
        let (cw, ch) = (self.world.w as f64 * T, self.world.h as f64 * T);
        let vx0 = (self.cam.x - self.vw / 2.0 / z - 40.0).floor().max(0.0);
        let vy0 = (self.cam.y - self.vh / 2.0 / z - 40.0).floor().max(0.0);
        let vx1 = (self.cam.x + self.vw / 2.0 / z + 40.0).ceil().min(cw);
        let vy1 = (self.cam.y + self.vh / 2.0 / z + 40.0).ceil().min(ch);
        let in_view = |x: f64, y: f64, m: f64| x > vx0 - m && x < vx1 + m && y > vy0 - m && y < vy1 + m;
        self.draw_decals(g, &in_view);
        enum It {
            H(usize),
            Car(usize),
            Tall(usize),
            Pg(usize),
            Cat,
        }
        let mut list: Vec<(f64, It)> = vec![];
        for (i, h) in self.humans.iter().enumerate() {
            if !h.inside && in_view(h.x, h.y, 80.0) {
                list.push((h.y, It::H(i)));
            }
        }
        for (i, c) in self.cars.iter().enumerate() {
            if in_view(c.x, c.y, 100.0) {
                list.push((c.y + if c.lane.axis == 'v' { c.l / 2.0 } else { 14.0 }, It::Car(i)));
            }
        }
        for &pi in &self.world.tall {
            let p = &self.world.props[pi];
            if in_view(p.x, p.y, 100.0) {
                list.push((p.y, It::Tall(pi)));
            }
        }
        for (i, p) in self.pigeons.iter().enumerate() {
            if in_view(p.x, p.y, 80.0) {
                list.push((p.y, It::Pg(i)));
            }
        }
        if self.state != State::Title {
            if let Some(c) = &self.cat {
                list.push((c.y, It::Cat));
            }
        }
        list.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        let eyes = self.eyes_on;
        for (_, it) in &list {
            match it {
                It::H(i) => {
                    let h = &self.humans[*i];
                    if (h.flag == 2 || (eyes && h.guilty)) && h.mode != "booked" && h.mode != "reform" {
                        g.ell(h.x, h.y, 16.0, 7.0, 0.0);
                        g.stroke_style(if eyes { "#ff3a5a" } else { "#ff4a3a" });
                        g.line_width(3.0);
                        g.stroke();
                    }
                    if eyes && h.guilty && h.mode != "booked" {
                        // stands in for the canvas shadowBlur glow
                        g.fill_rect_radial(h.x - 34.0, h.y - 64.0, 68.0, 76.0, h.x, h.y - 24.0, 0.0, 34.0, &[(0.0, "rgba(255,42,74,0.55)"), (1.0, "rgba(255,42,74,0)")]);
                    }
                    let lift = h.hop.max(0.0) * 1.1;
                    self.sprites.blit(g, human_sprite_key(h), (-34.0, -86.0 - lift, 68.0, 100.0 + lift), h.x, h.y, |c| {
                        c.translate(-h.x, -h.y);
                        draw_human(c, h, None);
                    });
                }
                It::Car(i) => {
                    let c = &self.cars[*i];
                    let night = self.night;
                    let k = sprites::key(("car", c.color, c.kind, night, c.braking));
                    g.save();
                    g.translate(c.x, c.y);
                    g.rotate(c.ang);
                    self.sprites.blit(g, k, (-52.0, -26.0, 104.0, 56.0), 0.0, 0.0, |cv| art::draw_car_body(cv, 0.0, 0.0, 0.0, c.color, c.kind, night, c.braking));
                    g.restore();
                    if c.honk > 0.0 {
                        g.font(FontId::Lilita, 14.0);
                        g.text_align(Align::Center);
                        g.outlined_text("HONK!", c.x, c.y - 30.0, "#fff", 3.0);
                    }
                }
                It::Tall(pi) => {
                    let p = &self.world.props[*pi];
                    let light = if p.t == "tlight" { self.light_state(p.axis) } else { 'g' };
                    let theme = &self.world.theme_name;
                    let night = self.night;
                    let (k, bx) = match p.t {
                        "tree" => {
                            let s = p.size;
                            (sprites::key(("tree", s.to_bits(), p.hue.to_bits(), theme.as_str())), (-30.0 * s - 4.0, -60.0 * s - 6.0, 60.0 * s + 8.0, 60.0 * s + 10.0))
                        }
                        "lamp" => (sprites::key(("lamp", night)), (-12.0, -64.0, 24.0, 70.0)),
                        _ => (sprites::key(("tall", p.t, light)), (-10.0, -64.0, 20.0, 70.0)),
                    };
                    self.sprites.blit(g, k, bx, p.x, p.y, |c| {
                        c.translate(-p.x, -p.y);
                        art::draw_tall_prop(c, p, theme, night, light);
                    });
                }
                It::Pg(i) => draw_pigeon(g, &self.pigeons[*i], self.time),
                It::Cat => self.draw_cat_full(g),
            }
        }
        self.fx.draw(g, true);
        for s in &self.smokes {
            let a = clamp(s.t / 1.2, 0.0, 1.0) * 0.55;
            g.global_alpha(a);
            g.circ(s.x, s.y, s.r);
            g.fill_style("#8a86a0");
            g.fill();
            g.global_alpha(1.0);
        }
        self.fx.draw(g, false);
        self.draw_overheads(g, &in_view);
        self.fx.draw_texts(g);
    }

    fn draw_cat_full(&self, g: &mut Canvas) {
        let Some(c) = &self.cat else { return };
        for t in &c.trail {
            g.global_alpha(t.l * 1.6);
            g.ell(t.x, t.y - 10.0, 10.0, 6.0, 0.0);
            if c.zoom > 0.0 {
                g.fill_style(&format!("hsl({},90%,65%)", (self.time * 500.0) % 360.0));
            } else {
                g.fill_style("#ffd9a8");
            }
            g.fill();
        }
        g.global_alpha(1.0);
        let s = self.stats();
        if c.pcd > 0.0 && c.state == "move" {
            g.begin_path();
            g.arc(c.x, c.y, 17.0, -PI / 2.0, -PI / 2.0 + TAU * (1.0 - c.pcd / s.pcd));
            g.stroke_style("rgba(255,255,255,0.7)");
            g.line_width(2.5);
            g.stroke();
        }
        if c.hidden > 0 {
            art::draw_hidden_cat(g, c, &self.cat_colors, self.time, c.hidden);
        } else {
            art::draw_cat(g, c, &self.cat_colors, self.time);
        }
        if c.stamina < 0.99 && c.hidden == 0 {
            let x = c.x + 22.0;
            let y = c.y - 30.0;
            g.begin_path();
            g.arc(x, y, 7.0, 0.0, TAU);
            g.fill_style("rgba(29,27,46,0.55)");
            g.fill();
            g.begin_path();
            g.move_to(x, y);
            g.arc(x, y, 6.0, -PI / 2.0, -PI / 2.0 + TAU * c.stamina);
            g.close_path();
            g.fill_style(if c.exhausted { "#ff6a4a" } else { "#7ae87a" });
            g.fill();
        }
        if c.dizzy > 0.0 {
            for i in 0..3 {
                let a = self.time * 6.0 + i as f64 * TAU / 3.0;
                g.star5(c.x + a.cos() * 12.0, c.y - 40.0 + a.sin() * 4.0, 4.0, 1.8);
                g.blob("#ffd23f", 1.0);
            }
        }
    }

    fn draw_decals(&self, g: &mut Canvas, in_view: &dyn Fn(f64, f64, f64) -> bool) {
        for gr in &self.graffiti {
            let x = gr.tx as f64 * T;
            let y = (gr.ty + 1) as f64 * T - art::FH + 16.0;
            if !in_view(x, y, 80.0) {
                continue;
            }
            let mut r = Mulberry32::new(gr.seed);
            g.save();
            g.begin_path();
            g.rect(x - 4.0, y - 6.0, T + 8.0, 46.0);
            g.clip();
            g.line_cap_round();
            g.line_join_round();
            let n = 5;
            let shown = gr.p * n as f64;
            let pts: Vec<(f64, f64)> = (0..=n).map(|i| (x + 4.0 + i as f64 * (T - 8.0) / n as f64, y + 8.0 + r.next() * 22.0)).collect();
            for (lw, col) in [(8.0, INK), (5.0, gr.col)] {
                g.stroke_style(col);
                g.line_width(lw);
                g.begin_path();
                g.move_to(pts[0].0, pts[0].1);
                let mut i = 1;
                while i as f64 <= shown.ceil() && i <= n {
                    let f = (shown - (i - 1) as f64).min(1.0);
                    let (px, py) = pts[i - 1];
                    let (qx, qy) = pts[i];
                    g.quad_to(px + (qx - px) * 0.5, py - 16.0 * if i % 2 == 1 { 1.0 } else { -0.4 }, px + (qx - px) * f, py + (qy - py) * f);
                    i += 1;
                }
                g.stroke();
            }
            if gr.p >= 1.0 {
                g.star5(x + T - 10.0, y + 6.0, 6.0, 2.5);
                g.blob("#ffffff", 1.2);
            }
            g.restore();
        }
        for b in &self.world.buildings {
            if b.alarm > 0.0 {
                let x = (b.door.0 as f64 + 0.5) * T;
                let y = (b.y + b.h) as f64 * T - art::FH + 4.0;
                if !in_view(x, y, 80.0) {
                    continue;
                }
                let on = (self.time * 6.0).floor() as i64 % 2 == 1;
                g.circ(x, y, 7.0);
                g.blob(if on { "#ff3a2a" } else { "#7a1a1a" }, 1.5);
                if on {
                    g.global_alpha(0.35);
                    g.circ(x, y, 22.0);
                    g.fill_style("#ff3a2a");
                    g.fill();
                    g.global_alpha(1.0);
                }
            }
        }
        for l in &self.litter {
            if in_view(l.x, l.y, 80.0) {
                draw_litter(g, l);
            }
        }
        for m in &self.marbles {
            if !in_view(m.x, m.y, 80.0) {
                continue;
            }
            let mut r = Mulberry32::new(m.seed);
            for i in 0..9 {
                let a = r.next() * TAU;
                let d = r.next() * 22.0;
                let (px, py) = (m.x + a.cos() * d, m.y + a.sin() * d * 0.7);
                g.circ(px, py, 3.2);
                g.blob(["#7ad0ff", "#ff7ab0", "#b4ff7a", "#ffd23f"][i % 4], 1.0);
                g.circ(px - 1.0, py - 1.0, 1.0);
                g.fill_style("#fff");
                g.fill();
            }
        }
        for p in &self.pickups {
            if !in_view(p.x, p.y, 80.0) {
                continue;
            }
            let bob = (self.time * 4.0 + p.x).sin() * 3.0;
            g.ell(p.x, p.y + 6.0, 9.0, 3.5, 0.0);
            g.fill_style("rgba(25,20,50,0.25)");
            g.fill();
            match p.k {
                "fish" => art::draw_fish(g, p.x, p.y - 6.0 + bob, 0.9, "#ff9a5a", (self.time * 3.0).sin() * 0.2),
                "coin" => {
                    g.circ(p.x, p.y - 6.0 + bob, 7.0);
                    g.blob("#ffd23f", 1.5);
                    g.fill_style("#b8860b");
                    g.font(FontId::NunitoX, 9.0);
                    g.text_align(Align::Center);
                    g.text_baseline(Baseline::Middle);
                    g.fill_text("$", p.x, p.y - 5.0 + bob);
                }
                "gem" => {
                    g.star(p.x, p.y - 8.0 + bob, 10.0, 4.0, 4, -PI / 2.0);
                    g.blob("#a7e8ff", 1.6);
                }
                "catnip" => {
                    g.save();
                    g.translate(p.x, p.y - 8.0 + bob);
                    for i in 0..5 {
                        g.save();
                        g.rotate(i as f64 * TAU / 5.0 + self.time);
                        g.ell(0.0, -7.0, 4.0, 7.0, 0.0);
                        g.blob("#5fd06a", 1.3);
                        g.restore();
                    }
                    g.circ(0.0, 0.0, 3.5);
                    g.blob("#c8ff9a", 1.0);
                    g.restore();
                    g.global_alpha(0.3 + (self.time * 6.0).sin() * 0.15);
                    g.circ(p.x, p.y - 8.0, 20.0);
                    g.fill_style("#9aff9a");
                    g.fill();
                    g.global_alpha(1.0);
                }
                _ => {}
            }
        }
        for h in &self.humans {
            if h.flag == 1 && !h.dead && h.mode != "booked" {
                let Some(p) = h.ping else { continue };
                g.save();
                g.set_line_dash(&[10.0, 8.0], -self.time * 30.0);
                g.circ(p.x, p.y, p.r);
                g.stroke_style("rgba(255,154,42,0.9)");
                g.line_width(3.0);
                g.stroke();
                g.global_alpha(0.08 + (self.time * 4.0).sin() * 0.04);
                g.fill_style("#ff9a2a");
                g.fill();
                g.restore();
                g.font(FontId::Lilita, 14.0);
                g.text_align(Align::Center);
                g.outlined_text("?", p.x, p.y, "#ff9a2a", 3.0);
            }
        }
    }

    fn draw_overheads(&self, g: &mut Canvas, in_view: &dyn Fn(f64, f64, f64) -> bool) {
        for h in &self.humans {
            if h.inside || !in_view(h.x, h.y, 80.0) {
                continue;
            }
            let top = h.y - 54.0 * if h.look.s > 0.0 { h.look.s } else { 1.0 } - h.hop;
            if h.is_offender() && !matches!(h.mode, "booked" | "reform" | "flee" | "tired" | "held" | "stunned") && h.aware > 0.05 {
                let a = h.aware.min(1.0);
                g.circ(h.x, top - 6.0, 9.0);
                g.fill_style("rgba(29,27,46,0.75)");
                g.fill();
                g.begin_path();
                g.move_to(h.x, top - 6.0);
                g.arc(h.x, top - 6.0, 8.0, -PI / 2.0, -PI / 2.0 + TAU * a);
                g.close_path();
                g.fill_style(if a > 0.75 {
                    "#ff4a3a"
                } else if a > 0.45 {
                    "#ff9a2a"
                } else {
                    "#ffd23f"
                });
                g.fill();
                g.font(FontId::Lilita, 13.0);
                g.text_align(Align::Center);
                g.text_baseline(Baseline::Middle);
                g.fill_style("#fff");
                g.fill_text(if a >= 1.0 { "!" } else { "?" }, h.x, top - 5.0);
            }
            if h.flag == 2 && !matches!(h.mode, "booked" | "reform" | "held") {
                let b = (self.time * 6.0).sin().abs() * 5.0;
                g.save();
                g.translate(h.x, top - 10.0 - b);
                g.begin_path();
                g.move_to(0.0, 8.0);
                g.line_to(-9.0, -6.0);
                g.line_to(9.0, -6.0);
                g.close_path();
                g.blob("#ff4a3a", 2.0);
                g.fill_style("#fff");
                g.font(FontId::Lilita, 12.0);
                g.text_align(Align::Center);
                g.text_baseline(Baseline::Middle);
                g.fill_text("!", 0.0, -1.0);
                g.restore();
            }
            if h.mode == "stunned" || (h.mode == "tired" && h.role != "civ") {
                for i in 0..3 {
                    let a = self.time * 5.0 + i as f64 * TAU / 3.0;
                    g.star5(h.x + a.cos() * 12.0, top + 4.0 + a.sin() * 4.0, 3.5, 1.5);
                    g.blob(if h.mode == "stunned" { "#7ae8ff" } else { "#ffd23f" }, 1.0);
                }
            }
            if h.mode == "booked" {
                g.save();
                g.translate(h.x, h.y - 26.0);
                g.stroke_style("#c8ccd8");
                g.line_width(3.0);
                g.circ(-5.0, 0.0, 4.0);
                g.stroke();
                g.circ(5.0, 0.0, 4.0);
                g.stroke();
                g.restore();
            }
            if let Some(b) = &h.bubble {
                self.draw_bubble(g, h.x, top - if h.flag == 2 { 28.0 } else { 14.0 }, &b.text, b.t, b.col);
            }
        }
        if let Some(c) = &self.cat {
            if let Some(b) = &c.bubble {
                self.draw_bubble(g, c.x, c.y - 50.0, &b.text, b.t, b.col);
            }
        }
    }
    fn draw_bubble(&self, g: &mut Canvas, x: f64, y: f64, text: &str, t: f64, col: Option<&str>) {
        g.font(FontId::Nunito, 12.0);
        let w = g.measure_text(text) + 14.0;
        let h = 20.0;
        let a = (t * 4.0).min(1.0);
        g.global_alpha(a);
        g.rr(x - w / 2.0, y - h, w, h, 8.0);
        g.blob("#ffffff", 1.6);
        g.begin_path();
        g.move_to(x - 4.0, y - 1.0);
        g.line_to(x, y + 5.0);
        g.line_to(x + 4.0, y - 1.0);
        g.fill_style("#fff");
        g.fill();
        g.stroke_style(INK);
        g.line_width(1.6);
        g.begin_path();
        g.move_to(x - 4.0, y);
        g.line_to(x, y + 5.0);
        g.line_to(x + 4.0, y);
        g.stroke();
        g.fill_style(col.unwrap_or(INK));
        g.text_align(Align::Center);
        g.text_baseline(Baseline::Middle);
        g.fill_text(text, x, y - h / 2.0 + 0.5);
        g.global_alpha(1.0);
    }

    /// Night darkness at 1/3 resolution with light holes punched out (destination-out),
    /// plus the lamp glow sprites in device pixels for additive drawing.
    pub fn render_lighting(&self, l: &mut Canvas) -> Vec<(f64, f64, f64)> {
        let (ox, oy, z) = self.view();
        let s = self.dpr / 3.0;
        l.blend_destination_out(false);
        l.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        l.global_alpha(1.0);
        l.clear_color("rgba(10,12,38,0.7)");
        l.blend_destination_out(true);
        l.set_transform(s * z, 0.0, 0.0, s * z, s * ox, s * oy);
        let (cw, ch) = (self.world.w as f64 * T, self.world.h as f64 * T);
        let vx0 = (self.cam.x - self.vw / 2.0 / z - 40.0).max(0.0);
        let vy0 = (self.cam.y - self.vh / 2.0 / z - 40.0).max(0.0);
        let vx1 = (self.cam.x + self.vw / 2.0 / z + 40.0).min(cw);
        let vy1 = (self.cam.y + self.vh / 2.0 / z + 40.0).min(ch);
        let vis = |x: f64, y: f64, m: f64| x > vx0 - m && x < vx1 + m && y > vy0 - m && y < vy1 + m;
        let hole = |l: &mut Canvas, x: f64, y: f64, r: f64, a: f64| {
            l.global_alpha(a);
            l.fill_rect_radial(x - r, y - r, r * 2.0, r * 2.0, x, y, 0.0, r, &[(0.0, "rgba(0,0,0,1)"), (0.6, "rgba(0,0,0,0.6)"), (1.0, "rgba(0,0,0,0)")]);
        };
        for &li in &self.world.lamps {
            let p = &self.world.props[li];
            if vis(p.x, p.y, 140.0) {
                hole(l, p.x, p.y - 10.0, 125.0, 0.95);
            }
        }
        for w in &self.world.windows {
            if w.lit && vis(w.x, w.y, 60.0) {
                hole(l, w.x, w.y + 20.0, 42.0, 0.6);
            }
        }
        for c in &self.cars {
            if vis(c.x, c.y, 160.0) {
                hole(l, c.x + c.ang.cos() * 70.0, c.y + c.ang.sin() * 70.0, 70.0, 0.8);
                hole(l, c.x, c.y, 36.0, 0.5);
            }
        }
        for b in &self.world.buildings {
            if b.alarm > 0.0 && vis(b.x as f64 * T, b.y as f64 * T, 200.0) {
                hole(l, (b.door.0 as f64 + 0.5) * T, (b.y + b.h) as f64 * T, 80.0, 0.7);
            }
        }
        for f in &self.world.fountains {
            if vis(f.x, f.y, 80.0) {
                hole(l, f.x, f.y, 60.0, 0.5);
            }
        }
        if let Some(c) = &self.cat {
            hole(l, c.x, c.y - 10.0, if self.eyes_on { 320.0 } else { 150.0 }, if self.eyes_on { 0.95 } else { 0.8 });
        }
        for h in &self.humans {
            if h.flag == 2 && !h.inside && vis(h.x, h.y, 60.0) {
                hole(l, h.x, h.y - 20.0, 60.0, 0.75);
            }
        }
        l.global_alpha(1.0);
        l.blend_destination_out(false);
        let mut glows = vec![];
        for &li in &self.world.lamps {
            let p = &self.world.props[li];
            if vis(p.x, p.y, 60.0) {
                let d = self.dpr;
                glows.push((d * (ox + (p.x - 26.0) * z), d * (oy + (p.y - 80.0) * z), d * 52.0 * z));
            }
        }
        glows
    }

    fn render_minimap(&self) -> Pixmap {
        let w = &self.world;
        let mut pm = Pixmap::new((w.w * 3) as u32, (w.h * 3) as u32).unwrap();
        let col = |t: u8| match t {
            tl::WALL => "#2f5a33",
            tl::SIDE => "#d8d2c4",
            tl::ROAD | tl::ISECT => "#5a5f6a",
            tl::CROSS => "#8a8f9a",
            tl::GRASS => "#79b65c",
            tl::PLAZA => "#e3cfae",
            tl::ALLEY => "#8a847e",
            tl::BLDG => "#a9705a",
            tl::WATER => "#3f8fc8",
            tl::PATH => "#e6d2a3",
            tl::PIER => "#b5804e",
            tl::LOT => "#6a6f78",
            _ => "#000000",
        };
        let put = |pm: &mut Pixmap, x: i32, y: i32, w: i32, h: i32, c: &str| {
            let c = parse_color(c);
            let pc = tiny_skia::Color::from_rgba8(c.r as u8, c.g as u8, c.b as u8, 255);
            let mut paint = tiny_skia::Paint::default();
            paint.set_color(pc);
            if let Some(r) = tiny_skia::Rect::from_xywh(x as f32, y as f32, w as f32, h as f32) {
                pm.fill_rect(r, &paint, tiny_skia::Transform::identity(), None);
            }
        };
        for y in 0..w.h {
            for x in 0..w.w {
                put(&mut pm, x * 3, y * 3, 3, 3, col(w.tile(x, y)));
            }
        }
        for b in &w.buildings {
            let c = match b.kind {
                "jewel" => "#b05aff",
                "shop" | "fish" | "bank" => "#c98a5a",
                _ => "#9a6a5a",
            };
            put(&mut pm, b.x * 3, b.y * 3, b.w * 3, b.h * 3, c);
        }
        pm
    }

    // ---------- HUD ----------
    pub fn draw_hud(&self, g: &mut Canvas) {
        let (w, h) = (self.vw, self.vh);
        let def = self.def;
        let m = self.mobile;
        let pad = if m { 8.0 } else { 14.0 };
        let Some(cat) = &self.cat else { return };
        let panel = |g: &mut Canvas, x: f64, y: f64, w: f64, h: f64, col: &str| {
            g.rr(x + 3.0, y + 4.0, w, h, 12.0);
            g.fill_style("rgba(29,27,46,0.35)");
            g.fill();
            g.rr(x, y, w, h, 12.0);
            g.blob(col, 2.5);
        };
        let white = "rgba(255,255,255,0.94)";
        g.text_baseline(Baseline::Middle);
        let tw = if m { 112.0 } else { 150.0 };
        panel(g, pad, pad, tw, if m { 50.0 } else { 62.0 }, white);
        g.fill_style("#5a5a78");
        g.font(FontId::Nunito, if m { 11.0 } else { 12.0 });
        g.text_align(Align::Left);
        g.fill_text(def.name, pad + 12.0, pad + if m { 13.0 } else { 15.0 });
        let t = self.clock.max(0.0);
        let ts = format!("{}:{:02}", (t / 60.0).floor() as i64, (t % 60.0).floor() as i64);
        let low = !def.endless && t < 30.0;
        g.font(FontId::Lilita, if m { 24.0 } else { 30.0 });
        g.fill_style(if low && (self.time * 4.0).floor() as i64 % 2 == 1 { "#ff3a2a" } else { INK });
        g.fill_text(&ts, pad + 12.0, pad + if m { 34.0 } else { 42.0 });
        // trust
        let ty = pad + if m { 58.0 } else { 72.0 };
        panel(g, pad, ty, tw, if m { 24.0 } else { 28.0 }, white);
        g.save();
        g.translate(pad + 16.0, ty + if m { 12.0 } else { 14.0 });
        g.scale(0.9, 0.9);
        g.begin_path();
        g.move_to(0.0, 5.0);
        g.bezier_to(-9.0, -2.0, -4.0, -9.0, 0.0, -4.0);
        g.bezier_to(4.0, -9.0, 9.0, -2.0, 0.0, 5.0);
        g.blob("#ff5a7a", 1.5);
        g.restore();
        let bh = if m { 10.0 } else { 13.0 };
        g.rr(pad + 28.0, ty + 7.0, tw - 40.0, bh, 5.0);
        g.fill_style("#e4e0ee");
        g.fill();
        g.rr(pad + 28.0, ty + 7.0, (tw - 40.0) * clamp(self.trust / 100.0, 0.0, 1.0), bh, 5.0);
        g.fill_style(if self.trust > 50.0 {
            "#3ad07a"
        } else if self.trust > 25.0 {
            "#ffb02a"
        } else {
            "#ff3a2a"
        });
        g.fill();
        g.rr(pad + 28.0, ty + 7.0, tw - 40.0, bh, 5.0);
        g.stroke_style(INK);
        g.line_width(1.5);
        g.stroke();
        // quota
        if !def.endless && m {
            let qy = ty + 32.0;
            panel(g, pad, qy, tw, 28.0, if def.boss { "#efe6ff" } else if self.quota_met { "#fff3b0" } else { white });
            g.text_align(Align::Left);
            g.font(FontId::Lilita, 14.0);
            if def.boss {
                g.fill_style("#5a2a8a");
                g.fill_text("MAGPIE", pad + 10.0, qy + 14.0);
                if let Some(bh) = self.boss_h.and_then(|id| self.humans.iter().find(|h| h.id == id)) {
                    for i in 0..bh.max_hearts {
                        g.star(pad + tw - 16.0 - i as f64 * 16.0, qy + 14.0, 6.5, 2.8, 4, -PI / 2.0);
                        g.blob(if (i as i32) < bh.hearts { "#b05aff" } else { "#d8d0e8" }, 1.3);
                    }
                }
            } else {
                draw_paw(g, pad + 18.0, qy + 14.0, 8.0, true);
                g.fill_style(INK);
                g.fill_text(&format!("{} / {} caught", self.caught, def.quota), pad + 32.0, qy + 15.0);
            }
            if self.quota_met && !def.boss {
                let bw = 120.0;
                let bx = w / 2.0 - bw / 2.0;
                let by = pad + 4.0;
                g.rr(bx, by, bw, 30.0, 10.0);
                g.blob("#3ad07a", 2.0);
                g.font(FontId::Lilita, 13.0);
                g.fill_style("#fff");
                g.text_align(Align::Center);
                g.fill_text("Clock out", w / 2.0, by + 15.0);
            }
        } else if !def.endless {
            let qw = if def.boss { if m { 170.0 } else { 230.0 } } else { (w - 2.0 * tw - 4.0 * pad).min((if m { 22.0 } else { 30.0 }) * def.quota as f64 + 120.0) };
            let qx = w / 2.0 - qw / 2.0;
            let mid = pad + if m { 20.0 } else { 24.0 };
            if !def.boss {
                panel(g, qx, pad, qw, if m { 40.0 } else { 48.0 }, if self.quota_met { "#fff3b0" } else { white });
                g.font(FontId::Lilita, if m { 13.0 } else { 16.0 });
                g.fill_style(INK);
                g.text_align(Align::Left);
                g.fill_text("CAUGHT", qx + 12.0, mid);
                let ps = if m { 18.0 } else { 24.0 };
                for i in 0..def.quota {
                    draw_paw(g, qx + if m { 76.0 } else { 92.0 } + i as f64 * ps, mid, ps * 0.42, i < self.caught);
                }
                if self.caught > def.quota {
                    g.text_align(Align::Right);
                    g.fill_text(&format!("+{}", self.caught - def.quota), qx + qw - 10.0, mid);
                }
            } else {
                let bh = self.boss_h.and_then(|id| self.humans.iter().find(|h| h.id == id));
                panel(g, qx, pad, qw, if m { 40.0 } else { 48.0 }, "#efe6ff");
                g.font(FontId::Lilita, if m { 13.0 } else { 16.0 });
                g.fill_style("#5a2a8a");
                g.text_align(Align::Left);
                let label = match bh {
                    Some(h) if h.mode == "inside" => "THE MAGPIE: inside!",
                    Some(h) if h.guilty => "THE MAGPIE",
                    Some(_) => "THE MAGPIE: casing",
                    None => "Awaiting tip-off...",
                };
                g.fill_text(label, qx + 12.0, mid);
                if let Some(h) = bh {
                    for i in 0..h.max_hearts {
                        g.star(qx + qw - 22.0 - i as f64 * if m { 18.0 } else { 22.0 }, mid, if m { 7.0 } else { 9.0 }, if m { 3.0 } else { 4.0 }, 4, -PI / 2.0);
                        g.blob(if (i as i32) < h.hearts { "#b05aff" } else { "#d8d0e8" }, 1.5);
                    }
                }
            }
            if self.quota_met && !def.boss {
                let bw = if m { 120.0 } else { 160.0 };
                let bx = w / 2.0 - bw / 2.0;
                let by = pad + if m { 46.0 } else { 56.0 };
                g.rr(bx, by, bw, if m { 24.0 } else { 26.0 }, 10.0);
                g.blob("#3ad07a", 2.0);
                g.font(FontId::Lilita, if m { 12.0 } else { 14.0 });
                g.fill_style("#fff");
                g.text_align(Align::Center);
                g.fill_text(if self.input.using_touch { "Tap to clock out" } else { "Enter: clock out" }, w / 2.0, by + if m { 12.0 } else { 13.0 });
            }
        }
        // score / combo
        let sw = if m { 118.0 } else { 160.0 };
        panel(g, w - pad - sw, pad, sw, if m { 50.0 } else { 62.0 }, white);
        g.text_align(Align::Right);
        g.fill_style("#5a5a78");
        g.font(FontId::Nunito, if m { 11.0 } else { 12.0 });
        g.fill_text("SCORE", w - pad - 12.0, pad + if m { 13.0 } else { 15.0 });
        g.font(FontId::Lilita, if m { 22.0 } else { 28.0 });
        g.fill_style(INK);
        g.fill_text(&self.score.to_string(), w - pad - 12.0, pad + if m { 34.0 } else { 42.0 });
        let cw = self.stats().combo;
        let since = self.elapsed - self.last_catch;
        if self.combo > 1 && since < cw {
            let mult = (1.0 + 0.5 * (self.combo - 1) as f64).min(4.0);
            g.text_align(Align::Left);
            g.fill_style("#ff4aa0");
            g.font(FontId::Lilita, if m { 13.0 } else { 15.0 });
            g.fill_text(&format!("x{:.1}", mult), w - pad - sw + 10.0, pad + if m { 13.0 } else { 15.0 });
            g.rr(w - pad - sw + 10.0, pad + if m { 44.0 } else { 54.0 }, (sw - 20.0) * (1.0 - since / cw), 4.0, 2.0);
            g.fill_style("#ff4aa0");
            g.fill();
        }
        self.draw_minimap(g, w - pad - if m { 118.0 } else { 160.0 }, pad + if m { 58.0 } else { 72.0 }, if m { 118.0 } else { 160.0 });
        if !self.input.using_touch {
            self.draw_abilities(g, cat, w, h);
        } else {
            self.draw_touch_controls(g, w, h);
        }
        // toasts
        let mut yy = if m { pad + 132.0 } else { pad + 64.0 + if self.quota_met && !def.boss { 32.0 } else { 0.0 } };
        for t in &self.toasts {
            let a = (t.t * 3.0).min((3.4 - t.t) * 6.0).min(1.0);
            g.global_alpha(clamp(a, 0.0, 1.0));
            g.font(FontId::Lilita, if m { 14.0 } else { 17.0 });
            let w1 = g.measure_text(&t.text);
            g.font(FontId::Nunito, if m { 11.0 } else { 12.0 });
            let w2 = if t.sub.is_empty() { 0.0 } else { g.measure_text(&t.sub) };
            let tw2 = w1.max(w2) + 30.0;
            let th = if !t.sub.is_empty() { if m { 40.0 } else { 46.0 } } else if m { 26.0 } else { 30.0 };
            g.rr(w / 2.0 - tw2 / 2.0, yy, tw2, th, 10.0);
            g.blob("rgba(29,27,46,0.88)", 0.0);
            g.fill_style(t.col);
            g.fill_rect(w / 2.0 - tw2 / 2.0 + 6.0, yy + 7.0, 4.0, th - 14.0);
            g.text_align(Align::Center);
            g.fill_style(t.col);
            g.font(FontId::Lilita, if m { 14.0 } else { 17.0 });
            g.fill_text(&t.text, w / 2.0 + 4.0, yy + if m { 13.0 } else { 15.0 });
            if !t.sub.is_empty() {
                g.fill_style("#d8d4ea");
                g.font(FontId::Nunito, if m { 11.0 } else { 12.0 });
                g.fill_text(&t.sub, w / 2.0 + 4.0, yy + if m { 30.0 } else { 33.0 });
            }
            yy += th + 6.0;
            g.global_alpha(1.0);
        }
        // tip
        if let Some(tp) = &self.tip_cur {
            let a = clamp((tp.t * 2.0).min((6.5 - tp.t) * 4.0), 0.0, 1.0);
            g.global_alpha(a);
            g.font(FontId::Nunito, if m { 13.0 } else { 15.0 });
            let max_w = (w - 40.0).min(560.0);
            let lines = wrap(g, &tp.text, max_w - 60.0);
            let th = 18.0 * lines.len() as f64 + 20.0;
            let lw = lines.iter().map(|l| g.measure_text(l)).fold(0.0, f64::max);
            let tw2 = max_w.min(lw + 64.0);
            let by = h - if self.input.using_touch { 200.0 } else { 110.0 } - th;
            g.rr(w / 2.0 - tw2 / 2.0, by, tw2, th, 12.0);
            g.blob("#fff8d6", 2.5);
            draw_paw(g, w / 2.0 - tw2 / 2.0 + 22.0, by + th / 2.0, 9.0, true);
            g.fill_style(INK);
            g.text_align(Align::Left);
            for (i, l) in lines.iter().enumerate() {
                g.fill_text(l, w / 2.0 - tw2 / 2.0 + 42.0, by + 19.0 + i as f64 * 18.0);
            }
            g.global_alpha(1.0);
        }
        self.draw_arrows(g, cat);
        if let Some(b) = &self.banner {
            let k = b.t / b.m;
            let sc = if k < 0.15 {
                ease_out_back(k / 0.15)
            } else if k > 0.85 {
                1.0 - (k - 0.85) / 0.15 * 0.3
            } else {
                1.0
            };
            g.global_alpha(if k > 0.85 { (1.0 - k) / 0.15 } else { 1.0 });
            g.save();
            g.translate(w / 2.0, h * 0.38);
            g.scale(sc, sc);
            g.rotate(-0.03);
            g.font(FontId::Lilita, if m { 40.0 } else { 64.0 });
            g.text_align(Align::Center);
            g.outlined_text(&b.text, 0.0, 0.0, "#ffd23f", if m { 8.0 } else { 12.0 });
            if !b.sub.is_empty() {
                g.font(FontId::Lilita, if m { 16.0 } else { 22.0 });
                g.outlined_text(&b.sub, 0.0, if m { 36.0 } else { 52.0 }, "#fff", 6.0);
            }
            g.restore();
            g.global_alpha(1.0);
        }
        if self.qte.is_some() {
            self.draw_qte(g);
        }
    }
    /// On-screen stick and buttons, drawn like the HTML build's #touch overlay.
    fn draw_touch_controls(&self, g: &mut Canvas, w: f64, h: f64) {
        let t = &self.input.touch;
        if let Some((_, ox, oy)) = t.stick {
            g.circ(ox, oy, 60.0);
            g.fill_style("rgba(255,255,255,0.18)");
            g.fill();
            g.line_width(3.0);
            g.stroke_style("rgba(255,255,255,0.55)");
            g.stroke();
            g.circ(ox + t.knob.0, oy + t.knob.1, 25.0);
            g.blob("rgba(255,255,255,0.85)", 3.0);
        }
        g.text_align(Align::Center);
        g.text_baseline(Baseline::Middle);
        for (slot, cx, cy, r, label, col) in input::touch_buttons(w, h) {
            let held = t.btn[slot];
            let dy = if held { 3.0 } else { 0.0 };
            if !held {
                g.circ(cx, cy + 4.0, r);
                g.fill_style(INK);
                g.fill();
            }
            g.circ(cx, cy + dy, r);
            g.global_alpha(0.92);
            g.blob(if held { "#ffd23f" } else { col }, 3.0);
            g.global_alpha(1.0);
            g.font(FontId::Lilita, if slot == input::T_POUNCE { 19.0 } else { 15.0 });
            g.fill_style(INK);
            g.fill_text(label, cx, cy + dy + 1.0);
        }
        let (px, py, pw, ph) = input::pause_rect(w, h);
        g.rr(px, py, pw, ph, 12.0);
        g.blob("rgba(255,255,255,0.92)", 3.0);
        g.font(FontId::Lilita, 14.0);
        g.fill_style(INK);
        g.fill_text("Pause", px + pw / 2.0, py + ph / 2.0 + 1.0);
    }

    fn draw_abilities(&self, g: &mut Canvas, c: &Cat, w: f64, h: f64) {
        let s = self.stats();
        let items: [(&str, &str, f64, &str, bool, bool); 5] = [
            ("SPACE", "Pounce", if c.pcd > 0.0 { 1.0 - c.pcd / s.pcd } else { 1.0 }, "#ff8a3a", false, false),
            ("E", "Meow", if c.mcd > 0.0 { 1.0 - c.mcd / s.mcd } else { 1.0 }, "#7ae8ff", false, false),
            ("Q", "Cat Eyes", c.focus, "#b05aff", true, false),
            ("SHIFT", "Sprint", c.stamina, if c.exhausted { "#ff4a3a" } else { "#3ad07a" }, true, false),
            ("C", "Sneak", if c.sneak { 1.0 } else { 0.0 }, "#5a7cff", false, true),
        ];
        let bw = 92.0;
        let gap = 8.0;
        let total = 5.0 * bw + 4.0 * gap;
        let mut x = w / 2.0 - total / 2.0;
        let y = h - 64.0;
        for (key, label, v, col, bar, toggle) in items {
            let ready = bar || toggle || v >= 1.0;
            g.rr(x + 2.0, y + 4.0, bw, 50.0, 10.0);
            g.fill_style("rgba(29,27,46,0.35)");
            g.fill();
            g.rr(x, y, bw, 50.0, 10.0);
            g.blob(if toggle && v > 0.0 { "#dfe6ff" } else if ready { "#ffffff" } else { "#e8e6f0" }, 2.2);
            g.rr(x + 6.0, y + 38.0, bw - 12.0, 6.0, 3.0);
            g.fill_style("#e4e0ee");
            g.fill();
            g.rr(x + 6.0, y + 38.0, (bw - 12.0) * clamp(v, 0.0, 1.0), 6.0, 3.0);
            g.fill_style(col);
            g.fill();
            g.text_align(Align::Center);
            g.fill_style(INK);
            g.font(FontId::Lilita, 15.0);
            g.fill_text(label, x + bw / 2.0, y + 26.0);
            g.font(FontId::NunitoX, 10.0);
            g.fill_style("#6a6a88");
            g.fill_text(key, x + bw / 2.0, y + 11.0);
            x += bw + gap;
        }
    }
    fn draw_arrows(&self, g: &mut Canvas, cat: &Cat) {
        let (w, h, z) = (self.vw, self.vh, self.cam.z);
        let m = 36.0;
        for hm in &self.humans {
            if hm.dead || hm.inside || hm.flag == 0 || matches!(hm.mode, "booked" | "reform" | "held") {
                continue;
            }
            let (tx, ty) = if hm.flag == 2 {
                (hm.x, hm.y - 20.0)
            } else {
                match hm.ping {
                    Some(p) => (p.x, p.y),
                    None => continue,
                }
            };
            let sx = (tx - self.cam.x) * z + w / 2.0;
            let sy = (ty - self.cam.y) * z + h / 2.0;
            if sx > m && sx < w - m && sy > m + 60.0 && sy < h - m {
                continue;
            }
            let ang = (sy - h / 2.0).atan2(sx - w / 2.0);
            let ex = clamp(sx, m, w - m);
            let ey = clamp(sy, m + 70.0, h - m - if self.input.using_touch { 150.0 } else { 70.0 });
            let col = if hm.role == "magpie" {
                "#b05aff"
            } else if hm.flag == 2 {
                "#ff4a3a"
            } else {
                "#ff9a2a"
            };
            g.save();
            g.translate(ex, ey);
            g.circ(0.0, 0.0, 15.0);
            g.blob(col, 2.5);
            g.rotate(ang);
            g.begin_path();
            g.move_to(24.0, 0.0);
            g.line_to(14.0, -8.0);
            g.line_to(14.0, 8.0);
            g.close_path();
            g.blob(col, 2.0);
            g.restore();
            g.font(FontId::Lilita, 15.0);
            g.fill_style("#fff");
            g.text_align(Align::Center);
            g.text_baseline(Baseline::Middle);
            g.fill_text(if hm.flag == 2 { "!" } else { "?" }, ex, ey + 1.0);
            let d = (dist(hm.x, hm.y, cat.x, cat.y) / T).round() as i64;
            g.font(FontId::NunitoX, 10.0);
            g.fill_style(INK);
            g.stroke_style("#fff");
            g.line_width(3.0);
            g.stroke_text(&format!("{}m", d), ex, ey + 24.0);
            g.fill_text(&format!("{}m", d), ex, ey + 24.0);
        }
    }
    fn draw_minimap(&self, g: &mut Canvas, x: f64, y: f64, wpx: f64) {
        let Some(mm) = &self.minimap else { return };
        let s = wpx / mm.width() as f64;
        let hpx = mm.height() as f64 * s;
        g.rr(x + 3.0, y + 4.0, wpx, hpx, 8.0);
        g.fill_style("rgba(29,27,46,0.35)");
        g.fill();
        g.save();
        g.rr(x, y, wpx, hpx, 8.0);
        g.clip();
        g.global_alpha(0.92);
        g.draw_image(mm, x, y, wpx, hpx);
        g.global_alpha(1.0);
        if self.night {
            g.fill_style("rgba(10,12,38,0.35)");
            g.fill_rect(x, y, wpx, hpx);
        }
        let k = s * 3.0 / T;
        let z = self.cam.z;
        g.stroke_style("rgba(255,255,255,0.8)");
        g.line_width(1.0);
        g.stroke_rect(x + (self.cam.x - self.vw / 2.0 / z) * k, y + (self.cam.y - self.vh / 2.0 / z) * k, self.vw / z * k, self.vh / z * k);
        let (ccx, ccy) = self.cxy();
        for h in &self.humans {
            if h.dead || h.inside || h.mode == "booked" || h.mode == "reform" {
                continue;
            }
            if h.flag == 1 {
                if let Some(p) = h.ping {
                    g.circ(x + p.x * k, y + p.y * k, p.r * k);
                    g.fill_style("rgba(255,154,42,0.35)");
                    g.fill();
                    g.stroke_style("#ff9a2a");
                    g.line_width(1.2);
                    g.stroke();
                }
            }
            if h.flag == 2 || (self.eyes_on && h.guilty && dist(h.x, h.y, ccx, ccy) < self.sight_r()) {
                let on = (self.time * 5.0).floor() as i64 % 2 == 1 || h.role == "magpie";
                g.circ(x + h.x * k, y + h.y * k, if h.role == "magpie" { 4.0 } else { 3.0 });
                g.fill_style(if on {
                    if h.role == "magpie" {
                        "#b05aff"
                    } else {
                        "#ff3a2a"
                    }
                } else {
                    "#fff"
                });
                g.fill();
            }
        }
        for p in &self.pickups {
            if p.k == "catnip" {
                g.circ(x + p.x * k, y + p.y * k, 2.5);
                g.fill_style("#5fd06a");
                g.fill();
            }
        }
        if self.def.boss {
            if let Some(j) = self.world.jewel {
                let boss_guilty = self.boss_h.and_then(|id| self.humans.iter().find(|h| h.id == id)).map(|h| h.guilty).unwrap_or(false);
                if !boss_guilty {
                    let b = &self.world.buildings[j];
                    g.star(x + (b.x as f64 + b.w as f64 / 2.0) * T * k, y + (b.y as f64 + b.h as f64 / 2.0) * T * k, 5.0, 2.0, 4, -PI / 2.0);
                    g.blob("#b05aff", 1.0);
                }
            }
        }
        g.circ(x + ccx * k, y + ccy * k, 3.5);
        g.blob("#ffd23f", 1.5);
        g.restore();
        g.rr(x, y, wpx, hpx, 8.0);
        g.stroke_style(INK);
        g.line_width(2.5);
        g.stroke();
    }
    fn draw_qte(&self, g: &mut Canvas) {
        let Some(q) = &self.qte else { return };
        let Some(h) = self.humans.iter().find(|h| h.id == q.h) else { return };
        let (ox, oy, z) = self.view();
        let cx = h.x * z + ox;
        let cy = (h.y - 26.0) * z + oy;
        let r = 58.0;
        g.save();
        g.translate(cx, cy);
        g.fill_style("rgba(29,27,46,0.55)");
        g.circ(0.0, 0.0, r + 16.0);
        g.fill();
        g.line_width(12.0);
        g.stroke_style("#e4e0ee");
        g.circ(0.0, 0.0, r);
        g.stroke();
        g.begin_path();
        g.arc(0.0, 0.0, r, q.zone - q.size / 2.0, q.zone + q.size / 2.0);
        g.stroke_style("#ffd23f");
        g.line_width(14.0);
        g.stroke();
        g.begin_path();
        g.arc(0.0, 0.0, r, q.zone - q.size / 6.0, q.zone + q.size / 6.0);
        g.stroke_style("#ff8a3a");
        g.line_width(14.0);
        g.stroke();
        g.line_width(2.5);
        g.stroke_style(INK);
        g.circ(0.0, 0.0, r + 7.0);
        g.stroke();
        g.circ(0.0, 0.0, r - 7.0);
        g.stroke();
        g.save();
        g.rotate(q.ang);
        g.begin_path();
        g.move_to(r - 18.0, 0.0);
        g.line_to(r + 14.0, -5.0);
        g.line_to(r + 14.0, 5.0);
        g.close_path();
        g.blob("#ffffff", 2.0);
        g.restore();
        for i in 0..q.need {
            g.circ((i as f64 - (q.need - 1) as f64 / 2.0) * 16.0, r + 30.0, 6.0);
            g.blob(if i < q.hits { "#3ad07a" } else { "#ffffff" }, 2.0);
        }
        g.font(FontId::Lilita, 20.0);
        g.text_align(Align::Center);
        g.text_baseline(Baseline::Middle);
        let txt = match q.result {
            Some("win") => "GOTCHA!",
            Some("lose") => "SLIPPED!",
            _ => {
                if self.input.using_touch {
                    "TAP!"
                } else {
                    "SPACE!"
                }
            }
        };
        g.outlined_text(txt, 0.0, -r - 28.0, if q.result == Some("lose") { "#ff6a6a" } else { "#ffd23f" }, 5.0);
        if q.flash > 0.0 {
            g.global_alpha(q.flash);
            g.circ(0.0, 0.0, r + 10.0);
            g.stroke_style("#fff");
            g.line_width(8.0);
            g.stroke();
            g.global_alpha(1.0);
        }
        g.restore();
    }
}

pub fn draw_paw(g: &mut Canvas, x: f64, y: f64, r: f64, filled: bool) {
    let col = if filled { "#ff8a3a" } else { "#e4e0ee" };
    g.ell(x, y + r * 0.35, r * 0.62, r * 0.5, 0.0);
    g.blob(col, 1.4);
    for (dx, dy) in [(-0.6, -0.35), (-0.22, -0.72), (0.22, -0.72), (0.6, -0.35)] {
        g.circ(x + dx * r, y + dy * r, r * 0.24);
        g.blob(col, 1.2);
    }
}

pub fn wrap(g: &Canvas, text: &str, max_w: f64) -> Vec<String> {
    let mut lines = vec![];
    let mut cur = String::new();
    for w in text.split(' ') {
        let t = if cur.is_empty() { w.to_string() } else { format!("{} {}", cur, w) };
        if g.measure_text(&t) > max_w && !cur.is_empty() {
            lines.push(std::mem::replace(&mut cur, w.to_string()));
        } else {
            cur = t;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

pub fn crime_name(role: &str) -> &'static str {
    crime(role).map(|c| c.name).unwrap_or("Suspect")
}

#[cfg(test)]
mod badge_tests {
    use super::*;
    use crate::audio::Sound;

    fn finished(caught: i64, trust: f64) -> Game {
        let mut g = Game::new(Sound::new(None), Save::default());
        g.start_shift(Some(0));
        g.caught = caught;
        g.trust = trust;
        g.end_shift(true, None);
        g
    }

    #[test]
    fn first_catch_and_clean_beat_are_awarded_and_saved() {
        let g = finished(3, 100.0);
        let r = g.result.as_ref().expect("result");
        assert!(r.earned.contains(&"First Ticket"));
        assert!(r.earned.contains(&"Clean Beat"));
        assert_eq!(g.save.extra["badges"]["first"], serde_json::Value::Bool(true));
    }

    #[test]
    fn no_badge_without_a_catch() {
        let g = finished(0, 50.0);
        let r = g.result.as_ref().expect("result");
        assert!(!r.earned.contains(&"First Ticket"));
        assert!(!r.earned.contains(&"Clean Beat"));
    }
}

#[cfg(test)]
mod coat_and_mission_tests {
    use super::*;
    use crate::audio::Sound;

    #[test]
    fn coat_costs_fish_once_and_then_wears_free() {
        let mut g = Game::new(Sound::new(None), Save::default());
        g.save.fish = 100;
        assert!(!g.owns_look("ginger"));
        assert!(g.buy_or_wear_look(1));
        assert_eq!(g.save.fish, 60);
        assert_eq!(g.save.look, "ginger");
        assert!(g.owns_look("ginger"));
        g.set_look("tabby");
        assert!(g.buy_or_wear_look(1));
        assert_eq!(g.save.fish, 60, "owned coats are free to wear again");
    }

    #[test]
    fn coat_is_refused_when_too_poor() {
        let mut g = Game::new(Sound::new(None), Save::default());
        g.save.fish = 10;
        assert!(!g.buy_or_wear_look(3));
        assert!(!g.owns_look("smoke"));
        assert_eq!(g.save.fish, 10);
    }

    #[test]
    fn mission_pays_once() {
        let mut g = Game::new(Sound::new(None), Save::default());
        g.start_shift(Some(0));
        g.caught = 3;
        g.end_shift(true, None);
        let first = g.save.fish;
        assert!(g.result.as_ref().unwrap().mission_now);
        // a second run of the same shift does not pay again
        g.state = State::Play;
        g.start_shift(Some(0));
        g.caught = 3;
        g.end_shift(true, None);
        assert!(!g.result.as_ref().unwrap().mission_now);
        assert!(g.save.fish - first < first + 30);
    }
}

#[cfg(test)]
mod return_tests {
    use super::*;

    #[test]
    fn magpies_return_is_the_last_shift_and_harder() {
        assert_eq!(SHIFTS.len(), 6);
        let last = &SHIFTS[5];
        assert_eq!(last.name, "Magpie's Return");
        assert!(last.boss && last.hard);
        assert!(!SHIFTS[4].hard, "the first heist stays the normal fight");
        assert_eq!(mission_text(last.name), Some("Win with at least 80 city trust left"));
    }

    #[test]
    fn finishing_the_last_shift_saves_its_stars_and_best_score() {
        let mut g = Game::new(crate::audio::Sound::new(None), Save::default());
        assert_eq!(g.save.stars.len(), 5, "saves start with the web build's five entries");
        g.start_shift(Some(5));
        g.caught = 1;
        g.score = 7000;
        g.end_shift(true, None);
        assert!(g.save.stars[5] >= 1);
        assert_eq!(g.save.best[5], g.score);
    }
}

