//! Keyboard, gamepad and touch input, mirroring the Input object in 01_core.js
//! and the Touch object in 07_ui.js.

use sdl2::controller::{Axis, Button};
use sdl2::keyboard::Scancode;
use std::collections::HashSet;

#[derive(Default)]
pub struct Input {
    pub down: HashSet<Scancode>,
    pub pressed: HashSet<Scancode>,
    pub pad_x: f64,
    pub pad_y: f64,
    /// buttons by Web "standard gamepad" index, so the JS bindings carry over
    pub pad: [bool; 17],
    pub pad_prev: [bool; 17],
    pub mouse_click: Option<(f64, f64)>,
    pub mouse: (f64, f64),
    pub using_touch: bool,
    pub touch: Touch,
}

/// Touch button slots. 0..5 can be held; PAUSE and CLOCKOUT are taps only.
pub const T_SPRINT: usize = 0;
pub const T_SNEAK: usize = 1;
pub const T_EYES: usize = 2;
pub const T_POUNCE: usize = 3;
pub const T_MEOW: usize = 4;
pub const T_PAUSE: usize = 5;
pub const T_CLOCKOUT: usize = 6;
/// Stick radius in logical pixels, as in the HTML build.
pub const STICK_R: f64 = 52.0;

/// On-screen controls state (virtual stick on the left, buttons on the right).
#[derive(Default)]
pub struct Touch {
    pub jx: f64,
    pub jy: f64,
    pub btn: [bool; 5],
    pub tap: [bool; 7],
    /// (finger id, origin x, origin y)
    pub stick: Option<(i64, f64, f64)>,
    pub knob: (f64, f64),
    /// fingers holding a button: (finger id, slot)
    pub fingers: Vec<(i64, usize)>,
}

/// One on-screen button: slot, centre x, centre y, radius, label, fill colour.
pub type TouchButton = (usize, f64, f64, f64, &'static str, &'static str);

/// Button layout, matching #tbtns in the HTML build: a 3-column grid in the bottom-right
/// corner with Meow, Eyes and Sneak on top and Sprint and a big Pounce below.
pub fn touch_buttons(vw: f64, vh: f64) -> [TouchButton; 5] {
    let (small, big, gap) = (62.0, 92.0, 10.0);
    let x0 = vw - 12.0 - (small * 3.0 + gap * 2.0);
    let row2_bottom = vh - 14.0;
    let row1_cy = row2_bottom - big - gap - small / 2.0;
    let col = |i: f64| x0 + small / 2.0 + i * (small + gap);
    [
        (T_MEOW, col(0.0), row1_cy, small / 2.0, "Meow", "#bdf3ff"),
        (T_EYES, col(1.0), row1_cy, small / 2.0, "Eyes", "#e2ccff"),
        (T_SNEAK, col(2.0), row1_cy, small / 2.0, "Sneak", "#ffffff"),
        (T_SPRINT, col(0.0), row2_bottom - small / 2.0, small / 2.0, "Sprint", "#c8f5d4"),
        (T_POUNCE, (col(1.0) + col(2.0)) / 2.0, row2_bottom - big / 2.0, big / 2.0, "Pounce", "#ff8a3a"),
    ]
}

/// Pause button rect (x, y, w, h): bottom-left on wide screens, top-centre on narrow ones.
pub fn pause_rect(vw: f64, vh: f64) -> (f64, f64, f64, f64) {
    let (w, h) = (74.0, 36.0);
    if vw >= 700.0 {
        (14.0, vh - 14.0 - h, w, h)
    } else {
        ((vw - w) / 2.0, 46.0, w, h)
    }
}

