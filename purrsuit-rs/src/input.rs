//! Keyboard and gamepad input, mirroring the Input object in 01_core.js.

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
        x += self.pad_x;
        y += self.pad_y;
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
        self.key(&[LShift, RShift, L]) || self.pad[5] || self.pad[7]
    }
    pub fn act_sneak(&self) -> bool {
        use Scancode::*;
        self.key(&[LCtrl, RCtrl, C]) || self.pad[4] || self.pad[6]
    }
    pub fn act_eyes(&self) -> bool {
        self.key(&[Scancode::Q]) || self.pad[3]
    }
    pub fn tap_pounce(&self) -> bool {
        use Scancode::*;
        self.hit(&[Space, J, K]) || self.pad_hit(0)
    }
    pub fn tap_meow(&self) -> bool {
        self.hit(&[Scancode::E]) || self.pad_hit(2)
    }
    pub fn tap_pause(&self) -> bool {
        self.hit(&[Scancode::Escape, Scancode::P]) || self.pad_hit(9)
    }
    pub fn tap_confirm(&self) -> bool {
        self.hit(&[Scancode::Return, Scancode::KpEnter, Scancode::Space]) || self.pad_hit(0) || self.pad_hit(9)
    }
    pub fn tap_back(&self) -> bool {
        self.hit(&[Scancode::Escape, Scancode::Backspace]) || self.pad_hit(1)
    }
    pub fn tap_clockout(&self) -> bool {
        self.hit(&[Scancode::Return, Scancode::KpEnter])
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
    }
}
