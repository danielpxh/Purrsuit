//! Menus, ported from the HTML overlay in 07_ui.js: title, shift select, briefing,
//! precinct (upgrades, coat, offline save code), how to play, pause and results.
//! The HTML build used DOM buttons; here every screen is drawn on a canvas and
//! driven by mouse, keyboard or gamepad (arrows/d-pad move focus, Enter/A picks,
//! Esc/B goes back).

use crate::art::{self, CAT_LOOKS};
use crate::canvas::{Align, Baseline, Canvas, FontId};
use crate::entities::{crime, Cat, Human};
use crate::game::{mission_text, wrap, Game, State, BADGES, COAT_COSTS, PATROL, SHIFTS, UPGRADES};
use crate::save::{self, decode_save, encode_save};
use crate::util::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Title,
    Select,
    Brief(Option<usize>),
    Shop,
    Help,
    Pause,
    Results,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Title,
    Play,
    Shop,
    Help,
    Brief(Option<usize>),
    Start(Option<usize>),
    Resume,
    Restart,
    Quit,
    Next,
    Buy(usize),
    Look(usize),
    CopyCode,
    LoadCode,
    Sound,
    Music,
    Shake,
    Fullscreen,
    Controls,
    Reset,
    Support,
    Exit,
}

/// What the window layer has to do for the menus (things only SDL can do).
pub enum Request {
    None,
    Exit,
    SetClipboard(String),
    ReadClipboard,
    ToggleFullscreen,
    OpenUrl(&'static str),
}

/// Same address as KOFI_URL in the web build (07_ui.js).
pub const KOFI_URL: &str = "https://ko-fi.com/zephrous";

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Sun,
    Blue,
    Ghost,
    Chip(bool),
    Danger,
}

struct Btn {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    act: Act,
    enabled: bool,
    primary: bool,
}

pub struct Ui {
    pub cur: Option<Screen>,
    focus: usize,
    focus_visible: bool,
    btns: Vec<Btn>,
    confirm_reset: bool,
    msg: String,
    code: String,
    title_t: f64,
    /// layout transform of the current screen: virtual px -> CSS px
    s: f64,
    ox: f64,
    oy: f64,
    pending_focus_primary: bool,
    mouse_prev: (f64, f64),
    screen_t: f64,
    /// briefing portraits, made once per role so their random looks stay put
    portraits: Vec<(&'static str, Human)>,
}

const SUN: &str = "#ffd23f";
const BLUE: &str = "#2747c9";
const SOFT_INK: &str = "#6a6a88";

fn theme_cols(theme: &str) -> (&'static str, &'static str) {
    match theme {
        "maple" => ("#8cc866", "#f0b85a"),
        "market" => ("#f2a93b", "#e94e4e"),
        "harbor" => ("#3f8fc8", "#ff8c5a"),
        "downtown" => ("#2b2f5a", "#ffd23f"),
        "heist" => ("#3a1f55", "#b05aff"),
        _ => ("#2747c9", "#ffd23f"),
    }
}

fn upg_mut<'a>(s: &'a mut save::Save, id: &str) -> &'a mut i64 {
    match id {
        "speed" => &mut s.upg.speed,
        "lungs" => &mut s.upg.lungs,
        "spring" => &mut s.upg.spring,
        "meow" => &mut s.upg.meow,
        "eyes" => &mut s.upg.eyes,
        _ => &mut s.upg.luck,
    }
}

impl Default for Ui {
    fn default() -> Self {
        Ui {
            cur: Some(Screen::Title),
            focus: 0,
            focus_visible: false,
            btns: vec![],
            confirm_reset: false,
            msg: String::new(),
            code: String::new(),
            title_t: 0.0,
            s: 1.0,
            ox: 0.0,
            oy: 0.0,
            pending_focus_primary: true,
            mouse_prev: (0.0, 0.0),
            screen_t: 0.0,
            portraits: vec![],
        }
    }
}

impl Ui {
    pub fn show(&mut self, s: Screen) {
        self.cur = Some(s);
        self.pending_focus_primary = true;
        self.screen_t = 0.0;
        if s != Screen::Shop {
            self.msg.clear();
        }
    }
    pub fn hide(&mut self) {
        self.cur = None;
        self.btns.clear();
    }

    /// Handles menu input for this frame. Call before `Game::update`.
    pub fn update(&mut self, g: &mut Game, dt: f64) -> Request {
        // follow the game's state changes (pause from the game, results after the delay)
        match g.state {
            State::Paused if self.cur.is_none() => self.show(Screen::Pause),
            State::Results if self.cur.is_none() => {
                g.results_delay -= dt;
                if g.results_delay <= 0.0 {
                    self.show(Screen::Results);
                }
            }
            _ => {}
        }
        if self.cur == Some(Screen::Title) {
            self.title_t += dt;
        }
        self.screen_t += dt;
        let Some(cur) = self.cur else { return Request::None };
        if self.btns.is_empty() {
            return Request::None;
        }
        let inp = &g.input;
        // mouse hover / click (in CSS px -> layout px)
        let to_l = |p: (f64, f64)| ((p.0 - self.ox) / self.s, (p.1 - self.oy) / self.s);
        let hit = |p: (f64, f64), btns: &[Btn]| btns.iter().position(|b| b.enabled && p.0 >= b.x && p.0 <= b.x + b.w && p.1 >= b.y && p.1 <= b.y + b.h);
        if inp.mouse != self.mouse_prev {
            self.mouse_prev = inp.mouse;
            if let Some(i) = hit(to_l(inp.mouse), &self.btns) {
                self.focus = i;
                self.focus_visible = false;
            }
        }
        let mut act = None;
        if let Some(p) = inp.mouse_click {
            if let Some(i) = hit(to_l(p), &self.btns) {
                self.focus = i;
                act = Some(self.btns[i].act);
            }
        }
        let dir = if inp.tap_up() {
            Some((0.0, -1.0))
        } else if inp.tap_down() {
            Some((0.0, 1.0))
        } else if inp.tap_left() {
            Some((-1.0, 0.0))
        } else if inp.tap_right() {
            Some((1.0, 0.0))
        } else if inp.tap_key(sdl2::keyboard::Scancode::Tab) {
            Some((9.0, 9.0))
        } else {
            None
        };
        if let Some((dx, dy)) = dir {
            self.focus_visible = true;
            self.move_focus(dx, dy);
            g.sound.play("ui", None);
        }
        if act.is_none() && inp.tap_confirm() && self.focus < self.btns.len() && self.btns[self.focus].enabled {
            act = Some(self.btns[self.focus].act);
        }
        if act.is_none() && inp.tap_back() {
            act = match cur {
                Screen::Pause => Some(Act::Resume),
                Screen::Select | Screen::Shop | Screen::Help => Some(Act::Title),
                Screen::Brief(_) => Some(Act::Play),
                _ => None,
            };
        }
        match act {
            Some(a) => self.act(g, a),
            None => Request::None,
        }
    }

    fn move_focus(&mut self, dx: f64, dy: f64) {
        let n = self.btns.len();
        if dx == 9.0 {
            for k in 1..=n {
                let i = (self.focus + k) % n;
                if self.btns[i].enabled {
                    self.focus = i;
                    return;
                }
            }
            return;
        }
        let c = &self.btns[self.focus.min(n - 1)];
        let (cx, cy) = (c.x + c.w / 2.0, c.y + c.h / 2.0);
        let mut best = None;
        let mut bd = f64::MAX;
        for (i, b) in self.btns.iter().enumerate() {
            if i == self.focus || !b.enabled {
                continue;
            }
            let (bx, by) = (b.x + b.w / 2.0, b.y + b.h / 2.0);
            let along = (bx - cx) * dx + (by - cy) * dy;
            if along <= 4.0 {
                continue;
            }
            let across = ((bx - cx) * dy).abs() + ((by - cy) * dx).abs();
            let d = along + across * 2.0;
            if d < bd {
                bd = d;
                best = Some(i);
            }
        }
        if let Some(i) = best {
            self.focus = i;
        }
    }

