//! Window, input, audio device and frame loop (the BOOT section of 07_ui.js).
//!
//! Layers, back to front, each a tiny-skia canvas uploaded to an SDL texture:
//!   1. static city (drawn once per shift, moved by the camera on the GPU)
//!   2. world overlay: people, cars, cat, effects (redrawn every frame)
//!   3. night lighting at 1/3 resolution, then additive lamp glows
//!   4. HUD and menus
//!
//! Command line (for testing and tooling):
//!   --shift N         start straight into shift N (1-5), or 0 for Free Patrol
//!   --autoplay        a simple bot drives the cat (smoke test)
//!   --frames N        quit after N frames, stepping exactly 1/60 s per frame
//!   --shot FILE.png   save the last frame to a PNG before quitting
//!   --size WxH        window size in points (default 1280x720)
//!   --render-sfx DIR  write every sound effect to DIR as 16-bit WAV and exit
//!   --menu NAME       open a menu screen (select, brief, shop, help, pause) for screenshots
//!   --save-path       print where the save file lives and exit

use purrsuit::art;
use purrsuit::audio::{self, Mixer, Sound};
use purrsuit::canvas::{Canvas, Fonts};
use purrsuit::game::{Game, State};
use purrsuit::save;
use purrsuit::ui::{Request, Screen, Ui};
use purrsuit::util::*;
use purrsuit::world::Profile;
use sdl2::audio::AudioSpecDesired;
use sdl2::event::{Event, WindowEvent};
use sdl2::keyboard::Scancode;
use sdl2::mouse::MouseButton;
use sdl2::pixels::{Color, PixelFormatEnum};
use sdl2::rect::{FRect, Rect};
use sdl2::render::{BlendMode, Texture, TextureCreator, WindowCanvas};
use sdl2::video::{FullscreenType, WindowContext};
use std::rc::Rc;
use std::time::Instant;
use tiny_skia::Pixmap;

/// The HTML build capped the backing store at about 3.2 million pixels; same here.
const MAX_PX: f64 = 3.2e6;

struct Opts {
    shift: Option<Option<usize>>,
    autoplay: bool,
    frames: Option<u64>,
    shot: Option<String>,
    size: (u32, u32),
    menu: Option<String>,
    /// force the on-screen touch controls (for screenshots and tests)
    touch: bool,
}

fn parse_args() -> Opts {
    let mut o = Opts { shift: None, autoplay: false, frames: None, shot: None, size: (1280, 720), menu: None, touch: false };
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < a.len() {
        let next = |i: usize| a.get(i + 1).cloned().unwrap_or_default();
        match a[i].as_str() {
            "--shift" => {
                let n: usize = next(i).parse().unwrap_or(1);
                o.shift = Some(if n == 0 { None } else { Some((n - 1).min(4)) });
                i += 1;
            }
            "--autoplay" => o.autoplay = true,
            "--touch" => o.touch = true,
            "--menu" => {
                o.menu = Some(next(i));
                i += 1;
            }
            "--frames" => {
                o.frames = next(i).parse().ok();
                i += 1;
            }
            "--shot" => {
                o.shot = Some(next(i));
                i += 1;
            }
            "--size" => {
                let v = next(i);
                if let Some((w, h)) = v.split_once('x') {
                    o.size = (w.parse().unwrap_or(1280), h.parse().unwrap_or(720));
                }
                i += 1;
            }
            "--render-sfx" => {
                render_sfx(&next(i));
                std::process::exit(0);
            }
            "--save-path" => {
                println!("{}", save::save_path().display());
                std::process::exit(0);
            }
            "--help" | "-h" => {
                println!("purrsuit [--shift N] [--autoplay] [--frames N] [--shot FILE.png] [--size WxH] [--touch] [--render-sfx DIR] [--save-path]");
                std::process::exit(0);
            }
            other => eprintln!("ignoring unknown argument {other}"),
        }
        i += 1;
    }
    o
}