impl Touch {
    fn set_stick(&mut self, x: f64, y: f64) {
        let Some((_, ox, oy)) = self.stick else { return };
        let (mut dx, mut dy) = (x - ox, y - oy);
        let m = dx.hypot(dy);
        if m > STICK_R {
            dx = dx / m * STICK_R;
            dy = dy / m * STICK_R;
        }
        self.knob = (dx, dy);
        self.jx = if dx.abs() < 6.0 { 0.0 } else { dx / STICK_R };
        self.jy = if dy.abs() < 6.0 { 0.0 } else { dy / STICK_R };
    }
    /// A finger went down at logical (x, y) during play.
    pub fn down(&mut self, id: i64, x: f64, y: f64, vw: f64, vh: f64, qte: bool, clock: Option<(f64, f64, f64, f64)>) {
        for (slot, cx, cy, r, _, _) in touch_buttons(vw, vh) {
            if (x - cx).hypot(y - cy) < r + 6.0 {
                self.btn[slot] = true;
                self.tap[slot] = true;
                if qte {
                    self.tap[T_POUNCE] = true;
                }
                self.fingers.push((id, slot));
                return;
            }
        }
        let (px, py, pw, ph) = pause_rect(vw, vh);
        if x > px - 4.0 && x < px + pw + 4.0 && y > py - 4.0 && y < py + ph + 4.0 {
            self.tap[T_PAUSE] = true;
            return;
        }
        // during a struggle any tap counts
        if qte {
            self.tap[T_POUNCE] = true;
            return;
        }
        if let Some((bx, by, bw, bh)) = clock {
            if x > bx && x < bx + bw && y > by && y < by + bh + 8.0 {
                self.tap[T_CLOCKOUT] = true;
                return;
            }
        }
        if self.stick.is_none() && x < vw * 0.6 {
            self.stick = Some((id, x, y));
            self.set_stick(x, y);
        }
    }
    pub fn moved(&mut self, id: i64, x: f64, y: f64) {
        if matches!(self.stick, Some((sid, _, _)) if sid == id) {
            self.set_stick(x, y);
        }
    }
    pub fn up(&mut self, id: i64) {
        if matches!(self.stick, Some((sid, _, _)) if sid == id) {
            self.stick = None;
            self.jx = 0.0;
            self.jy = 0.0;
            self.knob = (0.0, 0.0);
        }
        self.fingers.retain(|&(f, _)| f != id);
        for i in 0..self.btn.len() {
            self.btn[i] = self.fingers.iter().any(|&(_, s)| s == i);
        }
    }
    /// Drop every held finger (focus lost, or play ended).
    pub fn release_all(&mut self) {
        self.stick = None;
        self.jx = 0.0;
        self.jy = 0.0;
        self.knob = (0.0, 0.0);
        self.fingers.clear();
        self.btn = [false; 5];
    }
}

pub fn std_index(b: Button) -> Option<usize> {
    Some(match b {
        Button::A => 0,
        Button::B => 1,
        Button::X => 2,
        Button::Y => 3,
        Button::LeftShoulder => 4,
        Button::RightShoulder => 5,
        Button::Back => 8,
        Button::Start => 9,
        Button::LeftStick => 10,
        Button::RightStick => 11,
        Button::DPadUp => 12,
        Button::DPadDown => 13,
        Button::DPadLeft => 14,
        Button::DPadRight => 15,
        Button::Guide => 16,
        _ => return None,
    })
}