    pub fn act(&mut self, g: &mut Game, a: Act) -> Request {
        if !matches!(a, Act::Buy(_) | Act::Look(_) | Act::Reset) {
            g.sound.play("ui", None);
        }
        if a != Act::Reset {
            self.confirm_reset = false;
        }
        match a {
            Act::Title => {
                g.state = State::Title;
                self.show(Screen::Title);
                g.sound.music_start(crate::audio::Mood::Menu);
                g.sound.music_intensity(0.0);
            }
            Act::Play => self.show(Screen::Select),
            Act::Shop => self.show(Screen::Shop),
            Act::Help => self.show(Screen::Help),
            Act::Brief(i) => self.show(Screen::Brief(i)),
            Act::Start(i) => {
                self.hide();
                g.start_shift(i);
                g.input.end_frame();
            }
            Act::Resume => {
                self.hide();
                g.resume();
                g.input.end_frame();
            }
            Act::Restart => {
                self.hide();
                g.state = State::Title;
                g.start_shift(g.shift_idx);
                g.input.end_frame();
            }
            Act::Quit => {
                g.to_menu();
                self.show(Screen::Title);
            }
            Act::Next => match g.shift_idx {
                Some(i) if i + 1 < SHIFTS.len() => self.show(Screen::Brief(Some(i + 1))),
                _ => self.show(Screen::Select),
            },
            Act::Buy(k) => {
                let u = &UPGRADES[k];
                let lv = g.save.upg(u.id);
                if lv < 3 && g.save.fish >= u.cost[lv as usize] {
                    g.save.fish -= u.cost[lv as usize];
                    *upg_mut(&mut g.save, u.id) += 1;
                    g.persist();
                    g.sound.play("star", None);
                } else {
                    g.sound.play("wrong", None);
                }
            }
            Act::Look(k) => {
                if g.buy_or_wear_look(k) {
                    g.sound.play("ui", None);
                } else {
                    g.sound.play("wrong", None);
                    self.msg = format!("Need {} Fish Treats for that coat.", COAT_COSTS[k]);
                }
            }
            Act::CopyCode => {
                self.code = encode_save(&g.save);
                self.msg = "Save code copied to the clipboard.".into();
                return Request::SetClipboard(self.code.clone());
            }
            Act::LoadCode => return Request::ReadClipboard,
            Act::Sound => {
                g.save.sound = !g.save.sound;
                g.sound.set_enabled(g.save.sound);
                g.persist();
            }
            Act::Music => {
                g.save.music = !g.save.music;
                g.sound.set_music(g.save.music);
                g.persist();
            }
            Act::Shake => {
                g.save.shake = !g.save.shake;
                g.persist();
            }
            Act::Fullscreen => return Request::ToggleFullscreen,
            Act::Support => return Request::OpenUrl(KOFI_URL),
            Act::Controls => g.cycle_controls(),
            Act::Reset => {
                if self.confirm_reset {
                    g.save = save::Save::default();
                    g.set_look("tabby");
                    self.confirm_reset = false;
                    self.show(Screen::Title);
                } else {
                    self.confirm_reset = true;
                }
                g.sound.play("ui", None);
            }
            Act::Exit => return Request::Exit,
        }
        Request::None
    }

    /// Called with the clipboard text after a ReadClipboard request.
    pub fn load_code(&mut self, g: &mut Game, text: &str) {
        self.code = text.trim().to_string();
        match decode_save(text) {
            Some(s) => {
                let look = s.look.clone();
                g.save = s;
                g.set_look(if look.is_empty() { "tabby" } else { &look });
                g.sound.set_enabled(g.save.sound);
                g.sound.set_music(g.save.music);
                g.sound.play("uiok", None);
                self.msg = "Progress loaded on this device.".into();
            }
            None => {
                g.sound.play("wrong", None);
                self.msg = "That code did not work. Copy a PURR1: code first, then try again.".into();
            }
        }
    }

    // ------------------------------------------------------------ drawing
    /// Draws the current screen into the HUD canvas (CSS px transform already applied by caller via dpr).
    pub fn draw(&mut self, c: &mut Canvas, g: &Game) {
        let Some(cur) = self.cur else { return };
        let (vw, vh, dpr) = (g.vw, g.vh, g.dpr);
        c.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        c.global_alpha(1.0);
        // backdrop
        match cur {
            Screen::Title => {
                c.fill_rect_linear(0.0, 0.0, vw, vh, 0.0, 0.0, vw, 0.0, &[(0.0, "rgba(39,71,201,0.88)"), (0.48, "rgba(39,71,201,0.6)"), (1.0, "rgba(39,71,201,0.08)")]);
            }
            Screen::Pause | Screen::Results => {
                c.fill_style("rgba(29,27,46,0.55)");
                c.fill_rect(0.0, 0.0, vw, vh);
            }
            _ => {
                c.fill_rect_linear(0.0, 0.0, vw, vh, 0.0, 0.0, 0.0, vh, &[(0.0, "rgba(39,71,201,0.55)"), (1.0, "rgba(29,27,46,0.45)")]);
            }
        }
        // layout box for this screen (virtual px), scaled to fit
        let (lw, lh) = match cur {
            Screen::Title => (1100.0, 640.0),
            Screen::Select => (1240.0, 600.0),
            Screen::Brief(_) => (1000.0, 660.0),
            Screen::Shop => (1200.0, 840.0),
            Screen::Help => (1000.0, 640.0),
            Screen::Pause => (420.0, 494.0),
            Screen::Results => (1000.0, 660.0),
        };
        let pad = if vw < 700.0 { 10.0 } else { 28.0 };
        self.s = ((vw - pad * 2.0) / lw).min((vh - pad * 2.0) / lh).min(1.0);
        self.ox = (vw - lw * self.s) / 2.0;
        self.oy = (vh - lh * self.s) / 2.0;
        c.set_transform(dpr * self.s, 0.0, 0.0, dpr * self.s, dpr * self.ox, dpr * self.oy);
        if let Screen::Brief(i) = cur {
            let d = match i {
                Some(i) => &SHIFTS[i],
                None => &PATROL,
            };
            for r in d.crimes.iter().map(|c| c.0).chain(std::iter::once("magpie")) {
                if !self.portraits.iter().any(|p| p.0 == r) {
                    let mut h = Human::new(0, 0.0, 0.0, r);
                    h.angry = r != "civ";
                    h.carry = match r {
                        "shoplifter" => Some("sack"),
                        "fish" => Some("fish"),
                        "pickpocket" => Some("wallet"),
                        _ => None,
                    };
                    h.has_snack = r == "litter";
                    h.spd = 0.0;
                    h.phase = 0.0;
                    self.portraits.push((r, h));
                }
            }
        }
        let mut b = vec![];
        match cur {
            Screen::Title => self.draw_title(c, g, &mut b, lw, lh),
            Screen::Select => self.draw_select(c, g, &mut b, lw, lh),
            Screen::Brief(i) => self.draw_brief(c, g, &mut b, i, lw, lh),
            Screen::Shop => self.draw_shop(c, g, &mut b, lw, lh),
            Screen::Help => self.draw_help(c, g, &mut b, lw, lh),
            Screen::Pause => self.draw_pause(c, g, &mut b, lw, lh),
            Screen::Results => self.draw_results(c, g, &mut b, lw, lh),
        }
        if self.pending_focus_primary || self.focus >= b.len() || !b[self.focus].enabled {
            self.focus = b.iter().position(|x| x.primary).or_else(|| b.iter().position(|x| x.enabled)).unwrap_or(0);
            self.pending_focus_primary = false;
        }
        // focus ring (keyboard / gamepad)
        if self.focus_visible {
            if let Some(f) = b.get(self.focus) {
                c.rr(f.x - 5.0, f.y - 5.0, f.w + 10.0, f.h + 10.0, 18.0);
                c.line_width(4.0);
                c.stroke_style("#7ae8ff");
                c.stroke();
            }
        }
        self.btns = b;
    }