fn render_sfx(dir: &str) {
    let dir = if dir.is_empty() { "sfx" } else { dir };
    std::fs::create_dir_all(dir).expect("create output folder");
    for name in audio::SFX_NAMES {
        let secs = if name.starts_with("music:") { 8.0 } else { 2.0 };
        let buf = audio::render_offline(name, secs);
        let path = format!("{}/{}.wav", dir, name.replace(':', "-"));
        let mut out = Vec::with_capacity(44 + buf.len() * 2);
        let data_len = (buf.len() * 2) as u32;
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + data_len).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&48000u32.to_le_bytes());
        out.extend_from_slice(&(48000u32 * 4).to_le_bytes());
        out.extend_from_slice(&4u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        for s in buf {
            out.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        }
        std::fs::write(&path, out).expect("write wav");
        println!("{path}");
    }
}

/// A canvas plus the streaming texture it is uploaded to.
struct Layer {
    c: Canvas,
    tex: Option<Texture>,
    scratch: Vec<u8>,
}

impl Layer {
    fn new(fonts: &Rc<Fonts>) -> Layer {
        Layer { c: Canvas::new(1, 1, fonts.clone()), tex: None, scratch: vec![] }
    }
    fn resize(&mut self, w: u32, h: u32) {
        let (w, h) = (w.max(1), h.max(1));
        if self.c.width() != w || self.c.height() != h {
            self.c.resize(w, h);
            if let Some(t) = self.tex.take() {
                unsafe { t.destroy() };
            }
        }
    }
    /// Upload the canvas. tiny-skia stores premultiplied colour and SDL's portable
    /// blend modes expect straight alpha, so translucent pixels are un-premultiplied here.
    fn upload(&mut self, tc: &TextureCreator<WindowContext>, blend: BlendMode) {
        let (w, h) = (self.c.width(), self.c.height());
        if self.tex.is_none() {
            let mut t = tc.create_texture_streaming(PixelFormatEnum::ABGR8888, w, h).expect("texture");
            t.set_blend_mode(blend);
            self.tex = Some(t);
        }
        let src = self.c.pix.data();
        self.scratch.resize(src.len(), 0);
        for (d, s) in self.scratch.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
            let a = s[3];
            if a == 0 {
                d.copy_from_slice(&[0, 0, 0, 0]);
            } else if a == 255 {
                d.copy_from_slice(s);
            } else {
                let k = 255.0 / a as f32;
                d[0] = (s[0] as f32 * k).min(255.0) as u8;
                d[1] = (s[1] as f32 * k).min(255.0) as u8;
                d[2] = (s[2] as f32 * k).min(255.0) as u8;
                d[3] = a;
            }
        }
        self.tex.as_mut().unwrap().update(None, &self.scratch, (w * 4) as usize).expect("upload");
    }
}

/// Static city layer: rendered once per world, positioned by the camera.
struct CityLayer {
    tex: Option<Texture>,
    scale: f64,
    key: (String, i32, i32, u32),
}

fn render_city(g: &mut Game, tc: &TextureCreator<WindowContext>, fonts: &Rc<Fonts>, city: &mut CityLayer) {
    let w = &g.world;
    // Enough resolution for the closest zoom on this screen, capped to keep memory sane.
    let want = clamp(g.dpr * g.base_zoom * 1.15, 1.0, 2.0);
    let scale = (want * 4.0).ceil() / 4.0;
    let (pw, ph) = (((w.w as f64) * T * scale) as u32, ((w.h as f64) * T * scale) as u32);
    let mut c = Canvas::new(pw, ph, fonts.clone());
    c.set_transform(scale, 0.0, 0.0, scale, 0.0, 0.0);
    let t0 = Instant::now();
    art::render_world_cache(&mut c, w);
    let mut tex = tc.create_texture_static(PixelFormatEnum::ABGR8888, pw, ph).expect("city texture");
    tex.update(None, c.pix.data(), (pw * 4) as usize).expect("city upload");
    tex.set_blend_mode(BlendMode::None);
    if let Some(t) = city.tex.take() {
        unsafe { t.destroy() };
    }
    city.tex = Some(tex);
    city.scale = scale;
    g.world_dirty = false;
    eprintln!("city '{}' rendered at {}x{} in {:.0} ms", g.world.theme_name, pw, ph, t0.elapsed().as_secs_f64() * 1000.0);
}

