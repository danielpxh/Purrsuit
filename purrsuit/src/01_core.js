"use strict";
/* ============ CORE UTILITIES ============ */
const T = 48;
const TAU = Math.PI * 2;
const clamp = (v, a, b) => (v < a ? a : v > b ? b : v);
const lerp = (a, b, t) => a + (b - a) * t;
const rand = (a = 1, b) => (b === undefined ? Math.random() * a : a + Math.random() * (b - a));
const randi = (a, b) => Math.floor(a + Math.random() * (b - a + 1));
const pick = (a) => a[Math.floor(Math.random() * a.length)];
const dist = (a, b) => Math.hypot(a.x - b.x, a.y - b.y);
const dist2 = (ax, ay, bx, by) => (ax - bx) * (ax - bx) + (ay - by) * (ay - by);
const angDiff = (a, b) => {
  let d = (b - a) % TAU;
  if (d > Math.PI) d -= TAU;
  if (d < -Math.PI) d += TAU;
  return d;
};
const approach = (v, t, s) => (v < t ? Math.min(v + s, t) : Math.max(v - s, t));
const easeOutCubic = (t) => 1 - Math.pow(1 - t, 3);
const easeOutBack = (t) => {
  const c1 = 1.70158,
    c3 = c1 + 1;
  return 1 + c3 * Math.pow(t - 1, 3) + c1 * Math.pow(t - 1, 2);
};
const easeInOut = (t) => (t < 0.5 ? 2 * t * t : 1 - Math.pow(-2 * t + 2, 2) / 2);
function mulberry32(a) {
  return function () {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
function shuffle(arr, r = Math.random) {
  for (let i = arr.length - 1; i > 0; i--) {
    const j = Math.floor(r() * (i + 1));
    [arr[i], arr[j]] = [arr[j], arr[i]];
  }
  return arr;
}
function faceFromAngle(a) {
  const c = Math.cos(a),
    s = Math.sin(a);
  if (Math.abs(c) > Math.abs(s) * 0.9) return c > 0 ? "right" : "left";
  return s > 0 ? "down" : "up";
}
function shade(hex, amt) {
  let c = hex.replace("#", "");
  if (c.length === 3)
    c = c
      .split("")
      .map((x) => x + x)
      .join("");
  let r = parseInt(c.slice(0, 2), 16),
    g = parseInt(c.slice(2, 4), 16),
    b = parseInt(c.slice(4, 6), 16);
  if (amt < 0) {
    r *= 1 + amt;
    g *= 1 + amt;
    b *= 1 + amt;
  } else {
    r += (255 - r) * amt;
    g += (255 - g) * amt;
    b += (255 - b) * amt;
  }
  return (
    "#" +
    [r, g, b]
      .map((v) =>
        Math.round(clamp(v, 0, 255))
          .toString(16)
          .padStart(2, "0"),
      )
      .join("")
  );
}
const INK = "#1d1b2e";

/* ============ INPUT ============ */
const Input = {
  down: Object.create(null),
  pressed: Object.create(null),
  touch: { jx: 0, jy: 0, btn: Object.create(null), tap: Object.create(null) },
  pad: { x: 0, y: 0, btn: [], prev: [] },
  usingTouch: false,
  // Settings > Controls: 'auto' shows the touch controls after a touch and hides them after
  // a key press; 'touch' and 'keys' fix the choice. Stored as save.controls (left out for
  // auto), the same key the desktop build uses.
  mode: "auto",
  lastTouch: false,
  setMode(m) {
    this.mode = ["touch", "keys"].includes(m) ? m : "auto";
    this.refreshMode();
  },
  noteTouch() {
    this.lastTouch = true;
    this.refreshMode();
  },
  noteKeys() {
    this.lastTouch = false;
    this.refreshMode();
  },
  refreshMode() {
    const on = this.mode === "touch" || (this.mode === "auto" && this.lastTouch);
    if (!on) {
      this.touch.jx = this.touch.jy = 0;
      this.touch.btn = Object.create(null);
    }
    this.usingTouch = on;
    if (typeof document !== "undefined" && document.body) document.body.classList.toggle("touch", on);
  },
  init() {
    // Phones and tablets: a coarse primary pointer (finger) means touch from the start, so
    // Auto shows the touch layout before the first tap. Touch-screen laptops have a fine
    // primary pointer and still wait for a touch.
    try {
      if (
        matchMedia("(pointer: coarse)").matches ||
        (navigator.maxTouchPoints > 0 && !matchMedia("(hover: hover)").matches)
      )
        this.lastTouch = true;
    } catch (e) {}
    // a finger on any pointer-events browser, as a backup to touchstart
    addEventListener(
      "pointerdown",
      (e) => {
        if (e.pointerType === "touch" && !this.usingTouch && this.mode === "auto") this.noteTouch();
      },
      true,
    );
    addEventListener("keydown", (e) => {
      if (["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Space"].includes(e.code)) e.preventDefault();
      if (!this.down[e.code]) this.pressed[e.code] = true;
      this.down[e.code] = true;
      if (this.usingTouch) this.noteKeys();
      Sound.unlock();
    });
    addEventListener("keyup", (e) => {
      this.down[e.code] = false;
    });
    addEventListener("blur", () => {
      this.down = Object.create(null);
      this.touch.btn = Object.create(null);
    });
    addEventListener("pointerdown", () => Sound.unlock(), true);
  },
  key(...codes) {
    return codes.some((c) => this.down[c]);
  },
  hit(...codes) {
    return codes.some((c) => this.pressed[c]);
  },
  pollPad() {
    const pads = navigator.getGamepads ? navigator.getGamepads() : [];
    const p = pads && [...pads].find((x) => x);
    this.pad.prev = this.pad.btn;
    if (!p) {
      this.pad.x = this.pad.y = 0;
      this.pad.btn = [];
      return;
    }
    const dz = (v) => (Math.abs(v) < 0.2 ? 0 : v);
    this.pad.x = dz(p.axes[0] || 0);
    this.pad.y = dz(p.axes[1] || 0);
    this.pad.btn = p.buttons.map((b) => b.pressed);
  },
  padHit(i) {
    return this.pad.btn[i] && !this.pad.prev[i];
  },
  axis() {
    let x = 0,
      y = 0;
    if (this.key("KeyA", "ArrowLeft")) x -= 1;
    if (this.key("KeyD", "ArrowRight")) x += 1;
    if (this.key("KeyW", "ArrowUp")) y -= 1;
    if (this.key("KeyS", "ArrowDown")) y += 1;
    x += this.touch.jx + this.pad.x;
    y += this.touch.jy + this.pad.y;
    if (this.pad.btn[14]) x -= 1;
    if (this.pad.btn[15]) x += 1;
    if (this.pad.btn[12]) y -= 1;
    if (this.pad.btn[13]) y += 1;
    const m = Math.hypot(x, y);
    if (m > 1) {
      x /= m;
      y /= m;
    }
    return { x, y, m: Math.min(1, m) };
  },
  act(name) {
    // held
    switch (name) {
      case "sprint":
        return (
          this.key("ShiftLeft", "ShiftRight", "KeyL") ||
          this.touch.btn.sprint ||
          this.pad.btn[5] ||
          this.pad.btn[7]
        );
      case "sneak":
        return (
          this.key("ControlLeft", "ControlRight", "KeyC") ||
          this.touch.btn.sneak ||
          this.pad.btn[4] ||
          this.pad.btn[6]
        );
      case "eyes":
        return this.key("KeyQ") || this.touch.btn.eyes || this.pad.btn[3];
    }
    return false;
  },
  tap(name) {
    // pressed this frame
    switch (name) {
      case "pounce":
        return this.hit("Space", "KeyJ", "KeyK") || this.touch.tap.pounce || this.padHit(0);
      case "meow":
        return this.hit("KeyE") || this.touch.tap.meow || this.padHit(2);
      case "pause":
        return this.hit("Escape", "KeyP") || this.touch.tap.pause || this.padHit(9);
      case "confirm":
        return this.hit("Enter") || this.padHit(9);
      case "clockout":
        return this.hit("Enter") || this.touch.tap.clockout;
    }
    return false;
  },
  endFrame() {
    this.pressed = Object.create(null);
    this.touch.tap = Object.create(null);
  },
};

/* ============ AUDIO (all synthesized) ============ */
const Sound = {
  ctx: null,
  master: null,
  sfx: null,
  mus: null,
  noiseBuf: null,
  enabled: true,
  musicEnabled: true,
  listener: { x: 0, y: 0 },
  last: {},
  unlock() {
    if (!this.ctx) {
      const AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return;
      try {
        this.ctx = new AC();
      } catch (e) {
        return;
      }
      const c = this.ctx;
      const comp = c.createDynamicsCompressor();
      comp.threshold.value = -14;
      comp.ratio.value = 4;
      this.master = c.createGain();
      this.master.gain.value = this.enabled ? 0.8 : 0;
      this.sfx = c.createGain();
      this.sfx.gain.value = 0.9;
      this.mus = c.createGain();
      this.mus.gain.value = this.musicEnabled ? 0.32 : 0;
      this.sfx.connect(this.master);
      this.mus.connect(this.master);
      this.master.connect(comp);
      comp.connect(c.destination);
      const len = c.sampleRate;
      this.noiseBuf = c.createBuffer(1, len, c.sampleRate);
      const d = this.noiseBuf.getChannelData(0);
      for (let i = 0; i < len; i++) d[i] = Math.random() * 2 - 1;
      Music.setup();
    }
    if (this.ctx.state === "suspended") this.ctx.resume().catch(() => {});
  },
  setEnabled(on) {
    this.enabled = on;
    if (this.master) this.master.gain.setTargetAtTime(on ? 0.8 : 0, this.ctx.currentTime, 0.05);
  },
  setMusic(on) {
    this.musicEnabled = on;
    if (this.mus) this.mus.gain.setTargetAtTime(on ? 0.32 : 0, this.ctx.currentTime, 0.1);
  },
  ok() {
    return this.ctx && this.ctx.state === "running" && this.enabled;
  },
  // spatial volume
  sv(x, y, range = 14 * T) {
    if (x === undefined) return 1;
    const d = Math.hypot(x - this.listener.x, y - this.listener.y);
    return clamp(1 - d / range, 0, 1);
  },
  throttle(key, ms) {
    const n = performance.now();
    if (this.last[key] && n - this.last[key] < ms) return false;
    this.last[key] = n;
    return true;
  },
  tone({
    type = "sine",
    f = 440,
    f2,
    dur = 0.2,
    vol = 0.3,
    at = 0.005,
    delay = 0,
    bus,
    q,
    filt,
    ff,
    ff2,
    detune = 0,
  }) {
    if (!this.ok()) return;
    const c = this.ctx,
      t = c.currentTime + delay;
    const o = c.createOscillator();
    o.type = type;
    o.frequency.setValueAtTime(f, t);
    o.detune.value = detune;
    if (f2) o.frequency.exponentialRampToValueAtTime(Math.max(20, f2), t + dur);
    const g = c.createGain();
    g.gain.setValueAtTime(0.0001, t);
    g.gain.exponentialRampToValueAtTime(Math.max(0.0002, vol), t + at);
    g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    let node = o;
    if (filt) {
      const fl = c.createBiquadFilter();
      fl.type = filt;
      fl.frequency.setValueAtTime(ff || 1000, t);
      if (ff2) fl.frequency.exponentialRampToValueAtTime(ff2, t + dur);
      if (q) fl.Q.value = q;
      node.connect(fl);
      node = fl;
    }
    node.connect(g);
    g.connect(bus || this.sfx);
    o.start(t);
    o.stop(t + dur + 0.05);
  },
  noise({ dur = 0.2, vol = 0.3, filt = "bandpass", f = 1000, f2, q = 1, at = 0.005, delay = 0, bus }) {
    if (!this.ok()) return;
    const c = this.ctx,
      t = c.currentTime + delay;
    const s = c.createBufferSource();
    s.buffer = this.noiseBuf;
    s.loop = true;
    const fl = c.createBiquadFilter();
    fl.type = filt;
    fl.frequency.setValueAtTime(f, t);
    if (f2) fl.frequency.exponentialRampToValueAtTime(f2, t + dur);
    fl.Q.value = q;
    const g = c.createGain();
    g.gain.setValueAtTime(0.0001, t);
    g.gain.exponentialRampToValueAtTime(Math.max(0.0002, vol), t + at);
    g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    s.connect(fl);
    fl.connect(g);
    g.connect(bus || this.sfx);
    s.start(t, Math.random() * 0.5);
    s.stop(t + dur + 0.05);
  },
  // A cat "meow": a soft nasal "m" hum that opens into a long "eh-ow" vowel.
  // The pitch rises, dips and falls, with a little vibrato, and three formant
  // filters move like a real mouth shaping the vowel.
  meow(p = 1, vol = 0.35, x, y) {
    if (!this.ok()) return;
    vol *= this.sv(x, y);
    if (vol < 0.01) return;
    const c = this.ctx,
      t = c.currentTime,
      dur = 0.7;
    p *= rand(0.94, 1.06);
    const out = c.createGain();
    out.gain.setValueAtTime(0.0001, t);
    out.gain.exponentialRampToValueAtTime(vol, t + 0.04);
    out.gain.setValueAtTime(vol * 0.9, t + 0.42);
    out.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    const tone = c.createBiquadFilter();
    tone.type = "lowpass";
    tone.frequency.value = 3800;
    tone.Q.value = 0.7;
    tone.connect(out);
    out.connect(this.sfx);
    // Voice: a sawtooth with a bent pitch curve and vibrato.
    const o = c.createOscillator();
    o.type = "sawtooth";
    o.frequency.setValueAtTime(300 * p, t);
    o.frequency.linearRampToValueAtTime(520 * p, t + 0.08); // "m" opens to "e"
    o.frequency.linearRampToValueAtTime(610 * p, t + 0.28); // peak of the meow
    o.frequency.linearRampToValueAtTime(430 * p, t + dur); // falls away into "ow"
    const lfo = c.createOscillator();
    lfo.frequency.value = 5.5;
    const lfoGain = c.createGain();
    lfoGain.gain.value = 9 * p;
    lfo.connect(lfoGain);
    lfoGain.connect(o.frequency);
    const vGain = c.createGain();
    vGain.gain.value = 0.9;
    o.connect(vGain);
    vGain.connect(tone);
    // Three formants (the resonances that make it sound like a vowel, not a buzz).
    const formant = (f0, f1, q, level) => {
      const b = c.createBiquadFilter();
      b.type = "bandpass";
      b.Q.value = q;
      b.frequency.setValueAtTime(f0, t);
      b.frequency.linearRampToValueAtTime(f1, t + dur);
      const g = c.createGain();
      g.gain.value = level;
      vGain.connect(b);
      b.connect(g);
      g.connect(out);
    };
    formant(700, 500, 6, 1.0); // first formant: opens, then closes toward "ow"
    formant(2300, 900, 7, 0.55); // second formant: the bright "e" falls to "ow"
    formant(3100, 2800, 9, 0.25); // third formant: a little sparkle
    // Soft breath under the start, so the first sound isn't too clean.
    const br = c.createBufferSource();
    const buf = c.createBuffer(1, c.sampleRate * 0.2, c.sampleRate);
    const d = buf.getChannelData(0);
    for (let i = 0; i < d.length; i++) d[i] = (Math.random() * 2 - 1) * (1 - i / d.length);
    br.buffer = buf;
    const bg = c.createGain();
    bg.gain.value = 0.08;
    br.connect(bg);
    bg.connect(out);
    o.start(t);
    lfo.start(t);
    br.start(t);
    o.stop(t + dur + 0.05);
    lfo.stop(t + dur + 0.05);
  },
  play(name, x, y) {
    if (!this.ok()) return;
    const v = this.sv(x, y);
    if (v <= 0.01) return;
    const R = rand(0.94, 1.06);
    switch (name) {
      case "step":
        this.noise({ dur: 0.04, vol: 0.05 * v, filt: "lowpass", f: 900 * R });
        break;
      case "pounce":
        this.noise({ dur: 0.28, vol: 0.25 * v, filt: "bandpass", f: 600, f2: 3200, q: 2 });
        this.tone({ type: "triangle", f: 300 * R, f2: 900, dur: 0.18, vol: 0.12 * v });
        break;
      case "windup":
        this.tone({ type: "sine", f: 500 * R, f2: 300, dur: 0.1, vol: 0.06 * v });
        break;
      case "land":
        this.tone({ type: "sine", f: 140, f2: 50, dur: 0.14, vol: 0.25 * v });
        this.noise({ dur: 0.08, vol: 0.08 * v, filt: "lowpass", f: 500 });
        break;
      case "tackle":
        this.tone({ type: "sine", f: 170, f2: 38, dur: 0.3, vol: 0.7 * v });
        this.noise({ dur: 0.18, vol: 0.35 * v, filt: "lowpass", f: 1600, f2: 200 });
        this.tone({ type: "square", f: 900 * R, f2: 300, dur: 0.08, vol: 0.06 * v, delay: 0.02 });
        break;
      case "book":
        [523, 659, 784, 1047].forEach((f, i) =>
          this.tone({ type: "square", f, dur: 0.12, vol: 0.09, delay: i * 0.07, filt: "lowpass", ff: 3000 }),
        );
        break;
      case "ticket":
        this.tone({ type: "sine", f: 1568, dur: 0.25, vol: 0.2 });
        this.tone({ type: "sine", f: 2093, dur: 0.35, vol: 0.18, delay: 0.08 });
        this.noise({ dur: 0.1, vol: 0.08, filt: "highpass", f: 3000, delay: 0.02 });
        break;
      case "coin":
        this.tone({ type: "square", f: 988, dur: 0.07, vol: 0.07 * v, filt: "lowpass", ff: 4000 });
        this.tone({
          type: "square",
          f: 1319,
          dur: 0.16,
          vol: 0.07 * v,
          delay: 0.06,
          filt: "lowpass",
          ff: 4000,
        });
        break;
      case "litter":
        this.tone({ type: "triangle", f: 1200 * R, f2: 1800, dur: 0.07, vol: 0.08 * v });
        this.noise({ dur: 0.05, vol: 0.05 * v, filt: "highpass", f: 4000 });
        break;
      case "wrong":
        this.tone({ type: "square", f: 220, f2: 110, dur: 0.35, vol: 0.12, filt: "lowpass", ff: 1200 });
        this.tone({ type: "square", f: 233, f2: 116, dur: 0.35, vol: 0.12, filt: "lowpass", ff: 1200 });
        break;
      case "alert":
        this.tone({ type: "triangle", f: 880, dur: 0.1, vol: 0.14 });
        this.tone({ type: "triangle", f: 1320, dur: 0.16, vol: 0.14, delay: 0.09 });
        break;
      case "report":
        this.tone({ type: "sine", f: 660, dur: 0.12, vol: 0.12 });
        this.tone({ type: "sine", f: 990, dur: 0.12, vol: 0.12, delay: 0.12 });
        this.tone({ type: "sine", f: 660, dur: 0.16, vol: 0.12, delay: 0.24 });
        break;
      case "alarm":
        for (let i = 0; i < 6; i++)
          this.tone({
            type: "square",
            f: i % 2 ? 660 : 880,
            dur: 0.18,
            vol: 0.07 * v,
            delay: i * 0.2,
            filt: "lowpass",
            ff: 2500,
          });
        break;
      case "honk":
        if (!this.throttle("honk", 900)) return;
        this.tone({ type: "square", f: 370, dur: 0.28, vol: 0.09 * v, filt: "lowpass", ff: 1400 });
        this.tone({ type: "square", f: 466, dur: 0.28, vol: 0.09 * v, filt: "lowpass", ff: 1400 });
        break;
      case "spray":
        if (!this.throttle("spray", 220)) return;
        this.noise({ dur: 0.2, vol: 0.06 * v, filt: "highpass", f: 5000 });
        break;
      case "whistle":
        [0, 0.3].forEach((d) => {
          this.tone({ type: "sine", f: 2300, f2: 2500, dur: 0.22, vol: 0.13, delay: d });
          this.tone({ type: "sine", f: 2340, dur: 0.22, vol: 0.06, delay: d });
        });
        break;
      case "smoke":
        this.noise({ dur: 0.7, vol: 0.3 * v, filt: "lowpass", f: 1200, f2: 200 });
        this.tone({ type: "sine", f: 90, f2: 40, dur: 0.4, vol: 0.3 * v });
        break;
      case "flap":
        if (!this.throttle("flap", 300)) return;
        for (let i = 0; i < 5; i++)
          this.noise({ dur: 0.05, vol: 0.06 * v, filt: "bandpass", f: 1500, q: 1, delay: i * 0.05 });
        break;
      case "qtick":
        this.tone({ type: "sine", f: 1400, dur: 0.03, vol: 0.05 });
        break;
      case "qhit":
        this.tone({ type: "square", f: 660, f2: 1320, dur: 0.12, vol: 0.12, filt: "lowpass", ff: 3000 });
        this.noise({ dur: 0.06, vol: 0.12, filt: "highpass", f: 2000 });
        break;
      case "qmiss":
        this.tone({ type: "sawtooth", f: 300, f2: 90, dur: 0.3, vol: 0.12, filt: "lowpass", ff: 1500 });
        break;
      case "ui":
        this.tone({ type: "sine", f: 740, dur: 0.06, vol: 0.12 });
        break;
      case "uiok":
        this.tone({ type: "triangle", f: 660, dur: 0.08, vol: 0.12 });
        this.tone({ type: "triangle", f: 990, dur: 0.12, vol: 0.12, delay: 0.06 });
        break;
      case "star":
        this.tone({ type: "triangle", f: 1046, dur: 0.15, vol: 0.15 });
        this.tone({ type: "triangle", f: 1568, dur: 0.3, vol: 0.12, delay: 0.08 });
        break;
      case "catnip":
        [523, 659, 784, 988, 1175, 1568].forEach((f, i) =>
          this.tone({ type: "triangle", f, dur: 0.12, vol: 0.09, delay: i * 0.045 }),
        );
        break;
      case "splash":
        this.noise({ dur: 0.5, vol: 0.25 * v, filt: "lowpass", f: 2500, f2: 300 });
        break;
      case "slip":
        this.tone({ type: "sine", f: 500, f2: 1500, dur: 0.3, vol: 0.1 * v });
        break;
      case "win":
        [523, 659, 784, 1047, 784, 1047, 1319].forEach((f, i) =>
          this.tone({ type: "square", f, dur: 0.18, vol: 0.08, delay: i * 0.11, filt: "lowpass", ff: 3500 }),
        );
        break;
      case "lose":
        [392, 370, 349, 330].forEach((f, i) =>
          this.tone({ type: "triangle", f, dur: 0.35, vol: 0.14, delay: i * 0.22 }),
        );
        break;
      case "escape":
        this.tone({ type: "triangle", f: 600, f2: 200, dur: 0.4, vol: 0.12 });
        break;
      case "shout":
        this.tone({
          type: "sawtooth",
          f: 240 * R,
          f2: 320,
          dur: 0.18,
          vol: 0.05 * v,
          filt: "bandpass",
          ff: 1100,
          q: 3,
        });
        break;
      case "purr":
        for (let i = 0; i < 8; i++)
          this.noise({ dur: 0.05, vol: 0.05, filt: "lowpass", f: 300, delay: i * 0.06 });
        break;
    }
  },
};

/* ============ MUSIC (procedural jazzy cop-show loop with dynamic layers) ============ */
const Music = {
  on: false,
  step: 0,
  next: 0,
  bpm: 108,
  base: null,
  chase: null,
  intensity: 0,
  target: 0,
  mood: "day",
  timer: null,
  lead: [],
  setup() {
    const c = Sound.ctx;
    this.base = c.createGain();
    this.base.gain.value = 1;
    this.base.connect(Sound.mus);
    this.chase = c.createGain();
    this.chase.gain.value = 0;
    this.chase.connect(Sound.mus);
    this.lp = c.createBiquadFilter();
    this.lp.type = "lowpass";
    this.lp.frequency.value = 2400;
    this.lp.connect(this.base);
    const r = mulberry32(77);
    const scale = [62, 65, 67, 69, 72, 74, 77];
    for (let i = 0; i < 64; i++) this.lead.push(r() < 0.42 ? scale[Math.floor(r() * scale.length)] : 0);
    if (this.wantOn) this.start(this.mood);
  },
  start(mood = "day") {
    this.mood = mood;
    this.wantOn = true;
    this.bpm = mood === "night" ? 96 : mood === "boss" ? 128 : mood === "menu" ? 100 : 110;
    if (!Sound.ctx) return;
    if (this.lp)
      this.lp.frequency.setTargetAtTime(
        mood === "night" ? 1300 : mood === "menu" ? 1800 : 2600,
        Sound.ctx.currentTime,
        0.3,
      );
    if (this.on) return;
    this.on = true;
    this.step = 0;
    this.next = Sound.ctx.currentTime + 0.1;
    this.timer = setInterval(() => this.tick(), 25);
  },
  stop() {
    this.on = false;
    this.wantOn = false;
    clearInterval(this.timer);
    this.timer = null;
  },
  setIntensity(v) {
    this.target = v;
    if (!this.chase) return;
    const t = Sound.ctx.currentTime;
    const x = this.mood === "boss" ? Math.max(v, 0.6) : v;
    // equal-power crossfade-ish
    this.chase.gain.setTargetAtTime(Math.sin((x * Math.PI) / 2), t, 0.4);
    this.base.gain.setTargetAtTime(0.75 + 0.25 * Math.cos((x * Math.PI) / 2), t, 0.4);
  },
  tick() {
    const c = Sound.ctx;
    if (!c || !this.on) return;
    if (c.state !== "running") {
      this.next = c.currentTime + 0.1;
      return;
    }
    const sixteenth = 60 / this.bpm / 4;
    while (this.next < c.currentTime + 0.15) {
      this.play(this.step, this.next, sixteenth);
      this.next += sixteenth;
      this.step = (this.step + 1) % 64;
    }
  },
  mtof(m) {
    return 440 * Math.pow(2, (m - 69) / 12);
  },
  note(type, m, t, dur, vol, bus, cutoff) {
    const c = Sound.ctx;
    const o = c.createOscillator();
    o.type = type;
    o.frequency.value = this.mtof(m);
    const g = c.createGain();
    g.gain.setValueAtTime(0.0001, t);
    g.gain.exponentialRampToValueAtTime(vol, t + 0.01);
    g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    if (cutoff) {
      const f = c.createBiquadFilter();
      f.type = "lowpass";
      f.frequency.value = cutoff;
      o.connect(f);
      f.connect(g);
    } else o.connect(g);
    g.connect(bus);
    o.start(t);
    o.stop(t + dur + 0.05);
  },
  hit(t, vol, f, dur, filt, bus) {
    const c = Sound.ctx;
    const s = c.createBufferSource();
    s.buffer = Sound.noiseBuf;
    const fl = c.createBiquadFilter();
    fl.type = filt;
    fl.frequency.value = f;
    const g = c.createGain();
    g.gain.setValueAtTime(vol, t);
    g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    s.connect(fl);
    fl.connect(g);
    g.connect(bus);
    s.start(t, Math.random() * 0.5);
    s.stop(t + dur + 0.02);
  },
  play(step, t, sx) {
    const bar = Math.floor(step / 16),
      s = step % 16;
    const chords =
      this.mood === "night"
        ? [
            [38, [50, 53, 57, 60]],
            [34, [46, 50, 53, 57]],
            [36, [48, 52, 55, 58]],
            [33, [45, 49, 52, 55]],
          ]
        : [
            [38, [53, 57, 60, 64]],
            [43, [53, 55, 59, 62]],
            [36, [52, 55, 59, 62]],
            [45, [55, 57, 61, 64]],
          ];
    const [root, ch] = chords[bar];
    const nextRoot = chords[(bar + 1) % 4][0];
    const swing = s % 2 === 1 ? sx * 0.28 : 0;
    const tt = t + swing;
    // walking bass on quarters
    if (s % 4 === 0) {
      const walk = [
        root,
        root + (this.mood === "night" ? 3 : 4),
        root + 7,
        nextRoot + (nextRoot > root ? -1 : 1),
      ];
      this.note("triangle", walk[s / 4], t, sx * 3.6, 0.5, this.lp, 900);
    }
    // hats on 8ths
    if (s % 2 === 0) this.hit(tt, s % 4 === 2 ? 0.08 : 0.05, 8000, 0.04, "highpass", this.base);
    // comping stabs (charleston)
    if (s === 0 || s === 6 || (s === 11 && bar % 2))
      ch.forEach((m, i) => this.note("square", m, tt + i * 0.004, sx * 1.6, 0.035, this.lp, 1500));
    // chase layer
    if (s === 0 || s === 8 || s === 10) {
      // kick
      const c = Sound.ctx;
      const o = c.createOscillator();
      o.frequency.setValueAtTime(140, t);
      o.frequency.exponentialRampToValueAtTime(40, t + 0.15);
      const g = c.createGain();
      g.gain.setValueAtTime(0.6, t);
      g.gain.exponentialRampToValueAtTime(0.0001, t + 0.2);
      o.connect(g);
      g.connect(this.chase);
      o.start(t);
      o.stop(t + 0.22);
    }
    if (s === 4 || s === 12) this.hit(t, 0.28, 1800, 0.14, "bandpass", this.chase);
    if (s % 2 === 1) this.hit(tt, 0.04, 9000, 0.03, "highpass", this.chase);
    const ln = this.lead[step];
    if (ln && s % 2 === 0)
      this.note("square", ln + (this.mood === "night" ? -2 : 0), tt, sx * 1.8, 0.05, this.chase, 2600);
    // bass doubling in chase
    if (s % 4 === 2) this.note("sawtooth", root + 12, tt, sx * 1.2, 0.05, this.chase, 700);
  },
};