impl Input {
    pub fn key_down(&mut self, s: Scancode) {
        if !self.down.contains(&s) {
            self.pressed.insert(s);
        }
        self.down.insert(s);
    }
    pub fn key_up(&mut self, s: Scancode) {
        self.down.remove(&s);
    }
    pub fn blur(&mut self) {
        self.down.clear();
        self.touch.release_all();
    }
    pub fn pad_axis(&mut self, a: Axis, v: i16) {
        let f = v as f64 / 32767.0;
        let dz = |v: f64| if v.abs() < 0.2 { 0.0 } else { v.clamp(-1.0, 1.0) };
        match a {
            Axis::LeftX => self.pad_x = dz(f),
            Axis::LeftY => self.pad_y = dz(f),
            Axis::TriggerLeft => self.pad[6] = f > 0.5,
            Axis::TriggerRight => self.pad[7] = f > 0.5,
            _ => {}
        }
    }
    pub fn pad_button(&mut self, b: Button, down: bool) {
        if let Some(i) = std_index(b) {
            self.pad[i] = down;
        }
    }
    fn key(&self, codes: &[Scancode]) -> bool {
        codes.iter().any(|c| self.down.contains(c))
    }
    fn hit(&self, codes: &[Scancode]) -> bool {
        codes.iter().any(|c| self.pressed.contains(c))
    }
    fn pad_hit(&self, i: usize) -> bool {
        self.pad[i] && !self.pad_prev[i]
    }
    /// (x, y, magnitude)
    pub fn axis(&self) -> (f64, f64, f64) {
        use Scancode::*;
        let mut x = 0.0;
        let mut y = 0.0;
        if self.key(&[A, Left]) {
            x -= 1.0;
        }
        if self.key(&[D, Right]) {
            x += 1.0;
        }
        if self.key(&[W, Up]) {
            y -= 1.0;
        }
        if self.key(&[S, Down]) {
            y += 1.0;
        }
        x += self.pad_x + self.touch.jx;
        y += self.pad_y + self.touch.jy;
        if self.pad[14] {
            x -= 1.0;
        }
        if self.pad[15] {
            x += 1.0;
        }
        if self.pad[12] {
            y -= 1.0;
        }
        if self.pad[13] {
            y += 1.0;
        }
        let m = x.hypot(y);
        if m > 1.0 {
            x /= m;
            y /= m;
        }
        (x, y, m.min(1.0))
    }
    pub fn act_sprint(&self) -> bool {
        use Scancode::*;
        self.key(&[LShift, RShift, L]) || self.touch.btn[T_SPRINT] || self.pad[5] || self.pad[7]
    }
    pub fn act_sneak(&self) -> bool {
        use Scancode::*;
        self.key(&[LCtrl, RCtrl, C]) || self.touch.btn[T_SNEAK] || self.pad[4] || self.pad[6]
    }
    pub fn act_eyes(&self) -> bool {
        self.key(&[Scancode::Q]) || self.touch.btn[T_EYES] || self.pad[3]
    }
    pub fn tap_pounce(&self) -> bool {
        use Scancode::*;
        self.hit(&[Space, J, K]) || self.touch.tap[T_POUNCE] || self.pad_hit(0)
    }
    pub fn tap_meow(&self) -> bool {
        self.hit(&[Scancode::E]) || self.touch.tap[T_MEOW] || self.pad_hit(2)
    }
    pub fn tap_pause(&self) -> bool {
        self.hit(&[Scancode::Escape, Scancode::P]) || self.touch.tap[T_PAUSE] || self.pad_hit(9)
    }
    pub fn tap_confirm(&self) -> bool {
        self.hit(&[Scancode::Return, Scancode::KpEnter, Scancode::Space]) || self.pad_hit(0) || self.pad_hit(9)
    }
    pub fn tap_back(&self) -> bool {
        self.hit(&[Scancode::Escape, Scancode::Backspace]) || self.pad_hit(1)
    }
    pub fn tap_clockout(&self) -> bool {
        self.hit(&[Scancode::Return, Scancode::KpEnter]) || self.touch.tap[T_CLOCKOUT]
    }
    pub fn tap_up(&self) -> bool {
        self.hit(&[Scancode::Up, Scancode::W]) || self.pad_hit(12)
    }
    pub fn tap_down(&self) -> bool {
        self.hit(&[Scancode::Down, Scancode::S]) || self.pad_hit(13)
    }
    pub fn tap_left(&self) -> bool {
        self.hit(&[Scancode::Left, Scancode::A]) || self.pad_hit(14)
    }
    pub fn tap_right(&self) -> bool {
        self.hit(&[Scancode::Right, Scancode::D]) || self.pad_hit(15)
    }
    pub fn tap_key(&self, s: Scancode) -> bool {
        self.pressed.contains(&s)
    }
    pub fn end_frame(&mut self) {
        self.pressed.clear();
        self.pad_prev = self.pad;
        self.mouse_click = None;
        self.touch.tap = [false; 7];
    }
}