fn glow_texture(tc: &TextureCreator<WindowContext>, fonts: &Rc<Fonts>) -> Texture {
    let mut c = Canvas::new(64, 64, fonts.clone());
    c.fill_rect_radial(0.0, 0.0, 64.0, 64.0, 32.0, 32.0, 0.0, 32.0, &[(0.0, "rgba(255,230,150,0.55)"), (1.0, "rgba(255,230,150,0)")]);
    let mut l = Layer { c, tex: None, scratch: vec![] };
    l.upload(tc, BlendMode::Add);
    l.tex.take().unwrap()
}

/// Smoke-test bot: walks the cat toward the most interesting suspect and pounces.
struct Bot {
    path: Vec<(i32, i32)>,
    repath: f64,
    target: Option<u32>,
    t: f64,
}

impl Bot {
    fn drive(&mut self, g: &mut Game, dt: f64) {
        use Scancode::{Down, LShift, Left, Return, Right, Space, Up};
        for k in [Left, Right, Up, Down, LShift, Space] {
            g.input.down.remove(&k);
        }
        self.t += dt;
        if g.state != State::Play {
            return;
        }
        let Some(cat) = &g.cat else { return };
        let (cx, cy) = (cat.x, cat.y);
        if g.qte.is_some() {
            // tap pounce in a steady rhythm; some taps land in the gold zone
            if (self.t * 7.0).fract() < dt * 7.0 {
                g.input.pressed.insert(Space);
            }
            return;
        }
        if g.quota_met {
            g.input.pressed.insert(Return);
        }
        let mut best: Option<(f64, u32, f64, f64)> = None;
        for h in &g.humans {
            // only go after people who have visibly broken a rule (or been reported)
            if !h.catchable() || !h.is_offender() || (h.flag == 0 && !h.guilty) {
                continue;
            }
            let pri = if h.flag == 2 { 0.0 } else { 300.0 };
            let d = dist(cx, cy, h.x, h.y) + pri;
            if best.map_or(true, |b| d < b.0) {
                best = Some((d, h.id, h.x, h.y));
            }
        }
        let Some((_, id, hx, hy)) = best else { return };
        self.repath -= dt;
        if self.target != Some(id) || self.repath <= 0.0 || self.path.is_empty() {
            self.target = Some(id);
            self.repath = 0.5;
            let (sx, sy) = ((cx / T).floor() as i32, (cy / T).floor() as i32);
            let (gx, gy) = ((hx / T).floor() as i32, (hy / T).floor() as i32);
            self.path = g.world.astar(sx, sy, gx, gy, Profile::Jay).unwrap_or_default();
            if !self.path.is_empty() {
                self.path.remove(0);
            }
        }
        let d = dist(cx, cy, hx, hy);
        let (tx, ty) = if d < 2.0 * T || self.path.is_empty() {
            (hx, hy)
        } else {
            let (px, py) = self.path[0];
            let (wx, wy) = ((px as f64 + 0.5) * T, (py as f64 + 0.5) * T);
            if dist(cx, cy, wx, wy) < 14.0 {
                self.path.remove(0);
            }
            (wx, wy)
        };
        let (dx, dy) = (tx - cx, ty - cy);
        if dx < -6.0 {
            g.input.down.insert(Left);
        }
        if dx > 6.0 {
            g.input.down.insert(Right);
        }
        if dy < -6.0 {
            g.input.down.insert(Up);
        }
        if dy > 6.0 {
            g.input.down.insert(Down);
        }
        if d > 4.0 * T {
            g.input.down.insert(LShift);
        }
        let target_flagged = g.humans.iter().any(|h| h.id == id && h.flag == 2);
        let crowded = g.humans.iter().any(|h| h.id != id && !h.inside && dist(cx, cy, h.x, h.y) < d + 20.0);
        if target_flagged && !crowded && d < 110.0 && d > 30.0 && (self.t * 3.0).fract() < dt * 3.0 {
            g.input.pressed.insert(Space);
        }
    }
}