    fn card(&self, c: &mut Canvas, x: f64, y: f64, w: f64, h: f64) {
        c.rr(x + 7.0, y + 8.0, w, h, 22.0);
        c.fill_style("rgba(29,27,46,0.5)");
        c.fill();
        c.rr(x, y, w, h, 22.0);
        c.blob("#ffffff", 3.0);
    }

    #[allow(clippy::too_many_arguments)]
    fn button(&self, c: &mut Canvas, b: &mut Vec<Btn>, x: f64, y: f64, label: &str, size: f64, style: Style, act: Act, enabled: bool, primary: bool) -> f64 {
        let chip = matches!(style, Style::Chip(_) | Style::Danger);
        let font = if chip { FontId::NunitoX } else { FontId::Lilita };
        c.font(font, size);
        let tw = c.measure_text(label);
        let (px, h) = if chip { (14.0, 44.0) } else if size >= 24.0 { (28.0, 58.0) } else if size <= 17.0 { (16.0, 44.0) } else { (22.0, 50.0) };
        let w = tw + px * 2.0;
        let hover = b.len() == self.focus && enabled;
        c.global_alpha(if enabled { 1.0 } else { 0.6 });
        let (bg, fg) = match style {
            Style::Sun => (SUN, INK),
            Style::Blue => (BLUE, "#ffffff"),
            Style::Ghost => ("#ffffff", INK),
            Style::Chip(true) => ("#ffffff", INK),
            Style::Chip(false) => ("#e4e0ee", SOFT_INK),
            Style::Danger => ("#ffffff", "#c0302a"),
        };
        if chip {
            c.rr(x, y, w, h, h / 2.0);
            c.blob(bg, 2.5);
        } else {
            c.rr(x, y + 5.0, w, h, 14.0);
            c.blob(INK, 0.0);
            c.rr(x, y, w, h, 14.0);
            let hv = shade_hover(bg);
            c.blob(if hover && enabled { &hv } else { bg }, 3.0);
        }
        c.fill_style(fg);
        c.text_align(Align::Center);
        c.text_baseline(Baseline::Middle);
        c.fill_text(label, x + w / 2.0, y + h / 2.0 + 1.0);
        c.global_alpha(1.0);
        b.push(Btn { x, y, w, h, act, enabled, primary });
        w
    }

    fn toggles(&self, c: &mut Canvas, g: &Game, b: &mut Vec<Btn>, x: f64, y: f64) {
        let s = &g.save;
        let x0 = x;
        let mut x = x;
        x += self.button(c, b, x, y, &format!("Sound {}", if s.sound { "on" } else { "off" }), 14.0, Style::Chip(s.sound), Act::Sound, true, false) + 10.0;
        x += self.button(c, b, x, y, &format!("Music {}", if s.music { "on" } else { "off" }), 14.0, Style::Chip(s.music), Act::Music, true, false) + 10.0;
        self.button(c, b, x, y, &format!("Screen Shake {}", if s.shake { "On" } else { "Off" }), 14.0, Style::Chip(s.shake), Act::Shake, true, false);
        self.display_toggles(c, g, b, x0, y + 46.0);
    }

    /// Fullscreen and Controls chips, on their own row under the sound toggles.
    fn display_toggles(&self, c: &mut Canvas, g: &Game, b: &mut Vec<Btn>, x: f64, y: f64) {
        let fs = g.fullscreen;
        let x = x + self.button(c, b, x, y, &format!("Fullscreen {}", if fs { "on" } else { "off" }), 14.0, Style::Chip(fs), Act::Fullscreen, true, false) + 10.0;
        let mode = match g.controls_mode() {
            "touch" => "Touch",
            "keys" => "Keyboard",
            _ => "Auto",
        };
        self.button(c, b, x, y, &format!("Controls: {mode}"), 14.0, Style::Chip(true), Act::Controls, true, false);
    }

    fn heading(&self, c: &mut Canvas, text: &str, x: f64, y: f64, size: f64, col: &str) {
        c.font(FontId::Lilita, size);
        c.fill_style(col);
        c.text_align(Align::Left);
        c.text_baseline(Baseline::Alphabetic);
        c.fill_text(text, x, y);
    }
    fn text(&self, c: &mut Canvas, text: &str, x: f64, y: f64, size: f64, col: &str, font: FontId) {
        c.font(font, size);
        c.fill_style(col);
        c.text_align(Align::Left);
        c.text_baseline(Baseline::Alphabetic);
        c.fill_text(text, x, y);
    }
    /// wrapped paragraph; returns the y after the last line
    #[allow(clippy::too_many_arguments)]
    fn para(&self, c: &mut Canvas, text: &str, x: f64, y: f64, w: f64, size: f64, col: &str, font: FontId) -> f64 {
        c.font(font, size);
        let mut y = y;
        for l in wrap(c, text, w) {
            self.text(c, &l, x, y, size, col, font);
            y += size * 1.45;
        }
        y
    }

