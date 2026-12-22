//! Synthesized audio, ported from the Web Audio code in 01_core.js.
//!
//! The HTML build has no audio files: every effect and the jazz cop-show loop are built from
//! oscillators, a noise buffer, biquad filters and gain envelopes. This module reimplements that
//! graph in a software mixer running in the SDL audio callback, with the music sequencer inside
//! the callback so its timing is sample accurate.

use crate::util::{clamp, rand, Mulberry32, T};
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wave {
    Sine,
    Square,
    Saw,
    Tri,
    Noise,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FKind {
    Lowpass,
    Highpass,
    Bandpass,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bus {
    Sfx,
    MusLp,
    MusBase,
    MusChase,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Ev {
    Set,
    Lin,
    Exp,
}

/// An automatable parameter (setValueAtTime / linearRamp / exponentialRamp), times relative to voice start.
#[derive(Clone, Debug)]
pub struct Param {
    v0: f64,
    evs: Vec<(f64, f64, Ev)>,
}
impl Param {
    pub fn new(v: f64) -> Param {
        Param { v0: v, evs: vec![] }
    }
    pub fn set(mut self, t: f64, v: f64) -> Self {
        self.evs.push((t, v, Ev::Set));
        self
    }
    pub fn lin(mut self, t: f64, v: f64) -> Self {
        self.evs.push((t, v, Ev::Lin));
        self
    }
    pub fn exp(mut self, t: f64, v: f64) -> Self {
        self.evs.push((t, v, Ev::Exp));
        self
    }
    fn at(&self, t: f64) -> f64 {
        let mut pt = 0.0;
        let mut pv = self.v0;
        for &(et, ev, k) in &self.evs {
            if t < et {
                return match k {
                    Ev::Set => pv,
                    Ev::Lin => {
                        let f = if et > pt { (t - pt) / (et - pt) } else { 1.0 };
                        pv + (ev - pv) * f
                    }
                    Ev::Exp => {
                        let f = if et > pt { (t - pt) / (et - pt) } else { 1.0 };
                        if pv <= 0.0 || ev <= 0.0 {
                            pv
                        } else {
                            pv * (ev / pv).powf(f)
                        }
                    }
                };
            }
            pt = et;
            pv = ev;
        }
        pv
    }
}

#[derive(Clone, Debug)]
pub struct Filt {
    pub kind: FKind,
    pub freq: Param,
    pub q: f64,
    pub weight: f64,
}

/// One scheduled sound: a source, optional parallel filters, a gain envelope and a bus.
#[derive(Clone, Debug)]
pub struct Voice {
    pub delay: f64,
    pub dur: f64,
    pub wave: Wave,
    pub freq: Param,
    pub detune: f64,
    pub filters: Vec<Filt>,
    pub gain: Param,
    pub bus: Bus,
}

#[derive(Default, Clone, Copy)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}
impl Biquad {
    fn set(&mut self, kind: FKind, f: f64, q: f64, sr: f64) {
        let f = clamp(f, 10.0, sr * 0.49);
        let w0 = 2.0 * std::f64::consts::PI * f / sr;
        let (s, c) = w0.sin_cos();
        // Web Audio treats Q of lowpass/highpass in dB, bandpass Q as linear
        let alpha = match kind {
            FKind::Bandpass => s / (2.0 * q.max(0.0001)),
            _ => s / (2.0 * 10f64.powf(q / 20.0)),
        };
        let (b0, b1, b2) = match kind {
            FKind::Lowpass => ((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0),
            FKind::Highpass => ((1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0),
            FKind::Bandpass => (alpha, 0.0, -alpha),
        };
        let a0 = 1.0 + alpha;
        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = -2.0 * c / a0;
        self.a2 = (1.0 - alpha) / a0;
    }
    fn run(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

struct Live {
    v: Voice,
    start: u64,
    phase: f64,
    noise_pos: usize,
    bq: Vec<Biquad>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Day,
    Night,
    Boss,
    Menu,
}

pub enum Cmd {
    Voices(Vec<Voice>),
    MusicStart(Mood),
    MusicStop,
    Intensity(f64),
    Master(bool),
    MusicOn(bool),
}

struct Smooth {
    v: f64,
    target: f64,
    tc: f64,
}
impl Smooth {
    fn step(&mut self, dt: f64) -> f64 {
        self.v += (self.target - self.v) * (1.0 - (-dt / self.tc.max(1e-4)).exp());
        self.v
    }
}

pub struct Mixer {
    rx: Receiver<Cmd>,
    sr: f64,
    t: u64,
    voices: Vec<Live>,
    noise: Vec<f32>,
    master: Smooth,
    mus: Smooth,
    base: Smooth,
    chase: Smooth,
    lp_freq: Smooth,
    lp: Biquad,
    comp_env: f64,
    // music sequencer
    on: bool,
    want_on: bool,
    step: usize,
    next: f64,
    bpm: f64,
    mood: Mood,
    lead: Vec<i32>,
}

fn mtof(m: f64) -> f64 {
    440.0 * 2f64.powf((m - 69.0) / 12.0)
}

impl Mixer {
    pub fn new(rx: Receiver<Cmd>, sr: f64, sound: bool, music: bool) -> Mixer {
        let mut noise = Vec::with_capacity(sr as usize);
        let mut s: u32 = 0x1234567;
        for _ in 0..sr as usize {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            noise.push((s as f64 / u32::MAX as f64 * 2.0 - 1.0) as f32);
        }
        let mut r = Mulberry32::new(77);
        let scale = [62, 65, 67, 69, 72, 74, 77];
        let lead = (0..64)
            .map(|_| {
                if r.next() < 0.42 {
                    scale[(r.next() * scale.len() as f64).floor() as usize]
                } else {
                    0
                }
            })
            .collect();
        let mut lp = Biquad::default();
        lp.set(FKind::Lowpass, 2400.0, 1.0, sr);
        Mixer {
            rx,
            sr,
            t: 0,
            voices: vec![],
            noise,
            master: Smooth { v: if sound { 0.8 } else { 0.0 }, target: if sound { 0.8 } else { 0.0 }, tc: 0.05 },
            mus: Smooth { v: if music { 0.32 } else { 0.0 }, target: if music { 0.32 } else { 0.0 }, tc: 0.1 },
            base: Smooth { v: 1.0, target: 1.0, tc: 0.4 },
            chase: Smooth { v: 0.0, target: 0.0, tc: 0.4 },
            lp_freq: Smooth { v: 2400.0, target: 2400.0, tc: 0.3 },
            lp,
            comp_env: 0.0,
            on: false,
            want_on: false,
            step: 0,
            next: 0.0,
            bpm: 110.0,
            mood: Mood::Day,
            lead,
        }
    }
    fn now(&self) -> f64 {
        self.t as f64 / self.sr
    }
    fn add(&mut self, v: Voice, at: f64) {
        if self.voices.len() > 160 {
            return;
        }
        let start = (at * self.sr).max(self.t as f64) as u64;
        let nf = v.filters.len();
        let noise_pos = if v.wave == Wave::Noise { (rand(0.0, 0.5) * self.sr) as usize } else { 0 };
        self.voices.push(Live { v, start, phase: 0.0, noise_pos, bq: vec![Biquad::default(); nf] });
    }
    fn handle(&mut self) {
        while let Ok(c) = self.rx.try_recv() {
            match c {
                Cmd::Voices(vs) => {
                    let now = self.now();
                    for v in vs {
                        let d = v.delay;
                        self.add(v, now + d);
                    }
                }
                Cmd::MusicStart(m) => {
                    self.mood = m;
                    self.want_on = true;
                    self.bpm = match m {
                        Mood::Night => 96.0,
                        Mood::Boss => 128.0,
                        Mood::Menu => 100.0,
                        Mood::Day => 110.0,
                    };
                    self.lp_freq.target = match m {
                        Mood::Night => 1300.0,
                        Mood::Menu => 1800.0,
                        _ => 2600.0,
                    };
                    if !self.on {
                        self.on = true;
                        self.step = 0;
                        self.next = self.now() + 0.1;
                    }
                }
                Cmd::MusicStop => {
                    self.on = false;
                    self.want_on = false;
                }
                Cmd::Intensity(v) => {
                    let x = if self.mood == Mood::Boss { v.max(0.6) } else { v };
                    self.chase.target = (x * std::f64::consts::PI / 2.0).sin();
                    self.base.target = 0.75 + 0.25 * (x * std::f64::consts::PI / 2.0).cos();
                }
                Cmd::Master(on) => self.master.target = if on { 0.8 } else { 0.0 },
                Cmd::MusicOn(on) => self.mus.target = if on { 0.32 } else { 0.0 },
            }
        }
    }

    fn note(&mut self, wave: Wave, m: f64, t: f64, dur: f64, vol: f64, bus: Bus, cutoff: Option<f64>) {
        let v = Voice {
            delay: 0.0,
            dur,
            wave,
            freq: Param::new(mtof(m)),
            detune: 0.0,
            filters: cutoff.map(|c| vec![Filt { kind: FKind::Lowpass, freq: Param::new(c), q: 1.0, weight: 1.0 }]).unwrap_or_default(),
            gain: Param::new(0.0001).exp(0.01, vol).exp(dur, 0.0001),
            bus,
        };
        self.add(v, t);
    }
    fn hit(&mut self, t: f64, vol: f64, f: f64, dur: f64, kind: FKind, bus: Bus) {
        let v = Voice {
            delay: 0.0,
            dur: dur - 0.03,
            wave: Wave::Noise,
            freq: Param::new(0.0),
            detune: 0.0,
            filters: vec![Filt { kind, freq: Param::new(f), q: 1.0, weight: 1.0 }],
            gain: Param::new(vol).exp(dur, 0.0001),
            bus,
        };
        self.add(v, t);
    }
    fn play_step(&mut self, step: usize, t: f64, sx: f64) {
        let bar = step / 16;
        let s = step % 16;
        let night = self.mood == Mood::Night;
        let chords: [(i32, [i32; 4]); 4] = if night {
            [(38, [50, 53, 57, 60]), (34, [46, 50, 53, 57]), (36, [48, 52, 55, 58]), (33, [45, 49, 52, 55])]
        } else {
            [(38, [53, 57, 60, 64]), (43, [53, 55, 59, 62]), (36, [52, 55, 59, 62]), (45, [55, 57, 61, 64])]
        };
        let (root, ch) = chords[bar];
        let next_root = chords[(bar + 1) % 4].0;
        let swing = if s % 2 == 1 { sx * 0.28 } else { 0.0 };
        let tt = t + swing;
        if s % 4 == 0 {
            let walk = [root, root + if night { 3 } else { 4 }, root + 7, next_root + if next_root > root { -1 } else { 1 }];
            self.note(Wave::Tri, walk[s / 4] as f64, t, sx * 3.6, 0.5, Bus::MusLp, Some(900.0));
        }
        if s % 2 == 0 {
            self.hit(tt, if s % 4 == 2 { 0.08 } else { 0.05 }, 8000.0, 0.04, FKind::Highpass, Bus::MusBase);
        }
        if s == 0 || s == 6 || (s == 11 && bar % 2 == 1) {
            for (i, m) in ch.iter().enumerate() {
                self.note(Wave::Square, *m as f64, tt + i as f64 * 0.004, sx * 1.6, 0.035, Bus::MusLp, Some(1500.0));
            }
        }
        if s == 0 || s == 8 || s == 10 {
            let v = Voice {
                delay: 0.0,
                dur: 0.2,
                wave: Wave::Sine,
                freq: Param::new(140.0).exp(0.15, 40.0),
                detune: 0.0,
                filters: vec![],
                gain: Param::new(0.6).exp(0.2, 0.0001),
                bus: Bus::MusChase,
            };
            self.add(v, t);
        }
        if s == 4 || s == 12 {
            self.hit(t, 0.28, 1800.0, 0.14, FKind::Bandpass, Bus::MusChase);
        }
        if s % 2 == 1 {
            self.hit(tt, 0.04, 9000.0, 0.03, FKind::Highpass, Bus::MusChase);
        }
        let ln = self.lead[step];
        if ln != 0 && s % 2 == 0 {
            self.note(Wave::Square, (ln + if night { -2 } else { 0 }) as f64, tt, sx * 1.8, 0.05, Bus::MusChase, Some(2600.0));
        }
        if s % 4 == 2 {
            self.note(Wave::Saw, (root + 12) as f64, tt, sx * 1.2, 0.05, Bus::MusChase, Some(700.0));
        }
    }

    pub fn fill(&mut self, out: &mut [f32], channels: usize) {
        self.handle();
        let frames = out.len() / channels;
        // music lookahead: schedule steps falling in this buffer (+ a little ahead)
        if self.on {
            let horizon = self.now() + frames as f64 / self.sr + 0.05;
            let sixteenth = 60.0 / self.bpm / 4.0;
            while self.next < horizon {
                let (st, nx) = (self.step, self.next);
                self.play_step(st, nx, sixteenth);
                self.next += sixteenth;
                self.step = (self.step + 1) % 64;
            }
        }
        let dt = 1.0 / self.sr;
        let sr = self.sr;
        let mut buses = [0f64; 4];
        for f in 0..frames {
            let t = self.t + f as u64;
            buses.iter_mut().for_each(|b| *b = 0.0);
            for lv in self.voices.iter_mut() {
                if t < lv.start {
                    continue;
                }
                let lt = (t - lv.start) as f64 / sr;
                if lt > lv.v.dur + 0.05 {
                    continue;
                }
                let x = if lv.v.wave == Wave::Noise {
                    let s = self.noise[lv.noise_pos % self.noise.len()] as f64;
                    lv.noise_pos += 1;
                    s
                } else {
                    let fr = lv.v.freq.at(lt) * 2f64.powf(lv.v.detune / 1200.0);
                    lv.phase = (lv.phase + fr / sr).fract();
                    let p = lv.phase;
                    match lv.v.wave {
                        Wave::Sine => (p * std::f64::consts::TAU).sin(),
                        Wave::Square => {
                            if p < 0.5 {
                                1.0
                            } else {
                                -1.0
                            }
                        }
                        Wave::Saw => 2.0 * p - 1.0,
                        Wave::Tri => 1.0 - 4.0 * (p - 0.5).abs(),
                        Wave::Noise => 0.0,
                    }
                };
                let y = if lv.v.filters.is_empty() {
                    x
                } else {
                    let upd = (t - lv.start) % 16 == 0;
                    let mut acc = 0.0;
                    for (i, fl) in lv.v.filters.iter().enumerate() {
                        if upd {
                            let fq = fl.freq.at(lt);
                            lv.bq[i].set(fl.kind, fq, fl.q, sr);
                        }
                        acc += lv.bq[i].run(x) * fl.weight;
                    }
                    acc
                };
                let g = lv.v.gain.at(lt);
                let bi = match lv.v.bus {
                    Bus::Sfx => 0,
                    Bus::MusLp => 1,
                    Bus::MusBase => 2,
                    Bus::MusChase => 3,
                };
                buses[bi] += y * g;
            }
            if f % 32 == 0 {
                let fq = self.lp_freq.step(dt * 32.0);
                self.lp.set(FKind::Lowpass, fq, 1.0, sr);
            }
            let base_g = self.base.step(dt);
            let chase_g = self.chase.step(dt);
            let mus_g = self.mus.step(dt);
            let master_g = self.master.step(dt);
            let lp_out = self.lp.run(buses[1]);
            let music = ((lp_out + buses[2]) * base_g + buses[3] * chase_g) * mus_g;
            let mut s = (buses[0] * 0.9 + music) * master_g;
            // compressor: threshold -14 dB, ratio 4
            let lvl = s.abs();
            let coef = if lvl > self.comp_env { 0.003 } else { 0.25 };
            self.comp_env += (lvl - self.comp_env) * (1.0 - (-dt / coef).exp());
            let th = 0.2;
            if self.comp_env > th {
                let over = self.comp_env / th;
                let gain = over.powf(1.0 / 4.0 - 1.0);
                s *= gain;
            }
            let s = (s * 1.2).tanh() as f32;
            for c in 0..channels {
                out[f * channels + c] = s;
            }
        }
        self.t += frames as u64;
        let now = self.t;
        self.voices.retain(|lv| now < lv.start || ((now - lv.start) as f64 / sr) <= lv.v.dur + 0.05);
    }
}

impl sdl2::audio::AudioCallback for Mixer {
    type Channel = f32;
    fn callback(&mut self, out: &mut [f32]) {
        let ch = 2;
        self.fill(out, ch);
    }
}

// ---------------------------------------------------------------------------------------------
// Game-side API: mirrors Sound.play / Sound.meow / Music.* from the JS build.

#[derive(Clone)]
pub struct Tone {
    pub wave: Wave,
    pub f: f64,
    pub f2: Option<f64>,
    pub dur: f64,
    pub vol: f64,
    pub at: f64,
    pub delay: f64,
    pub filt: Option<FKind>,
    pub ff: f64,
    pub ff2: Option<f64>,
    pub q: f64,
}
impl Default for Tone {
    fn default() -> Self {
        Tone { wave: Wave::Sine, f: 440.0, f2: None, dur: 0.2, vol: 0.3, at: 0.005, delay: 0.0, filt: None, ff: 1000.0, ff2: None, q: 1.0 }
    }
}

pub struct Sound {
    tx: Option<Sender<Cmd>>,
    pub enabled: bool,
    pub music_enabled: bool,
    pub listener: (f64, f64),
    last: HashMap<&'static str, Instant>,
    pending: Vec<Voice>,
}

impl Sound {
    pub fn new(tx: Option<Sender<Cmd>>) -> Sound {
        Sound { tx, enabled: true, music_enabled: true, listener: (0.0, 0.0), last: HashMap::new(), pending: vec![] }
    }
    fn send(&self, c: Cmd) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(c);
        }
    }
    pub fn flush(&mut self) {
        if !self.pending.is_empty() {
            let v = std::mem::take(&mut self.pending);
            self.send(Cmd::Voices(v));
        }
    }
    pub fn set_enabled(&mut self, on: bool) {
        self.enabled = on;
        self.send(Cmd::Master(on));
    }
    pub fn set_music(&mut self, on: bool) {
        self.music_enabled = on;
        self.send(Cmd::MusicOn(on));
    }
    pub fn music_start(&self, m: Mood) {
        self.send(Cmd::MusicStart(m));
    }
    pub fn music_stop(&self) {
        self.send(Cmd::MusicStop);
    }
    pub fn music_intensity(&self, v: f64) {
        self.send(Cmd::Intensity(v));
    }
    fn ok(&self) -> bool {
        self.tx.is_some() && self.enabled
    }
    pub fn sv(&self, pos: Option<(f64, f64)>, range: f64) -> f64 {
        match pos {
            None => 1.0,
            Some((x, y)) => {
                let d = (x - self.listener.0).hypot(y - self.listener.1);
                clamp(1.0 - d / range, 0.0, 1.0)
            }
        }
    }
    fn throttle(&mut self, key: &'static str, ms: u128) -> bool {
        let n = Instant::now();
        if let Some(l) = self.last.get(key) {
            if n.duration_since(*l).as_millis() < ms {
                return false;
            }
        }
        self.last.insert(key, n);
        true
    }
    pub fn tone(&mut self, o: Tone) {
        let mut freq = Param::new(o.f);
        if let Some(f2) = o.f2 {
            freq = freq.exp(o.dur, f2.max(20.0));
        }
        let filters = match o.filt {
            Some(k) => {
                let mut fp = Param::new(o.ff);
                if let Some(f2) = o.ff2 {
                    fp = fp.exp(o.dur, f2);
                }
                vec![Filt { kind: k, freq: fp, q: o.q, weight: 1.0 }]
            }
            None => vec![],
        };
        self.pending.push(Voice {
            delay: o.delay,
            dur: o.dur,
            wave: o.wave,
            freq,
            detune: 0.0,
            filters,
            gain: Param::new(0.0001).exp(o.at, o.vol.max(0.0002)).exp(o.dur, 0.0001),
            bus: Bus::Sfx,
        });
    }
    /// noise({...}); default filter bandpass 1000 Hz
    pub fn noise(&mut self, dur: f64, vol: f64, filt: FKind, f: f64, f2: Option<f64>, q: f64, delay: f64) {
        let mut fp = Param::new(f);
        if let Some(f2) = f2 {
            fp = fp.exp(dur, f2);
        }
        self.pending.push(Voice {
            delay,
            dur,
            wave: Wave::Noise,
            freq: Param::new(0.0),
            detune: 0.0,
            filters: vec![Filt { kind: filt, freq: fp, q, weight: 1.0 }],
            gain: Param::new(0.0001).exp(0.005, vol.max(0.0002)).exp(dur, 0.0001),
            bus: Bus::Sfx,
        });
    }
    /// A cat "meow": a soft "m" hum opening into a long "eh-ow" vowel.
    /// Pitch rises, peaks and falls; three formant filters shape the vowel.
    pub fn meow(&mut self, p: f64, vol: f64, pos: Option<(f64, f64)>) {
        if !self.ok() {
            return;
        }
        let vol = vol * self.sv(pos, 14.0 * T);
        if vol < 0.01 {
            return;
        }
        let p = p * rand(0.94, 1.06);
        self.pending.push(Voice {
            delay: 0.0,
            dur: 0.7,
            wave: Wave::Saw,
            freq: Param::new(300.0 * p).set(0.0, 300.0 * p).lin(0.08, 520.0 * p).lin(0.28, 610.0 * p).lin(0.7, 430.0 * p),
            detune: 0.0,
            filters: vec![
                Filt { kind: FKind::Bandpass, freq: Param::new(700.0).lin(0.7, 500.0), q: 6.0, weight: 1.0 },
                Filt { kind: FKind::Bandpass, freq: Param::new(2300.0).lin(0.7, 900.0), q: 7.0, weight: 0.55 },
                Filt { kind: FKind::Bandpass, freq: Param::new(3100.0).lin(0.7, 2800.0), q: 9.0, weight: 0.25 },
            ],
            gain: Param::new(0.0001).exp(0.04, vol).set(0.42, vol * 0.9).exp(0.7, 0.0001),
            bus: Bus::Sfx,
        });
    }

    pub fn play(&mut self, name: &'static str, pos: Option<(f64, f64)>) {
        use FKind::*;
        use Wave::*;
        if !self.ok() {
            return;
        }
        let v = self.sv(pos, 14.0 * T);
        if v <= 0.01 {
            return;
        }
        let r = rand(0.94, 1.06);
        let t = |s: &mut Self, o: Tone| s.tone(o);
        match name {
            "step" => self.noise(0.04, 0.05 * v, Lowpass, 900.0 * r, None, 1.0, 0.0),
            "pounce" => {
                self.noise(0.28, 0.25 * v, Bandpass, 600.0, Some(3200.0), 2.0, 0.0);
                t(self, Tone { wave: Tri, f: 300.0 * r, f2: Some(900.0), dur: 0.18, vol: 0.12 * v, ..Default::default() });
            }
            "windup" => t(self, Tone { f: 500.0 * r, f2: Some(300.0), dur: 0.1, vol: 0.06 * v, ..Default::default() }),
            "land" => {
                t(self, Tone { f: 140.0, f2: Some(50.0), dur: 0.14, vol: 0.25 * v, ..Default::default() });
                self.noise(0.08, 0.08 * v, Lowpass, 500.0, None, 1.0, 0.0);
            }
            "tackle" => {
                t(self, Tone { f: 170.0, f2: Some(38.0), dur: 0.3, vol: 0.7 * v, ..Default::default() });
                self.noise(0.18, 0.35 * v, Lowpass, 1600.0, Some(200.0), 1.0, 0.0);
                t(self, Tone { wave: Square, f: 900.0 * r, f2: Some(300.0), dur: 0.08, vol: 0.06 * v, delay: 0.02, ..Default::default() });
            }
            "book" => {
                for (i, f) in [523.0, 659.0, 784.0, 1047.0].iter().enumerate() {
                    t(self, Tone { wave: Square, f: *f, dur: 0.12, vol: 0.09, delay: i as f64 * 0.07, filt: Some(Lowpass), ff: 3000.0, ..Default::default() });
                }
            }
            "ticket" => {
                t(self, Tone { f: 1568.0, dur: 0.25, vol: 0.2, ..Default::default() });
                t(self, Tone { f: 2093.0, dur: 0.35, vol: 0.18, delay: 0.08, ..Default::default() });
                self.noise(0.1, 0.08, Highpass, 3000.0, None, 1.0, 0.02);
            }
            "coin" => {
                t(self, Tone { wave: Square, f: 988.0, dur: 0.07, vol: 0.07 * v, filt: Some(Lowpass), ff: 4000.0, ..Default::default() });
                t(self, Tone { wave: Square, f: 1319.0, dur: 0.16, vol: 0.07 * v, delay: 0.06, filt: Some(Lowpass), ff: 4000.0, ..Default::default() });
            }
            "litter" => {
                t(self, Tone { wave: Tri, f: 1200.0 * r, f2: Some(1800.0), dur: 0.07, vol: 0.08 * v, ..Default::default() });
                self.noise(0.05, 0.05 * v, Highpass, 4000.0, None, 1.0, 0.0);
            }
            "wrong" => {
                t(self, Tone { wave: Square, f: 220.0, f2: Some(110.0), dur: 0.35, vol: 0.12, filt: Some(Lowpass), ff: 1200.0, ..Default::default() });
                t(self, Tone { wave: Square, f: 233.0, f2: Some(116.0), dur: 0.35, vol: 0.12, filt: Some(Lowpass), ff: 1200.0, ..Default::default() });
            }
            "alert" => {
                t(self, Tone { wave: Tri, f: 880.0, dur: 0.1, vol: 0.14, ..Default::default() });
                t(self, Tone { wave: Tri, f: 1320.0, dur: 0.16, vol: 0.14, delay: 0.09, ..Default::default() });
            }
            "report" => {
                t(self, Tone { f: 660.0, dur: 0.12, vol: 0.12, ..Default::default() });
                t(self, Tone { f: 990.0, dur: 0.12, vol: 0.12, delay: 0.12, ..Default::default() });
                t(self, Tone { f: 660.0, dur: 0.16, vol: 0.12, delay: 0.24, ..Default::default() });
            }
            "alarm" => {
                for i in 0..6 {
                    t(self, Tone { wave: Square, f: if i % 2 == 1 { 660.0 } else { 880.0 }, dur: 0.18, vol: 0.07 * v, delay: i as f64 * 0.2, filt: Some(Lowpass), ff: 2500.0, ..Default::default() });
                }
            }
            "honk" => {
                if !self.throttle("honk", 900) {
                    return;
                }
                t(self, Tone { wave: Square, f: 370.0, dur: 0.28, vol: 0.09 * v, filt: Some(Lowpass), ff: 1400.0, ..Default::default() });
                t(self, Tone { wave: Square, f: 466.0, dur: 0.28, vol: 0.09 * v, filt: Some(Lowpass), ff: 1400.0, ..Default::default() });
            }
            "spray" => {
                if !self.throttle("spray", 220) {
                    return;
                }
                self.noise(0.2, 0.06 * v, Highpass, 5000.0, None, 1.0, 0.0);
            }
            "whistle" => {
                for d in [0.0, 0.3] {
                    t(self, Tone { f: 2300.0, f2: Some(2500.0), dur: 0.22, vol: 0.13, delay: d, ..Default::default() });
                    t(self, Tone { f: 2340.0, dur: 0.22, vol: 0.06, delay: d, ..Default::default() });
                }
            }
            "smoke" => {
                self.noise(0.7, 0.3 * v, Lowpass, 1200.0, Some(200.0), 1.0, 0.0);
                t(self, Tone { f: 90.0, f2: Some(40.0), dur: 0.4, vol: 0.3 * v, ..Default::default() });
            }
            "flap" => {
                if !self.throttle("flap", 300) {
                    return;
                }
                for i in 0..5 {
                    self.noise(0.05, 0.06 * v, Bandpass, 1500.0, None, 1.0, i as f64 * 0.05);
                }
            }
            "qtick" => t(self, Tone { f: 1400.0, dur: 0.03, vol: 0.05, ..Default::default() }),
            "qhit" => {
                t(self, Tone { wave: Square, f: 660.0, f2: Some(1320.0), dur: 0.12, vol: 0.12, filt: Some(Lowpass), ff: 3000.0, ..Default::default() });
                self.noise(0.06, 0.12, Highpass, 2000.0, None, 1.0, 0.0);
            }
            "qmiss" => t(self, Tone { wave: Saw, f: 300.0, f2: Some(90.0), dur: 0.3, vol: 0.12, filt: Some(Lowpass), ff: 1500.0, ..Default::default() }),
            "ui" => t(self, Tone { f: 740.0, dur: 0.06, vol: 0.12, ..Default::default() }),
            "uiok" => {
                t(self, Tone { wave: Tri, f: 660.0, dur: 0.08, vol: 0.12, ..Default::default() });
                t(self, Tone { wave: Tri, f: 990.0, dur: 0.12, vol: 0.12, delay: 0.06, ..Default::default() });
            }
            "star" => {
                t(self, Tone { wave: Tri, f: 1046.0, dur: 0.15, vol: 0.15, ..Default::default() });
                t(self, Tone { wave: Tri, f: 1568.0, dur: 0.3, vol: 0.12, delay: 0.08, ..Default::default() });
            }
            "catnip" => {
                for (i, f) in [523.0, 659.0, 784.0, 988.0, 1175.0, 1568.0].iter().enumerate() {
                    t(self, Tone { wave: Tri, f: *f, dur: 0.12, vol: 0.09, delay: i as f64 * 0.045, ..Default::default() });
                }
            }
            "splash" => self.noise(0.5, 0.25 * v, Lowpass, 2500.0, Some(300.0), 1.0, 0.0),
            "slip" => t(self, Tone { f: 500.0, f2: Some(1500.0), dur: 0.3, vol: 0.1 * v, ..Default::default() }),
            "win" => {
                for (i, f) in [523.0, 659.0, 784.0, 1047.0, 784.0, 1047.0, 1319.0].iter().enumerate() {
                    t(self, Tone { wave: Square, f: *f, dur: 0.18, vol: 0.08, delay: i as f64 * 0.11, filt: Some(Lowpass), ff: 3500.0, ..Default::default() });
                }
            }
            "lose" => {
                for (i, f) in [392.0, 370.0, 349.0, 330.0].iter().enumerate() {
                    t(self, Tone { wave: Tri, f: *f, dur: 0.35, vol: 0.14, delay: i as f64 * 0.22, ..Default::default() });
                }
            }
            "escape" => t(self, Tone { wave: Tri, f: 600.0, f2: Some(200.0), dur: 0.4, vol: 0.12, ..Default::default() }),
            "shout" => t(self, Tone { wave: Saw, f: 240.0 * r, f2: Some(320.0), dur: 0.18, vol: 0.05 * v, filt: Some(Bandpass), ff: 1100.0, q: 3.0, ..Default::default() }),
            "purr" => {
                for i in 0..8 {
                    self.noise(0.05, 0.05, Lowpass, 300.0, None, 1.0, i as f64 * 0.06);
                }
            }
            _ => {}
        }
    }
}

/// Every sound name the JS build's Sound.play() accepts, for the manifest and tests.
pub const SFX_NAMES: [&str; 37] = [
    "step", "pounce", "windup", "land", "tackle", "book", "ticket", "coin", "litter", "wrong", "alert", "report", "alarm", "honk", "spray", "whistle", "smoke", "flap", "qtick", "qhit",
    "qmiss", "ui", "uiok", "star", "catnip", "splash", "slip", "win", "lose", "escape", "shout", "purr", "meow", "music:day", "music:night", "music:boss", "music:menu",
];

/// Render a sound offline (used by `--render-sfx` to check every effect produces audio).
pub fn render_offline(name: &str, secs: f64) -> Vec<f32> {
    let (tx, rx) = std::sync::mpsc::channel();
    let sr = 48000.0;
    let mut mixer = Mixer::new(rx, sr, true, true);
    let mut s = Sound::new(Some(tx));
    if let Some(m) = name.strip_prefix("music:") {
        s.music_start(match m {
            "night" => Mood::Night,
            "boss" => Mood::Boss,
            "menu" => Mood::Menu,
            _ => Mood::Day,
        });
        s.music_intensity(1.0);
    } else if name == "meow" {
        s.meow(1.0, 0.5, None);
    } else {
        let n: &'static str = SFX_NAMES.iter().find(|x| **x == name).copied().unwrap_or("ui");
        s.play(n, None);
    }
    s.flush();
    let mut out = vec![0f32; (sr * secs) as usize * 2];
    for chunk in out.chunks_mut(1024) {
        mixer.fill(chunk, 2);
    }
    out
}