fn layout(game: &mut Game, canvas: &WindowCanvas) -> f64 {
    let (ww, wh) = canvas.window().size();
    let (dw, _) = canvas.output_size().unwrap_or((ww, wh));
    let out_dpr = dw as f64 / ww.max(1) as f64;
    let dpr = out_dpr.min((MAX_PX / (ww as f64 * wh as f64).max(1.0)).sqrt());
    game.resize(ww as f64, wh as f64, dpr);
    out_dpr
}

/// SDL_TOUCH_MOUSEID: the `which` of mouse events SDL synthesizes from touches.
const TOUCH_MOUSE_ID: u32 = u32::MAX;

fn toggle_fullscreen(canvas: &mut WindowCanvas) {
    let w = canvas.window_mut();
    let fs = if w.fullscreen_state() == FullscreenType::Off { FullscreenType::Desktop } else { FullscreenType::Off };
    let _ = w.set_fullscreen(fs);
}

fn main() {
    let opts = parse_args();
    let headless = opts.frames.is_some();
    sdl2::hint::set("SDL_RENDER_SCALE_QUALITY", "1");
    let sdl = sdl2::init().expect("SDL init");
    let video = sdl.video().expect("SDL video");
    let make_window = || video.window("Purrsuit", opts.size.0, opts.size.1).position_centered().resizable().allow_highdpi().build().expect("window");
    let mut canvas: WindowCanvas = {
        let b = make_window().into_canvas().accelerated();
        let b = if headless { b } else { b.present_vsync() };
        match b.build() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("accelerated renderer unavailable ({e}), using software");
                make_window().into_canvas().software().build().expect("renderer")
            }
        }
    };
    eprintln!("renderer: {}", canvas.info().name);
    let tc = canvas.texture_creator();

    // audio
    let save = save::load();
    let (tx, rx) = std::sync::mpsc::channel();
    let audio_sub = sdl.audio().ok();
    let device = audio_sub.as_ref().and_then(|a| {
        let want = AudioSpecDesired { freq: Some(48000), channels: Some(2), samples: Some(512) };
        let (snd, mus) = (save.sound, save.music);
        a.open_playback(None, &want, |spec| Mixer::new(rx, spec.freq as f64, snd, mus)).map_err(|e| eprintln!("no audio: {e}")).ok()
    });
    if let Some(d) = &device {
        d.resume();
    }
    let mut sound = Sound::new(Some(tx));
    sound.set_enabled(save.sound);
    sound.set_music(save.music);

    let gcs = sdl.game_controller().ok();
    let mut pads = vec![];
    let fonts = Fonts::load();
    let mut game = Game::new(sound, save);
    // PURR_NO_SPRITE_CACHE=1 draws every sprite from scratch each frame, for comparisons
    game.sprites.enabled = std::env::var_os("PURR_NO_SPRITE_CACHE").is_none();
    let mut ui = Ui::default();
    let mut overlay = Layer::new(&fonts);
    let mut light = Layer::new(&fonts);
    let mut hud = Layer::new(&fonts);
    let mut city = CityLayer { tex: None, scale: 1.0, key: (String::new(), 0, 0, 0) };
    let glow = glow_texture(&tc, &fonts);
    let mut bot = Bot { path: vec![], repath: 0.0, target: None, t: 0.0 };

    let mut out_dpr = layout(&mut game, &canvas);
    game.enter_title();
    if let Some(s) = opts.shift {
        ui.hide();
        game.start_shift(s);
    }
    match opts.menu.as_deref() {
        Some("select") => ui.show(Screen::Select),
        Some("brief") => ui.show(Screen::Brief(Some(opts.shift.flatten().unwrap_or(0)))),
        Some("shop") => ui.show(Screen::Shop),
        Some("help") => ui.show(Screen::Help),
        Some("pause") => game.pause(),
        _ => {}
    }
    let mut events = sdl.event_pump().expect("events");
    let mut last = Instant::now();
    let mut frame: u64 = 0;
    let mut fps_t = 0.0;
    let mut fps_n = 0;
    let mut stat = (0.0f64, 0.0f64, 0.0f64);
    'main: loop {
        for e in events.poll_iter() {
            match e {
                Event::Quit { .. } => break 'main,
                Event::KeyDown { scancode: Some(s), repeat, .. } => {
                    if s == Scancode::F11 || (s == Scancode::Return && game.input.down.contains(&Scancode::LAlt)) {
                        toggle_fullscreen(&mut canvas);
                        continue;
                    }
                    if !repeat {
                        game.input.key_down(s);
                    }
                    if game.controls_mode() != "touch" {
                        game.input.using_touch = false;
                    }
                }
                Event::KeyUp { scancode: Some(s), .. } => game.input.key_up(s),
                Event::ControllerDeviceAdded { which, .. } => {
                    if let Some(g) = &gcs {
                        if let Ok(p) = g.open(which) {
                            eprintln!("gamepad: {}", p.name());
                            pads.push(p);
                        }
                    }
                }
                Event::ControllerAxisMotion { axis, value, .. } => game.input.pad_axis(axis, value),
                Event::ControllerButtonDown { button, .. } => game.input.pad_button(button, true),
                Event::ControllerButtonUp { button, .. } => game.input.pad_button(button, false),
                Event::MouseMotion { x, y, .. } => game.input.mouse = (x as f64, y as f64),
                Event::MouseButtonDown { mouse_btn: MouseButton::Left, x, y, which, .. } => {
                    let p = (x as f64, y as f64);
                    game.input.mouse = p;
                    game.input.mouse_click = Some(p);
                    // a click SDL made from a touch: the finger handler already covers play
                    let from_touch = which == TOUCH_MOUSE_ID;
                    if from_touch && game.input.using_touch && game.state == State::Play {
                        continue;
                    }
                    if let Some((bx, by, bw, bh)) = game.clock_btn() {
                        if p.0 > bx && p.0 < bx + bw && p.1 > by && p.1 < by + bh && game.ending <= 0.0 {
                            game.end_shift(true, None);
                        }
                    }
                }
                Event::FingerDown { finger_id, x, y, .. } => {
                    if game.controls_mode() != "keys" {
                        game.input.using_touch = true;
                    }
                    if game.input.using_touch && game.state == State::Play && game.ending <= 0.0 {
                        let (vw, vh) = (game.vw, game.vh);
                        let qte = game.qte.is_some();
                        let clock = if game.quota_met { game.clock_btn() } else { None };
                        game.input.touch.down(finger_id, x as f64 * vw, y as f64 * vh, vw, vh, qte, clock);
                    }
                }
                Event::FingerMotion { finger_id, x, y, .. } => {
                    let (vw, vh) = (game.vw, game.vh);
                    game.input.touch.moved(finger_id, x as f64 * vw, y as f64 * vh);
                }
                Event::FingerUp { finger_id, .. } => game.input.touch.up(finger_id),
                Event::Window { win_event, .. } => match win_event {
                    WindowEvent::FocusLost => {
                        game.input.blur();
                        if !headless {
                            game.pause();
                        }
                    }
                    WindowEvent::SizeChanged(..) | WindowEvent::Resized(..) => out_dpr = layout(&mut game, &canvas),
                    _ => {}
                },
                _ => {}
            }
        }
        let now = Instant::now();
        let dt = if headless { 1.0 / 60.0 } else { (now - last).as_secs_f64().min(0.05) };
        last = now;

        // ---- update
        let t0 = Instant::now();
        if opts.autoplay {
            bot.drive(&mut game, dt);
        }
        match ui.update(&mut game, dt) {
            Request::None => {}
            Request::Exit => break 'main,
            Request::SetClipboard(s) => {
                let _ = video.clipboard().set_clipboard_text(&s);
            }
            Request::ToggleFullscreen => toggle_fullscreen(&mut canvas),
            Request::OpenUrl(url) => {
                if let Err(e) = sdl2::url::open_url(url) {
                    eprintln!("could not open {url}: {e}");
                }
            }
            Request::ReadClipboard => {
                let text = video.clipboard().clipboard_text().unwrap_or_default();
                ui.load_code(&mut game, &text);
            }
        }
        match game.controls_mode() {
            "touch" => game.input.using_touch = true,
            "keys" => game.input.using_touch = false,
            _ => {}
        }
        if opts.touch {
            game.input.using_touch = true;
        }
        if game.state != State::Play {
            game.input.touch.release_all();
        }
        game.fullscreen = canvas.window().fullscreen_state() != FullscreenType::Off;
        game.update(dt);
        game.sound.flush();
        let t_upd = t0.elapsed().as_secs_f64();

        // ---- render
        let t1 = Instant::now();
        let key = (game.world.theme_name.clone(), game.world.w, game.world.h, (game.dpr * game.base_zoom * 100.0) as u32);
        if game.world_dirty || city.tex.is_none() || key != city.key {
            render_city(&mut game, &tc, &fonts, &mut city);
            city.key = key;
        }
        let (vw, vh, dpr) = (game.vw, game.vh, game.dpr);
        let (cw, ch) = ((vw * dpr).round() as u32, (vh * dpr).round() as u32);
        let (ox, oy, z) = game.view();
        overlay.resize(cw, ch);
        game.render_world_overlay(&mut overlay.c);
        let glows = if game.night && game.cat.is_some() {
            light.resize((cw / 3).max(1), (ch / 3).max(1));
            Some(game.render_lighting(&mut light.c))
        } else {
            None
        };
        hud.resize(cw, ch);
        hud.c.clear();
        hud.c.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        hud.c.global_alpha(1.0);
        match game.def.tod {
            "morning" => {
                hud.c.fill_style("rgba(255,214,170,0.08)");
                hud.c.fill_rect(0.0, 0.0, vw, vh);
            }
            "afternoon" => {
                hud.c.fill_style("rgba(255,160,70,0.1)");
                hud.c.fill_rect(0.0, 0.0, vw, vh);
            }
            _ => {}
        }
        if game.eyes_on {
            hud.c.fill_rect_radial(0.0, 0.0, vw, vh, vw / 2.0, vh / 2.0, vw.min(vh) * 0.25, vw.max(vh) * 0.7, &[(0.0, "rgba(40,10,90,0.05)"), (1.0, "rgba(40,10,90,0.55)")]);
        }
        if matches!(game.state, State::Play | State::Paused | State::Results) {
            game.draw_hud(&mut hud.c);
        }
        ui.draw(&mut hud.c, &game);
        let t_draw = t1.elapsed().as_secs_f64();

        let t2 = Instant::now();
        overlay.upload(&tc, BlendMode::Blend);
        hud.upload(&tc, BlendMode::Blend);
        if glows.is_some() {
            light.upload(&tc, BlendMode::Blend);
        }
        let (ow, oh) = canvas.output_size().unwrap_or((cw, ch));
        canvas.set_draw_color(Color::RGB(0x2b, 0x4a, 0x2f));
        canvas.clear();
        if let Some(t) = &city.tex {
            let k = out_dpr;
            let s = city.scale;
            let ww = game.world.w as f64 * T;
            let wh = game.world.h as f64 * T;
            // only the visible part of the city, to keep big textures cheap
            let x0 = ((-ox) / z).max(0.0);
            let y0 = ((-oy) / z).max(0.0);
            let x1 = ((vw - ox) / z).min(ww);
            let y1 = ((vh - oy) / z).min(wh);
            if x1 > x0 && y1 > y0 {
                let src = Rect::new((x0 * s).floor() as i32, (y0 * s).floor() as i32, ((x1 - x0) * s).ceil().max(1.0) as u32, ((y1 - y0) * s).ceil().max(1.0) as u32);
                let sx0 = src.x() as f64 / s;
                let sy0 = src.y() as f64 / s;
                let dst = FRect::new(((ox + sx0 * z) * k) as f32, ((oy + sy0 * z) * k) as f32, (src.width() as f64 / s * z * k) as f32, (src.height() as f64 / s * z * k) as f32);
                let _ = canvas.copy_f(t, src, dst);
            }
        }
        let full = Rect::new(0, 0, ow, oh);
        let _ = canvas.copy(overlay.tex.as_ref().unwrap(), None, full);
        if let Some(gl) = glows {
            let _ = canvas.copy(light.tex.as_ref().unwrap(), None, full);
            let k = out_dpr / dpr;
            for (x, y, s) in gl {
                let _ = canvas.copy_f(&glow, None, FRect::new((x * k) as f32, (y * k) as f32, (s * k) as f32, (s * k) as f32));
            }
        }
        let _ = canvas.copy(hud.tex.as_ref().unwrap(), None, full);
        let t_gpu = t2.elapsed().as_secs_f64();

        frame += 1;
        let last_frame = opts.frames.is_some_and(|n| frame >= n);
        if last_frame {
            if let Some(path) = &opts.shot {
                match canvas.read_pixels(None, PixelFormatEnum::ABGR8888) {
                    Ok(px) => {
                        let mut pm = Pixmap::new(ow, oh).unwrap();
                        pm.data_mut().copy_from_slice(&px[..(ow * oh * 4) as usize]);
                        for p in pm.data_mut().chunks_exact_mut(4) {
                            p[3] = 255;
                        }
                        pm.save_png(path).expect("write screenshot");
                        if std::env::var_os("PURR_DUMP_LAYERS").is_some() {
                            let _ = light.c.pix.save_png(format!("{path}.light.png"));
                            let _ = overlay.c.pix.save_png(format!("{path}.overlay.png"));
                        }
                        eprintln!("screenshot: {path}");
                    }
                    Err(e) => eprintln!("screenshot failed: {e}"),
                }
            }
        }
        canvas.present();
        game.input.end_frame();

        stat.0 += t_upd;
        stat.1 += t_draw;
        stat.2 += t_gpu;
        fps_t += dt;
        fps_n += 1;
        if fps_t >= 5.0 {
            let n = fps_n as f64;
            eprintln!(
                "{:?} {:.0} fps | update {:.1} ms, draw {:.1} ms, upload+blit {:.1} ms | sprites {} cached, {:.0}% reused | score {} caught {} trust {:.0}",
                game.state,
                n / fps_t,
                stat.0 / n * 1000.0,
                stat.1 / n * 1000.0,
                stat.2 / n * 1000.0,
                game.sprites.len(),
                game.sprites.hits as f64 * 100.0 / (game.sprites.hits + game.sprites.misses).max(1) as f64,
                game.score,
                game.caught,
                game.trust
            );
            fps_t = 0.0;
            fps_n = 0;
            game.sprites.hits = 0;
            game.sprites.misses = 0;
            stat = (0.0, 0.0, 0.0);
        }
        if last_frame {
            break;
        }
    }
    game.persist();
    drop(device);
}