    fn draw_title(&self, c: &mut Canvas, g: &Game, b: &mut Vec<Btn>, _lw: f64, lh: f64) {
        let s = &g.save;
        let x = 20.0;
        let mut y = 120.0;
        // badge line
        c.font(FontId::NunitoX, 14.0);
        let bw = c.measure_text("City Paws Police Department") + 24.0;
        c.rr(x, y, bw, 30.0, 15.0);
        c.blob(SUN, 2.5);
        self.text(c, "City Paws Police Department", x + 12.0, y + 20.0, 14.0, INK, FontId::NunitoX);
        y += 30.0 + 14.0 + 120.0;
        // logo
        c.font(FontId::Lilita, 148.0);
        c.text_align(Align::Left);
        c.text_baseline(Baseline::Alphabetic);
        c.fill_style(INK);
        c.line_width(18.0);
        c.stroke_style(INK);
        c.line_join_round();
        c.stroke_text("Purrsuit", x, y + 7.0);
        c.fill_text("Purrsuit", x, y + 7.0);
        c.stroke_text("Purrsuit", x, y);
        c.fill_style(SUN);
        c.fill_text("Purrsuit", x, y);
        y += 46.0;
        let tag = "Officer Whiskers is on patrol. Litterbugs, jaywalkers, taggers and thieves: nobody breaks the rules on these streets.";
        c.font(FontId::Nunito, 19.0);
        for l in wrap(c, tag, 540.0) {
            self.text(c, &l, x, y + 2.0, 19.0, "rgba(29,27,46,0.5)", FontId::Nunito);
            self.text(c, &l, x, y, 19.0, "#ffffff", FontId::Nunito);
            y += 28.0;
        }
        y += 18.0;
        let mut bx = x;
        bx += self.button(c, b, bx, y, "Start Patrol", 24.0, Style::Sun, Act::Play, true, true) + 12.0;
        bx += self.button(c, b, bx, y + 4.0, "Precinct", 20.0, Style::Blue, Act::Shop, true, false) + 12.0;
        bx += self.button(c, b, bx, y + 4.0, "How to Play?", 20.0, Style::Ghost, Act::Help, true, false) + 12.0;
        self.button(c, b, bx, y + 4.0, "Quit", 20.0, Style::Ghost, Act::Exit, true, false);
        y += 90.0;
        let total: i64 = s.stars.iter().sum();
        c.star5(x + 10.0, y - 6.0, 10.0, 4.5);
        c.blob(SUN, 2.0);
        let st = format!("{} / 15 stars", total);
        self.text(c, &st, x + 26.0, y, 17.0, "#ffffff", FontId::NunitoX);
        let mut mx = x + 26.0 + c.measure_text(&st) + 34.0;
        art::draw_fish(c, mx, y - 6.0, 0.8, "#ff8c5a", 0.0);
        let ft = format!("{} fish treats", s.fish);
        self.text(c, &ft, mx + 20.0, y, 17.0, "#ffffff", FontId::NunitoX);
        mx += 20.0 + c.measure_text(&ft) + 24.0;
        if s.patrol_best > 0 {
            self.text(c, &format!("Patrol best {}", s.patrol_best), mx, y, 17.0, "#ffffff", FontId::NunitoX);
        }
        y += 22.0;
        self.toggles(c, g, b, x, y);
        // badge + cat
        let t = self.title_t;
        let (cx, cy) = (850.0, lh / 2.0 - 10.0);
        let sc = 0.85;
        c.save();
        c.translate(cx, cy);
        c.rotate((t * 0.6).sin() * 0.03);
        c.star(0.0, 0.0, 230.0 * sc, 175.0 * sc, 7, -PI / 2.0 + t * 0.05);
        c.fill_style(SUN);
        c.fill();
        c.line_width(8.0 * sc);
        c.stroke_style(INK);
        c.stroke();
        c.star(0.0, 0.0, 200.0 * sc, 152.0 * sc, 7, -PI / 2.0 + t * 0.05);
        c.stroke_style("#e8b820");
        c.line_width(4.0 * sc);
        c.stroke();
        c.restore();
        let mut cat = Cat::new(0.0, 0.0);
        cat.face = Face::Down;
        cat.phase = 0.0;
        cat.spd = 0.0;
        cat.state = "move";
        cat.seed = 1.0;
        cat.happy_t = if (t * 0.8).sin() > 0.93 { 1.0 } else { 0.0 };
        let breathe = 1.0 + (t * 2.2).sin() * 0.012;
        c.save();
        c.translate(cx, cy + 150.0 * sc);
        c.scale(7.0 * sc * breathe, 7.0 * sc / breathe);
        art::draw_cat(c, &cat, &g.cat_colors, t);
        c.restore();
        self.kofi_banner(c, b, cx, 536.0, t);
    }

    /// The Ko-fi banner under the title cat, centred on `cx`.
    fn kofi_banner(&self, c: &mut Canvas, b: &mut Vec<Btn>, cx: f64, y: f64, t: f64) {
        let (title, sub) = ("Support Me on Ko-fi", "Treat Officer Whiskers to a coffee");
        c.font(FontId::Lilita, 22.0);
        let tw = c.measure_text(title);
        c.font(FontId::NunitoX, 14.0);
        let tw = tw.max(c.measure_text(sub));
        let (mug, h) = (80.0, 72.0);
        let w = mug + 16.0 + tw + 20.0;
        let x = cx - w / 2.0;
        let up = if b.len() == self.focus { y - 3.0 } else { y };
        c.rr(x, y + 6.0, w, h, 18.0);
        c.blob(INK, 3.0);
        c.save();
        c.rr(x, up, w, h, 18.0);
        c.clip();
        c.fill_style("#fff6e0");
        c.fill_rect(x, up, w, h);
        c.fill_style("#ff6b5e");
        c.fill_rect(x, up, mug, h);
        c.fill_style(INK);
        c.fill_rect(x + mug, up, 3.0, h);
        c.restore();
        c.rr(x, up, w, h, 18.0);
        c.line_width(3.0);
        c.stroke_style(INK);
        c.stroke();
        c.save();
        c.translate(x + 9.0, up + 6.0);
        c.scale(60.0 / 64.0, 60.0 / 64.0);
        draw_mug(c, t);
        c.restore();
        self.text(c, title, x + mug + 16.0, up + 33.0, 22.0, INK, FontId::Lilita);
        self.text(c, sub, x + mug + 16.0, up + 53.0, 14.0, "#4a4a66", FontId::NunitoX);
        b.push(Btn { x, y, w, h: h + 6.0, act: Act::Support, enabled: true, primary: false });
    }

    fn head_row(&self, c: &mut Canvas, b: &mut Vec<Btn>, x: f64, y: f64, w: f64, kicker: &str, title: &str, back: Option<(&str, Act)>) {
        let mut ty = y + 40.0;
        if !kicker.is_empty() {
            self.text(c, kicker, x, y + 14.0, 14.0, SOFT_INK, FontId::NunitoX);
            ty += 20.0;
        }
        self.heading(c, title, x, ty, 44.0, INK);
        if let Some((label, act)) = back {
            c.font(FontId::Lilita, 17.0);
            let bw = c.measure_text(label) + 32.0;
            self.button(c, b, x + w - bw, y, label, 17.0, Style::Ghost, act, true, false);
        }
    }

    fn draw_select(&self, c: &mut Canvas, g: &Game, b: &mut Vec<Btn>, lw: f64, lh: f64) {
        let s = &g.save;
        self.card(c, 0.0, 0.0, lw, lh);
        let (x0, y0, w) = (26.0, 26.0, lw - 52.0);
        self.head_row(c, b, x0, y0, w, "", "Choose Shift to Start", Some(("Back", Act::Title)));
        // six shifts and Free Patrol: two rows of four
        let cols = 4;
        let gap = 14.0;
        let cw = (w - gap * (cols - 1) as f64) / cols as f64;
        let ch = 220.0;
        for i in 0..=SHIFTS.len() {
            let (cx, cy) = (x0 + (i % cols) as f64 * (cw + gap), y0 + 84.0 + (i / cols) as f64 * (ch + gap + 6.0));
            let patrol = i == SHIFTS.len();
            let def = if patrol { &PATROL } else { &SHIFTS[i] };
            let locked = if patrol { s.unlocked < 2 } else { i as i64 >= s.unlocked };
            let (c1, c2) = theme_cols(def.theme);
            let focused = b.len() == self.focus;
            c.global_alpha(if locked { 0.55 } else { 1.0 });
            let lift = if focused && !locked { -3.0 } else { 0.0 };
            c.rr(cx, cy + 6.0, cw, ch, 18.0);
            c.blob(INK, 0.0);
            c.save();
            c.rr(cx, cy + lift, cw, ch, 18.0);
            c.fill_style("#ffffff");
            c.fill();
            c.clip();
            // band with diagonal second colour
            c.fill_style(if locked { "#8a8a9a" } else { c1 });
            c.fill_rect(cx, cy + lift, cw, 64.0);
            c.begin_path();
            c.move_to(cx + cw * 0.6, cy + lift + 64.0);
            c.line_to(cx + cw, cy + lift + 64.0 - cw * 0.4);
            c.line_to(cx + cw, cy + lift + 64.0);
            c.close_path();
            c.fill_style(if locked { "#b0b0bc" } else { c2 });
            c.fill();
            c.restore();
            c.begin_path();
            c.move_to(cx, cy + lift + 64.0);
            c.line_to(cx + cw, cy + lift + 64.0);
            c.line_width(3.0);
            c.stroke_style(INK);
            c.stroke();
            c.rr(cx, cy + lift, cw, ch, 18.0);
            c.line_width(3.0);
            c.stroke();
            let num = if patrol { "Endless".to_string() } else { format!("Shift {}", i + 1) };
            c.font(FontId::NunitoX, 13.0);
            let nw = c.measure_text(&num) + 16.0;
            c.rr(cx + 14.0, cy + lift + 10.0, nw, 22.0, 8.0);
            c.blob(INK, 0.0);
            self.text(c, &num, cx + 22.0, cy + lift + 26.0, 13.0, "#ffffff", FontId::NunitoX);
            c.text_align(Align::Right);
            c.font(FontId::NunitoX, 13.0);
            let tod = if patrol { "Random City" } else { def.sub };
            c.fill_style(INK);
            c.fill_text(tod, cx + cw - 13.0, cy + lift + 27.0);
            c.fill_style("#ffffff");
            c.fill_text(tod, cx + cw - 14.0, cy + lift + 26.0);
            self.heading(c, def.name, cx + 14.0, cy + lift + 100.0, 26.0, INK);
            if !patrol {
                for k in 0..3 {
                    c.star5(cx + 26.0 + k as f64 * 26.0, cy + lift + 128.0, 11.0, 5.0);
                    c.blob(if (k as i64) < s.stars.get(i).copied().unwrap_or(0) { SUN } else { "#e4e0ee" }, 2.0);
                }
            }
            let sub = if patrol {
                if !locked { format!("Every crime, rising chaos. Best {}", s.patrol_best) } else { "Clear Shift 1 to unlock".into() }
            } else if locked {
                "Locked: clear the previous shift".into()
            } else if s.best.get(i).copied().unwrap_or(0) > 0 {
                format!("Best {}", s.best[i])
            } else if def.boss {
                "Boss Shift".into()
            } else {
                format!("Quota {}", def.quota)
            };
            self.para(c, &sub, cx + 14.0, cy + lift + if patrol { 130.0 } else { 162.0 }, cw - 28.0, 14.0, SOFT_INK, FontId::NunitoX);
            c.global_alpha(1.0);
            let primary = !patrol && i as i64 == (s.unlocked - 1).min(SHIFTS.len() as i64 - 1);
            b.push(Btn { x: cx, y: cy, w: cw, h: ch, act: Act::Brief(if patrol { None } else { Some(i) }), enabled: !locked, primary });
        }
    }

    fn draw_brief(&self, c: &mut Canvas, g: &Game, b: &mut Vec<Btn>, idx: Option<usize>, lw: f64, lh: f64) {
        let d = match idx {
            Some(i) => &SHIFTS[i],
            None => &PATROL,
        };
        self.card(c, 0.0, 0.0, lw, lh);
        let (c1, _) = theme_cols(d.theme);
        c.save();
        c.rr(0.0, 0.0, lw, lh, 22.0);
        c.clip();
        c.fill_style(c1);
        c.fill_rect(0.0, 0.0, 12.0, lh);
        c.restore();
        let (x0, y0, w) = (30.0, 26.0, lw - 56.0);
        let kicker = format!("{} · {}", if d.endless { "Free patrol".to_string() } else { format!("Shift {}", idx.unwrap() + 1) }, d.sub);
        self.head_row(c, b, x0, y0, w, &kicker, d.name, Some(("Back", Act::Play)));
        let goal = if d.endless {
            "No timer. Keep City Trust above zero as long as you can.".to_string()
        } else if d.boss {
            "Catch the Magpie before she escapes. She breaks free twice, so you need to win three struggles.".into()
        } else {
            format!("Catch {} rule-breakers in {}:{:02}.", d.quota, (d.time / 60.0).floor(), d.time as i64 % 60)
        };
        let mut y = self.para(c, &goal, x0, y0 + 110.0, w, 19.0, INK, FontId::NunitoX);
        y += 10.0;
        if let Some(text) = mission_text(d.name) {
            let done = g.save.extra.get("missions").and_then(|v| v.get(idx.map(|i| i.to_string()).unwrap_or_default())).is_some();
            let line = format!("Bonus mission: {}. {}", text, if done { "Done!" } else { "+30 Fish Treats" });
            y = self.para(c, &line, x0, y, w, 17.0, INK, FontId::NunitoX) + 6.0;
        }
        self.heading(c, "Wanted in This Area", x0, y, 24.0, INK);
        y += 16.0;
        let mut roles: Vec<&'static str> = d.crimes.iter().map(|c| c.0).collect();
        if d.boss {
            roles.insert(0, "magpie");
        }
        let cols = if roles.len() > 4 { 3 } else { 2 };
        let gap = 12.0;
        let cw = (w - gap * (cols as f64 - 1.0)) / cols as f64;
        let ch = 132.0;
        for (k, r) in roles.iter().enumerate() {
            let info = crime(r).unwrap();
            let (cx, cy) = (x0 + (k % cols) as f64 * (cw + gap), y + (k / cols) as f64 * (ch + gap));
            let boss = *r == "magpie";
            c.rr(cx, cy, cw, ch, 16.0);
            c.blob(if boss { "#f1e6ff" } else { "#fffaf0" }, 2.5);
            // portrait
            c.rr(cx + 10.0, cy + 12.0, 72.0, 90.0, 12.0);
            c.blob(if boss { "#d8c2ff" } else { "#ffe8c2" }, 2.5);
            c.save();
            c.rr(cx + 10.0, cy + 12.0, 72.0, 90.0, 12.0);
            c.clip();
            if let Some((_, h)) = self.portraits.iter().find(|p| p.0 == *r) {
                c.save();
                c.translate(cx + 46.0, cy + 96.0);
                art::draw_human(c, h, Some((120.0 - 12.0) / 48.0 * 0.75));
                c.restore();
            }
            c.restore();
            let tx = cx + 94.0;
            let tw = cw - 104.0;
            self.text(c, info.name, tx, cy + 28.0, 18.0, INK, FontId::NunitoX);
            if !g.save.seen_crimes.contains_key(*r) {
                c.font(FontId::NunitoX, 18.0);
                let nx = tx + c.measure_text(info.name) + 8.0;
                c.rr(nx, cy + 14.0, 40.0, 18.0, 9.0);
                c.blob("#ff4a3a", 0.0);
                self.text(c, "New", nx + 7.0, cy + 28.0, 12.0, "#ffffff", FontId::NunitoX);
            }
            self.para(c, info.desc, tx, cy + 46.0, tw, 12.5, "#3a3a52", FontId::Nunito);
            let pts = format!("{} pts{}", info.pts, if info.minor { ", ticket on touch" } else { ", struggles when grabbed" });
            self.text(c, &pts, tx, cy + ch - 12.0, 13.0, "#c0302a", FontId::NunitoX);
        }
        let label = "Start Shift";
        c.font(FontId::Lilita, 24.0);
        let bw = c.measure_text(label) + 56.0;
        if !g.input.using_touch {
            c.text_align(Align::Right);
            c.font(FontId::NunitoX, 15.0);
            c.text_align(Align::Right);
            c.fill_style(SOFT_INK);
            c.fill_text("Enter to Start", x0 + w - bw - 16.0, lh - 50.0);
        }
        self.button(c, b, x0 + w - bw, lh - 84.0, label, 24.0, Style::Sun, Act::Start(idx), true, true);
    }

    fn draw_shop(&self, c: &mut Canvas, g: &Game, b: &mut Vec<Btn>, lw: f64, lh: f64) {
        let s = &g.save;
        self.card(c, 0.0, 0.0, lw, lh);
        let (x0, y0, w) = (26.0, 26.0, lw - 52.0);
        self.head_row(c, b, x0, y0, w, "Precinct", "Upgrades", None);
        // fish bank
        let fish = s.fish.to_string();
        c.font(FontId::NunitoX, 15.0);
        let label_x = x0 + w - c.measure_text("fish treats");
        c.font(FontId::Lilita, 26.0);
        let fish_x = label_x - 6.0 - c.measure_text(&fish);
        art::draw_fish(c, fish_x - 24.0, y0 + 40.0, 1.0, "#ff8c5a", 0.0);
        self.text(c, &fish, fish_x, y0 + 50.0, 26.0, INK, FontId::Lilita);
        self.text(c, "fish treats", label_x, y0 + 50.0, 15.0, SOFT_INK, FontId::NunitoX);
        let mut y = self.para(c, "Earn fish treats by scoring on shifts and picking up fish around town. Spend them on better paws.", x0, y0 + 96.0, w, 16.0, INK, FontId::Nunito);
        y += 8.0;
        self.heading(c, "Officer Whiskers' coat", x0, y, 21.0, INK);
        y += 10.0;
        let mut x = x0;
        for (k, (key, cc)) in CAT_LOOKS.iter().enumerate() {
            let label = if g.owns_look(key) { cc.name.to_string() } else { format!("{} · {} Fish", cc.name, COAT_COSTS[k]) };
            x += self.button(c, b, x, y, &label, 14.0, Style::Chip(s.look == *key), Act::Look(k), true, false) + 10.0;
        }
        y += 58.0;
        let cols = 3;
        let gap = 12.0;
        let cw = (w - gap * 2.0) / 3.0;
        let ch = 88.0;
        for (k, u) in UPGRADES.iter().enumerate() {
            let (cx, cy) = (x0 + (k % cols) as f64 * (cw + gap), y + (k / cols) as f64 * (ch + gap));
            c.rr(cx, cy, cw, ch, 16.0);
            c.blob("#fffaf0", 2.5);
            self.text(c, u.name, cx + 14.0, cy + 28.0, 20.0, INK, FontId::Lilita);
            self.text(c, u.desc, cx + 14.0, cy + 50.0, 14.0, "#3a3a52", FontId::Nunito);
            let lv = s.upg(u.id);
            for i in 0..3 {
                c.rr(cx + 14.0 + i as f64 * 32.0, cy + 62.0, 26.0, 10.0, 5.0);
                c.blob(if (i as i64) < lv { "#ff8a3a" } else { "#ffffff" }, 2.0);
            }
            let max = lv >= 3;
            let cost = if max { 0 } else { u.cost[lv as usize] };
            let label = if max { "Maxed".to_string() } else { format!("{} fish", cost) };
            c.font(FontId::Lilita, 17.0);
            let bw = c.measure_text(&label) + 32.0;
            self.button(c, b, cx + cw - bw - 14.0, cy + 19.0, &label, 17.0, if !max && s.fish >= cost { Style::Sun } else { Style::Ghost }, Act::Buy(k), !max, false);
        }
        y += 2.0 * (ch + gap) + 20.0;
        self.heading(c, "Badges", x0, y, 21.0, INK);
        y += 12.0;
        let earned = s.extra.get("badges").and_then(|v| v.as_object());
        let (bcols, bgap, bh) = (4, 10.0, 54.0);
        let bw = (w - bgap * (bcols - 1) as f64) / bcols as f64;
        for (k, (id, name, hint)) in BADGES.iter().enumerate() {
            let got = earned.and_then(|m| m.get(*id)).and_then(|v| v.as_bool()).unwrap_or(false);
            let (bx, by) = (x0 + (k % bcols) as f64 * (bw + bgap), y + (k / bcols) as f64 * (bh + bgap));
            c.rr(bx, by, bw, bh, 12.0);
            c.fill_style(if got { "#fff3c4" } else { "#f3f0fa" });
            c.fill();
            c.line_width(2.5);
            c.stroke_style(if got { INK } else { "#b8b4cc" });
            if !got {
                c.set_line_dash(&[6.0, 4.0], 0.0);
            }
            c.stroke();
            c.set_line_dash(&[], 0.0);
            let col = if got { INK } else { SOFT_INK };
            self.text(c, if got { name } else { "???" }, bx + 12.0, by + 22.0, 15.0, col, FontId::NunitoX);
            self.text(c, hint, bx + 12.0, by + 42.0, 13.0, col, FontId::Nunito);
        }
        y += 2.0 * (bh + bgap) + 20.0;
        self.heading(c, "Offline Save", x0, y, 21.0, INK);
        y = self.para(c, "Progress is saved on this computer. To move it to another device (or to or from the web version), copy the save code and paste it there. Codes from the HTML build work here.", x0, y + 24.0, w, 14.0, INK, FontId::Nunito);
        // code box
        c.rr(x0, y - 4.0, w, 40.0, 10.0);
        c.blob("#f3f0fa", 2.0);
        let shown = if self.code.is_empty() { "Copy a save code, then press Load code from clipboard".to_string() } else { self.code.clone() };
        c.font(FontId::Nunito, 13.0);
        let mut line = shown.clone();
        while c.measure_text(&line) > w - 24.0 && line.len() > 4 {
            line.truncate(line.len() - 4);
            line.push('…');
            line = line.replace("……", "…");
        }
        self.text(c, &line, x0 + 12.0, y + 21.0, 13.0, if self.code.is_empty() { "#9a98b0" } else { INK }, FontId::Nunito);
        y += 48.0;
        let mut x = x0;
        x += self.button(c, b, x, y, "Show Saved Code", 17.0, Style::Sun, Act::CopyCode, true, false) + 10.0;
        x += self.button(c, b, x, y, "Load Pasted Code", 17.0, Style::Blue, Act::LoadCode, true, false) + 14.0;
        if !self.msg.is_empty() {
            self.text(c, &self.msg, x, y + 27.0, 14.0, INK, FontId::NunitoX);
        }
        let by = lh - 74.0;
        self.button(c, b, x0, by + 3.0, if self.confirm_reset { "Press Again to Erase All Progress" } else { "Reset Progress" }, 14.0, Style::Danger, Act::Reset, true, false);
        c.font(FontId::Lilita, 20.0);
        let dw = c.measure_text("Done") + 44.0;
        self.button(c, b, x0 + w - dw, by, "Done", 20.0, Style::Sun, Act::Title, true, true);
    }

    fn draw_help(&self, c: &mut Canvas, _g: &Game, b: &mut Vec<Btn>, lw: f64, lh: f64) {
        self.card(c, 0.0, 0.0, lw, lh);
        let (x0, y0, w) = (26.0, 26.0, lw - 52.0);
        // Back is the primary button here, as in the HTML build
        self.heading(c, "How to Play?", x0, y0 + 40.0, 44.0, INK);
        c.font(FontId::Lilita, 17.0);
        let bw = c.measure_text("Back") + 32.0;
        self.button(c, b, x0 + w - bw, y0, "Back", 17.0, Style::Ghost, Act::Title, true, true);
        let rows = [
            ("Move", "WASD or arrows"),
            ("Sprint", "Hold Shift"),
            ("Sneak", "Hold C or Ctrl"),
            ("Pounce", "Space"),
            ("Meow (stun)", "E"),
            ("Cat Eyes", "Hold Q"),
            ("Clock out", "Enter (after quota)"),
            ("Pause", "Esc or P"),
        ];
        let colw = (w - 30.0) / 2.0;
        let mut y = y0 + 96.0;
        self.heading(c, "Controls", x0, y, 22.0, INK);
        y += 14.0;
        for (a, k) in rows {
            y += 32.0;
            self.text(c, a, x0, y, 15.0, INK, FontId::NunitoX);
            c.font(FontId::NunitoX, 14.0);
            let kw = c.measure_text(k) + 16.0;
            c.rr(x0 + 140.0, y - 18.0, kw, 24.0, 6.0);
            c.blob("#f3f0fa", 1.5);
            self.text(c, k, x0 + 148.0, y, 14.0, INK, FontId::NunitoX);
            c.begin_path();
            c.move_to(x0, y + 10.0);
            c.line_to(x0 + colw, y + 10.0);
            c.line_width(1.5);
            c.stroke_style("#e4e0ee");
            c.stroke();
        }
        self.para(c, "A gamepad works too: left stick, A to pounce, X to meow, Y for Cat Eyes, bumpers to sprint and sneak, Start to pause.", x0, y + 40.0, colw, 14.0, "#3a3a52", FontId::Nunito);
        let x1 = x0 + colw + 30.0;
        let mut y = y0 + 96.0;
        self.heading(c, "Your Patrol Area", x1, y, 22.0, INK);
        y += 30.0;
        let steps = [
            "Spot it. Rule-breakers look shifty right before they act. If you see the act, they're marked with a red !. If a citizen reports it, you get an orange search circle instead.",
            "Stay sneaky. The ring over a suspect's head fills as they notice you. Sneak, hide in boxes and bushes, or come from behind. Catch them before it fills for Silent Paws x2.",
            "Chase. Spotted suspects run for the city edge or try to lose you. Keep them in sight. Sprint, pounce, and meow to freeze them.",
            "Book 'em. Small fry get a ticket on touch. Big crooks struggle: hit Pounce when the needle crosses the gold zone.",
            "Careful. Pouncing innocent people or letting suspects escape costs City Trust. Hit zero and you're suspended.",
        ];
        for (i, st) in steps.iter().enumerate() {
            self.text(c, &format!("{}.", i + 1), x1, y, 14.0, INK, FontId::NunitoX);
            y = self.para(c, st, x1 + 20.0, y, colw - 20.0, 14.0, INK, FontId::Nunito) + 6.0;
        }
        self.para(c, "Quick catches chain into combos. Grab catnip for zoomies, and pick up litter for tidy points.", x1, y + 4.0, colw, 14.0, "#3a3a52", FontId::Nunito);
        let _ = lh;
    }

    fn draw_pause(&self, c: &mut Canvas, g: &Game, b: &mut Vec<Btn>, lw: f64, lh: f64) {
        self.card(c, 0.0, 0.0, lw, lh);
        self.heading(c, "Paused", 26.0, 66.0, 44.0, INK);
        let bw = lw - 52.0;
        let col = |c: &mut Canvas, b: &mut Vec<Btn>, y: f64, label: &str, size: f64, st: Style, act: Act, primary: bool, me: &Ui| {
            let n = b.len();
            me.button(c, b, 26.0, y, label, size, st, act, true, primary);
            // stretch to full width like the HTML column layout
            let bt = &mut b[n];
            let old_w = bt.w;
            bt.w = bw;
            if old_w < bw {
                // redraw at full width
                let (x, y, h) = (bt.x, bt.y, bt.h);
                let hover = n == me.focus;
                let (bg, fg) = match st {
                    Style::Sun => (SUN, INK),
                    Style::Blue => (BLUE, "#ffffff"),
                    _ => ("#ffffff", INK),
                };
                c.rr(x, y + 5.0, bw, h, 14.0);
                c.blob(INK, 0.0);
                c.rr(x, y, bw, h, 14.0);
                let hv = shade_hover(bg);
                c.blob(if hover { &hv } else { bg }, 3.0);
                c.font(FontId::Lilita, size);
                c.fill_style(fg);
                c.text_align(Align::Center);
                c.text_baseline(Baseline::Middle);
                c.fill_text(label, x + bw / 2.0, y + h / 2.0 + 1.0);
            }
        };
        col(c, b, 100.0, "Resume", 24.0, Style::Sun, Act::Resume, true, self);
        col(c, b, 176.0, "Restart Shift", 20.0, Style::Blue, Act::Restart, false, self);
        col(c, b, 244.0, "Quit to Menu", 20.0, Style::Ghost, Act::Quit, false, self);
        // toggles wrap to two rows in the narrow card
        let s = &g.save;
        let mut x = 26.0;
        x += self.button(c, b, x, 316.0, &format!("Sound {}", if s.sound { "on" } else { "off" }), 14.0, Style::Chip(s.sound), Act::Sound, true, false) + 10.0;
        self.button(c, b, x, 316.0, &format!("Music {}", if s.music { "on" } else { "off" }), 14.0, Style::Chip(s.music), Act::Music, true, false);
        self.button(c, b, 26.0, 370.0, &format!("Screen Shake {}", if s.shake { "On" } else { "Off" }), 14.0, Style::Chip(s.shake), Act::Shake, true, false);
        self.display_toggles(c, g, b, 26.0, 424.0);
        let _ = lh;
    }

    fn draw_results(&self, c: &mut Canvas, g: &Game, b: &mut Vec<Btn>, lw: f64, lh: f64) {
        let Some(r) = &g.result else { return };
        let d = g.def;
        let st = &g.stats_;
        self.card(c, 0.0, 0.0, lw, lh);
        let (x0, y0, w) = (26.0, 26.0, lw - 52.0);
        c.text_align(Align::Center);
        c.font(FontId::NunitoX, 14.0);
        c.fill_style(SOFT_INK);
        c.fill_text(d.name, lw / 2.0, y0 + 16.0);
        let title = if r.win {
            if d.boss {
                "Case closed!"
            } else if d.endless {
                "Patrol over"
            } else {
                "Shift complete!"
            }
        } else {
            "Shift failed"
        };
        c.font(FontId::Lilita, 44.0);
        c.fill_style(if r.win { "#1f8a4a" } else { "#c0302a" });
        c.fill_text(title, lw / 2.0, y0 + 60.0);
        let why = if r.win && !d.endless {
            if d.boss {
                "The Magpie is behind bars. Great work, Officer Whiskers.".to_string()
            } else {
                format!("Quota met: {} of {}. Great work, Officer Whiskers.", g.caught, d.quota)
            }
        } else {
            r.why.clone()
        };
        c.font(FontId::NunitoX, 17.0);
        c.fill_style(INK);
        c.fill_text(&why, lw / 2.0, y0 + 92.0);
        // stars pop in one by one
        let since = self.screen_t;
        for k in 0..3 {
            let t = since - (0.3 + k as f64 * 0.25);
            let on = (k as i64) < r.stars;
            let pop = if on { clamp(t / 0.25, 0.0, 1.0) } else { 1.0 };
            let sc = if on && pop < 1.0 { ease_out_back(pop) } else { 1.0 };
            let x = lw / 2.0 + (k as f64 - 1.0) * 66.0;
            if on && t < 0.0 {
                c.star5(x, y0 + 140.0, 27.0, 12.0);
                c.blob("#e4e0ee", 3.0);
                continue;
            }
            c.save();
            c.translate(x, y0 + 140.0);
            c.scale(sc, sc);
            c.star5(0.0, 0.0, 27.0, 12.0);
            c.blob(if on { SUN } else { "#e4e0ee" }, 3.0);
            c.restore();
        }
        c.text_align(Align::Center);
        c.font(FontId::Lilita, 48.0);
        c.fill_style(INK);
        c.fill_text(&g.score.to_string(), lw / 2.0, y0 + 222.0);
        if r.new_best {
            let sw = c.measure_text(&g.score.to_string());
            c.rr(lw / 2.0 + sw / 2.0 + 10.0, y0 + 186.0, 80.0, 24.0, 12.0);
            c.blob("#ff4a3a", 0.0);
            c.font(FontId::NunitoX, 13.0);
            c.fill_style("#ffffff");
            c.fill_text("New best", lw / 2.0 + sw / 2.0 + 50.0, y0 + 203.0);
        }
        art::draw_fish(c, lw / 2.0 - 90.0, y0 + 250.0, 0.9, "#ff8c5a", 0.0);
        c.font(FontId::NunitoX, 18.0);
        c.text_align(Align::Left);
        c.fill_style(INK);
        c.fill_text(&format!("+{} fish treats", r.fish), lw / 2.0 - 68.0, y0 + 256.0);
        if r.mission_now {
            c.fill_style(INK);
            c.fill_text("Bonus mission complete: +30 Fish Treats", lw / 2.0 - 68.0, y0 + 304.0);
        }
        if !r.earned.is_empty() {
            c.fill_style(INK);
            c.fill_text(&format!("New badge: {}!", r.earned.join(", ")), lw / 2.0 - 68.0, y0 + 280.0);
        }
        // two columns
        let colw = (w - 30.0) / 2.0;
        let row = |c: &mut Canvas, x: f64, y: f64, a: &str, v: &str| {
            c.font(FontId::NunitoX, 15.0);
            c.text_align(Align::Left);
            c.fill_style(INK);
            c.fill_text(a, x + 2.0, y);
            c.font(FontId::Lilita, 18.0);
            c.text_align(Align::Right);
            c.fill_text(v, x + colw - 2.0, y);
            c.begin_path();
            c.move_to(x, y + 9.0);
            c.line_to(x + colw, y + 9.0);
            c.line_width(1.5);
            c.stroke_style("#e4e0ee");
            c.stroke();
        };
        let ty = y0 + 300.0;
        self.heading(c, "Booked", x0, ty, 22.0, INK);
        let mut y = ty + 30.0;
        if st.by_type.is_empty() {
            row(c, x0, y, "Nobody caught", "0");
        }
        for (k, v) in &st.by_type {
            row(c, x0, y, crime(k).map(|i| i.name).unwrap_or(k), &v.to_string());
            y += 30.0;
        }
        let x1 = x0 + colw + 30.0;
        self.heading(c, "Shift Report", x1, ty, 22.0, INK);
        let combo = if st.max_combo > 1 { format!("x{:.1}", (1.0 + 0.5 * (st.max_combo - 1) as f64).min(4.0)) } else { "-".into() };
        let extra = [
            ("Silent Paws catches", st.silent.to_string()),
            ("Caught in the act", st.in_act.to_string()),
            ("Best combo", combo),
            ("Crimes deterred", st.deterred.to_string()),
            ("Litter tidied", st.litter.to_string()),
            ("Wrong tackles", st.wrong.to_string()),
            ("Got away", st.escaped.to_string()),
            ("Pigeons startled", st.pigeons.to_string()),
        ];
        let mut y = ty + 30.0;
        for (a, v) in extra.iter().take(4) {
            row(c, x1, y, a, v);
            y += 28.0;
        }
        // second half under the first column if it is short
        let mut yy = y;
        for (a, v) in extra.iter().skip(4) {
            row(c, x1, yy, a, v);
            yy += 28.0;
        }
        let has_next = r.win && matches!(g.shift_idx, Some(i) if i + 1 < SHIFTS.len());
        // buttons right-aligned
        let by = lh - 80.0;
        let mut labels: Vec<(&str, f64, Style, Act, bool)> = vec![
            ("Menu", 20.0, Style::Ghost, Act::Quit, false),
            ("Precinct", 20.0, Style::Blue, Act::Shop, false),
            ("Retry", if has_next { 20.0 } else { 24.0 }, if has_next { Style::Ghost } else { Style::Sun }, Act::Restart, !has_next),
        ];
        if has_next {
            labels.push(("Next Shift", 24.0, Style::Sun, Act::Next, true));
        }
        let widths: Vec<f64> = labels
            .iter()
            .map(|(l, s, ..)| {
                c.font(FontId::Lilita, *s);
                c.measure_text(l) + if *s >= 24.0 { 56.0 } else { 44.0 }
            })
            .collect();
        let total: f64 = widths.iter().sum::<f64>() + 12.0 * (labels.len() as f64 - 1.0);
        let mut x = x0 + w - total;
        for (i, (l, s, stl, a, p)) in labels.iter().enumerate() {
            let yoff = if *s >= 24.0 { 0.0 } else { 4.0 };
            self.button(c, b, x, by + yoff, l, *s, *stl, *a, true, *p);
            x += widths[i] + 12.0;
        }
    }
}

/// Coffee mug with cat ears and a heart, in a 64x64 box. Same shapes as svgMug() in the web build.
fn draw_mug(c: &mut Canvas, t: f64) {
    c.line_cap_round();
    c.line_join_round();
    for (k, sx) in [24.0, 34.0].into_iter().enumerate() {
        let wave = (t * 2.6 + k as f64 * PI).sin();
        c.global_alpha(0.78 + 0.22 * wave);
        c.begin_path();
        c.move_to(sx, 13.0 - wave * 1.5);
        c.quad_to(sx - 4.0, 9.0 - wave * 1.5, sx, 5.0 - wave * 1.5);
        c.line_width(3.0);
        c.stroke_style("#ffffff");
        c.stroke();
    }
    c.global_alpha(1.0);
    for (w, col) in [(9.0, INK), (3.5, "#ffffff")] {
        c.begin_path();
        c.move_to(45.0, 33.0);
        c.quad_to(58.0, 29.0, 57.0, 40.0);
        c.quad_to(56.0, 49.0, 44.0, 48.0);
        c.line_width(w);
        c.stroke_style(col);
        c.stroke();
    }
    c.begin_path();
    c.move_to(12.0, 27.0);
    for (x, y) in [(13.0, 15.0), (23.0, 22.0), (35.0, 22.0), (45.0, 15.0), (46.0, 27.0), (46.0, 46.0)] {
        c.line_to(x, y);
    }
    c.quad_to(46.0, 57.0, 35.0, 57.0);
    c.line_to(23.0, 57.0);
    c.quad_to(12.0, 57.0, 12.0, 46.0);
    c.close_path();
    c.blob("#ffffff", 3.0);
    c.begin_path();
    c.move_to(29.0, 50.0);
    c.bezier_to(15.0, 41.0, 19.0, 32.0, 25.0, 32.0);
    c.quad_to(28.0, 32.0, 29.0, 35.5);
    c.quad_to(30.0, 32.0, 33.0, 32.0);
    c.bezier_to(39.0, 32.0, 43.0, 41.0, 29.0, 50.0);
    c.close_path();
    c.blob("#ff4a3a", 2.5);
}

fn shade_hover(c: &str) -> String {
    shade(c, 0.05)
}
