/* ============ GAME ============ */
const SHIFTS = [
  {
    name: "Maple Street",
    mission: {
      text: "Catch 3 or more with no wrong tackles",
      test: (g) => g.caught >= 3 && g.stats_.wrong === 0,
    },
    sub: "Morning Patrol",
    theme: "maple",
    time: 180,
    quota: 5,
    crimes: { litter: 3, jay: 2 },
    rate: [10, 6.5],
    maxOff: 3,
    civ: 30,
    stars: [1000, 1900],
    tod: "morning",
    seed: 11,
    tutorial: true,
  },
  {
    name: "Market Square",
    mission: { text: "Catch 2 suspects with Silent Paws", test: (g) => g.stats_.silent >= 2 },
    sub: "Noon rush",
    theme: "market",
    time: 200,
    quota: 7,
    crimes: { litter: 2, jay: 1, tagger: 2, scooter: 1.4 },
    rate: [9, 5.5],
    maxOff: 4,
    civ: 36,
    stars: [2200, 3800],
    tod: "noon",
    seed: 23,
  },
  {
    name: "Harbor Row",
    mission: { text: "Pick up 5 fish treats on the street", test: (g) => g.fishEarned >= 5 },
    sub: "Afternoon tide",
    theme: "harbor",
    time: 210,
    quota: 8,
    crimes: { litter: 1, tagger: 1, pickpocket: 2, fish: 2.2, scooter: 0.8 },
    rate: [8.5, 5],
    maxOff: 4,
    civ: 34,
    stars: [3000, 5000],
    tod: "afternoon",
    seed: 37,
  },
  {
    name: "Downtown Lights",
    mission: { text: "Reach a combo of 4", test: (g) => g.stats_.maxCombo >= 4 },
    sub: "Night watch",
    theme: "downtown",
    time: 220,
    quota: 8,
    crimes: { tagger: 1.5, pickpocket: 1.5, shoplifter: 2.2, scooter: 0.8, jay: 1 },
    rate: [8.5, 5],
    maxOff: 5,
    civ: 26,
    stars: [3600, 6000],
    tod: "night",
    seed: 51,
  },
  {
    name: "The Midnight Heist",
    mission: { text: "Win with at least 60 city trust left", test: (g, win) => win && g.trust >= 60 },
    sub: "Catch the Magpie",
    theme: "heist",
    time: 240,
    quota: 1,
    crimes: { shoplifter: 1, pickpocket: 1, tagger: 0.6 },
    rate: [16, 10],
    maxOff: 3,
    civ: 22,
    stars: [5200, 8000],
    tod: "night",
    seed: 67,
    boss: true,
  },
  {
    name: "Magpie's Return",
    sub: "Rematch at the GEMS store",
    theme: "heist",
    time: 240,
    quota: 1,
    crimes: { shoplifter: 1.2, pickpocket: 1.2, tagger: 0.6 },
    rate: [18, 11],
    maxOff: 4,
    civ: 22,
    stars: [6500, 9500],
    tod: "night",
    seed: 71,
    boss: true,
    // Harder rematch: the Magpie has four hearts, smokes more often and throws marbles sooner.
    hard: true,
    mission: { text: "Win with at least 80 city trust left", test: (g, win) => win && g.trust >= 80 },
  },
];
const PATROL = {
  name: "Free Patrol",
  sub: "Endless Patrol",
  theme: "patrol",
  time: Infinity,
  quota: 0,
  crimes: { litter: 2, jay: 1.5, tagger: 1.5, scooter: 1, pickpocket: 1.5, fish: 1, shoplifter: 1.5 },
  rate: [9, 3.2],
  maxOff: 6,
  civ: 34,
  stars: [5000, 12000],
  tod: "noon",
  seed: 0,
  endless: true,
};
const UPGRADES = [
  { id: "speed", name: "Swift Paws", desc: "Run 8% faster per level", cost: [25, 55, 95] },
  { id: "lungs", name: "Big Lungs", desc: "Sprint 25% longer per level", cost: [20, 45, 80] },
  { id: "spring", name: "Spring Legs", desc: "Longer pounce, quicker recovery", cost: [30, 60, 100] },
  { id: "meow", name: "Mighty Meow", desc: "Wider stun, shorter cooldown", cost: [25, 50, 90] },
  { id: "eyes", name: "Night Eyes", desc: "Cat Eyes lasts 35% longer", cost: [20, 45, 80] },
  { id: "luck", name: "Lucky Bell", desc: "Combo window +2 s per level", cost: [20, 40, 70] },
];
const SAVE_KEY = "purrsuit-save-v1";
function defaultSave() {
  return {
    unlocked: 1,
    stars: [0, 0, 0, 0, 0],
    best: [0, 0, 0, 0, 0],
    fish: 0,
    upg: { speed: 0, lungs: 0, spring: 0, meow: 0, eyes: 0, luck: 0 },
    patrolBest: 0,
    sound: true,
    music: true,
    shake: true,
    seenCrimes: {},
    look: "tabby",
    badges: {},
    owned: { tabby: true },
    fishTotal: 0,
  };
}

// Achievements: each has a name, a hint and a test run at the end of every shift.
const ACHIEVEMENTS = [
  { id: "first", name: "First Ticket", hint: "Catch your first rule-breaker", test: (g) => g.caught >= 1 },
  {
    id: "sneaky",
    name: "Silent Paws",
    hint: "Catch someone before they notice you",
    test: (g) => g.stats_.silent >= 1,
  },
  { id: "combo5", name: "On a Roll", hint: "Reach a combo of 5", test: (g) => g.stats_.maxCombo >= 5 },
  {
    id: "clean",
    name: "Clean Beat",
    hint: "Finish a shift with full city trust",
    test: (g, win) => win && g.trust >= 100,
  },
  {
    id: "three",
    name: "Gold Star",
    hint: "Earn three stars on a shift",
    test: (g, win, stars) => stars === 3,
  },
  {
    id: "fish",
    name: "Fish Hoarder",
    hint: "Earn 200 fish treats in total",
    test: (g, win, stars, s) => s.fishTotal >= 200,
  },
  { id: "magpie", name: "Magpie Caught", hint: "Win the night heist", test: (g, win) => win && !!g.def.boss },
];

class Game {
  constructor(canvas) {
    this.cv = canvas;
    this.ctx = canvas.getContext("2d");
    this.light = document.createElement("canvas");
    this.lctx = this.light.getContext("2d");
    this.state = "title";
    this.save = defaultSave();
    this.time = 0;
    this.cam = { x: 0, y: 0, z: 1, punch: 0 };
    this.trauma = 0;
    this.fx = new FX();
    this.resize();
    addEventListener("resize", () => this.resize());
    // phones: the visible area changes with the address bar and after rotating, sometimes without a window resize
    if (window.visualViewport) visualViewport.addEventListener("resize", () => this.resize());
    addEventListener("orientationchange", () => setTimeout(() => this.resize(), 250));
  }
  /* ---------- persistence ---------- */
  loadSave(extra) {
    let s = null;
    try {
      s = JSON.parse(localStorage.getItem(SAVE_KEY) || "null");
    } catch (e) {}
    if (!s && extra && extra.save) s = extra.save;
    if (s) {
      const d = defaultSave();
      this.save = Object.assign(d, s);
      this.save.upg = Object.assign(d.upg, s.upg || {});
    }
    Sound.enabled = this.save.sound;
    Sound.musicEnabled = this.save.music;
  }
  persist() {
    try {
      localStorage.setItem(SAVE_KEY, JSON.stringify(this.save));
    } catch (e) {}
  }
  get stats() {
    const u = this.save.upg;
    return {
      speed: 150 * (1 + 0.08 * u.speed),
      sprintMul: 1.55,
      drain: 0.3 / (1 + 0.25 * u.lungs),
      pdist: 150 * (1 + 0.15 * u.spring),
      pcd: 0.85 * (1 - 0.15 * u.spring),
      meowR: 3.6 * T * (1 + 0.2 * u.meow),
      mcd: 7 * (1 - 0.15 * u.meow),
      eyesDrain: 0.26 / (1 + 0.35 * u.eyes),
      combo: 7 + 2 * u.luck,
    };
  }
  resize() {
    if (this.vw === innerWidth && this.vh === innerHeight && this.cv.width) return;
    let dpr = Math.min(2, window.devicePixelRatio || 1);
    if (innerWidth * innerHeight * dpr * dpr > 3.2e6)
      dpr = Math.max(1, Math.sqrt(3.2e6 / (innerWidth * innerHeight)));
    this.dpr = dpr;
    this.vw = innerWidth;
    this.vh = innerHeight;
    this.cv.width = Math.round(this.vw * dpr);
    this.cv.height = Math.round(this.vh * dpr);
    this.light.width = Math.round((this.vw * dpr) / 3);
    this.light.height = Math.round((this.vh * dpr) / 3);
    this.baseZoom = clamp(Math.min(this.vw / (19 * T), this.vh / (12.5 * T)), 0.55, 1.5);
    this.mobile = this.vw < 700;
  }

  /* ---------- world setup ---------- */
  buildWorld(def, seed) {
    this.def = def;
    this.world = new World(def.theme, seed);
    this.cache = renderWorldCache(this.world);
    this.minimap = this.renderMinimap();
    this.night = def.tod === "night";
    this.humans = [];
    this.cars = [];
    this.pigeons = [];
    this.litter = [];
    this.graffiti = [];
    this.pickups = [];
    this.smokes = [];
    this.marbles = [];
    this.reports = [];
    this.fx = new FX();
    this.lightT = 0;
    const w = this.world;
    // traffic
    const lanes = [];
    for (const cx of w.vroads) {
      lanes.push({ axis: "v", c: (cx + 0.5) * T, dir: 1 }, { axis: "v", c: (cx + 1.5) * T, dir: -1 });
    }
    for (const cy of w.hroads) {
      lanes.push({ axis: "h", c: (cy + 0.5) * T, dir: -1 }, { axis: "h", c: (cy + 1.5) * T, dir: 1 });
    }
    for (const l of lanes) {
      const len = (l.axis === "v" ? w.H : w.W) * T;
      const n = 2;
      for (let i = 0; i < n; i++) this.cars.push(new Car(this, l, ((i + Math.random() * 0.5) * len) / n));
    }
    // citizens
    for (let i = 0; i < def.civ; i++) {
      const [x, y] = pick(w.pedTiles);
      this.humans.push(new Human(this, (x + 0.5) * T, (y + 0.5) * T, "civ"));
    }
    for (const s of w.pigeonSpots) this.spawnFlock(s);
    this.flockT = 20;
  }
  spawnFlock(s) {
    const n = randi(4, 7);
    for (let i = 0; i < n; i++) this.pigeons.push(new Pigeon(s.x + rand(-40, 40), s.y + rand(-20, 20)));
  }

  startShift(idx) {
    const def = idx === "patrol" ? PATROL : SHIFTS[idx];
    this.shiftIdx = idx;
    this.buildWorld(def, idx === "patrol" ? Math.floor(Math.random() * 1e6) : def.seed);
    const w = this.world;
    // cat starts near map center on a sidewalk
    const [sx, sy] = w.randomPedTile(
      (w.W * T) / 2,
      (w.H * T) / 2,
      0,
      5 * T,
      (x, y) => w.tile(x, y) === TL.SIDE,
    );
    this.cat = new Cat(this, (sx + 0.5) * T, (sy + 0.5) * T);
    this.cam.x = this.cat.x;
    this.cam.y = this.cat.y;
    this.cam.z = this.baseZoom;
    this.clock = def.endless ? 0 : def.time;
    this.elapsed = 0;
    this.score = 0;
    this.caught = 0;
    this.trust = 100;
    this.combo = 0;
    this.lastCatch = -99;
    this.fishEarned = 0;
    this.stats_ = {
      byType: {},
      silent: 0,
      inAct: 0,
      wrong: 0,
      escaped: 0,
      litter: 0,
      pigeons: 0,
      deterred: 0,
      maxCombo: 0,
    };
    this.spawnT = def.tutorial ? 2.5 : 4;
    this.pickT = 0;
    this.catnipT = 35;
    this.toasts = [];
    this.tipQ = [];
    this.tipCur = null;
    this.banner = null;
    this.tipsShown = {};
    this.qte = null;
    this.hitstop = 0;
    this.slowmo = 0;
    this.timeScale = 1;
    this.quotaMet = false;
    this.ending = 0;
    this.eyesOn = false;
    this.catFieldT = 0;
    this.catField = w.bfs([[sx, sy]]);
    this.bossH = null;
    this.bossT = 6;
    this.state = "play";
    for (let i = 0; i < 5; i++) this.spawnPickup("fish");
    this.setBanner(def.endless ? "Free patrol!" : "On duty!", def.name);
    Sound.play("whistle");
    Music.start(def.boss ? "boss" : this.night ? "night" : "day");
    Music.setIntensity(0);
    if (def.tutorial) {
      this.tip(
        "move",
        Input.usingTouch
          ? "Drag on the left side to move. Hold Sprint to run."
          : "Move with WASD or the arrow keys. Hold Shift to sprint.",
      );
      this.tip("spot", "Watch for people acting shifty. Catch rule-breakers in the act!");
    }
    if (def.boss) {
      this.tip("boss", "The Magpie is after the GEMS store. Stop her before she escapes the city!");
    }
    if (this.night)
      this.tip("night", "It's dark out. Hold Q (Eyes) for Cat Eyes: slow time and spot guilty faces.");
    if (def.theme === "harbor")
      this.tip(
        "report",
        "A report draws a search circle. Get close or use Cat Eyes to identify the suspect.",
      );
  }

  /* ---------- helpers used by entities ---------- */
  lightState(axis) {
    const t = this.lightT % 16;
    if (axis === "v") return t < 6.5 ? "g" : t < 8 ? "y" : "r";
    return t >= 8 && t < 14.5 ? "g" : t >= 14.5 ? "y" : "r";
  }
  onScreen(x, y, m = 0) {
    const z = this.cam.z,
      hw = this.vw / 2 / z + m,
      hh = this.vh / 2 / z + m;
    return Math.abs(x - this.cam.x) < hw && Math.abs(y - this.cam.y) < hh;
  }
  sightR() {
    return (this.eyesOn ? 12 : this.night ? 7.5 : 9) * T;
  }
  catSees(h) {
    if (h.inside || h.dead) return false;
    const c = this.cat,
      d = dist(c, h);
    return d < this.sightR() && this.world.los(c.x, c.y - 12, h.x, h.y - 20) && !this.smokeBetween(c, h);
  }
  inSmoke(x, y) {
    for (const s of this.smokes) if (dist2(x, y, s.x, s.y) < s.r * s.r) return true;
    return false;
  }
  smokeBetween(a, b) {
    for (const s of this.smokes) {
      const dx = b.x - a.x,
        dy = b.y - a.y,
        l2 = dx * dx + dy * dy || 1;
      const t = clamp(((s.x - a.x) * dx + (s.y - a.y) * dy) / l2, 0, 1);
      if (dist2(a.x + dx * t, a.y + dy * t, s.x, s.y) < s.r * s.r * 0.8) return true;
    }
    return false;
  }
  pushFromCars(e) {
    for (const c of this.cars) {
      if (Math.abs(c.x - e.x) > 60 || Math.abs(c.y - e.y) > 60) continue;
      const r = c.rect();
      const cx = clamp(e.x, r.x0, r.x1),
        cy = clamp(e.y, r.y0, r.y1);
      const dx = e.x - cx,
        dy = e.y - cy,
        d2 = dx * dx + dy * dy;
      if (d2 < e.r * e.r) {
        if (d2 < 0.01) {
          // inside: push out sideways
          if (c.lane.axis === "v") e.x = e.x < c.x ? r.x0 - e.r : r.x1 + e.r;
          else e.y = e.y < c.y ? r.y0 - e.r : r.y1 + e.r;
        } else {
          const d = Math.sqrt(d2),
            p = (e.r - d) / d;
          e.x += dx * p;
          e.y += dy * p;
        }
      }
    }
  }
  addNoise(x, y, r) {
    if (this.cat.hidden) return;
    for (const h of this.humans)
      if (h.isOffender() && h.mode !== "booked" && dist2(h.x, h.y, x, y) < r * r) {
        const before = h.aware;
        h.aware = Math.min(1.2, h.aware + 0.45);
        if (before < 1 && h.aware >= 1) h.onAlert();
      }
  }
  dropLitter(x, y) {
    const l = {
      x,
      y,
      rot: rand(TAU),
      kind: randi(0, 2),
      col: pick(["#f24a4a", "#f2c94c", "#4ab0f2", "#7ad04a"]),
      gone: false,
    };
    this.litter.push(l);
    Sound.play("litter", x, y);
    return l;
  }
  addGraffiti(tx, ty, col) {
    const gr = { tx, ty, p: 0, col, seed: randi(1, 1e6) };
    this.graffiti.push(gr);
    return gr;
  }
  spawnPickup(k, x, y) {
    if (x === undefined) {
      const [tx, ty] = this.world.randomPedTile(
        this.cat ? this.cat.x : undefined,
        this.cat ? this.cat.y : undefined,
        6 * T,
        30 * T,
      );
      x = (tx + 0.5) * T;
      y = (ty + 0.5) * T;
    }
    this.pickups.push({ k, x, y, t: 0, vy: 0 });
  }
  onHide() {
    this.tip("hidden", "Hidden! Suspects can't see you while you sit still in a box or bush.");
  }
  splash() {}

  /* ---------- crime & justice ---------- */
  offense(h, label, opts = {}) {
    h.offenseAt = { x: h.x, y: h.y, t: this.elapsed };
    h.label = label;
    if (this.catSees(h)) {
      this.flag(h, 2, label);
      return;
    }
    if (opts.report !== undefined) {
      this.reports.push({ h, t: opts.report, label, by: opts.by, shop: opts.shop });
      return;
    }
    for (const c of this.humans) {
      if (c.role !== "civ" || c === h || dist(c, h) > 6 * T || !this.world.los(c.x, c.y - 20, h.x, h.y - 20))
        continue;
      this.reports.push({ h, t: rand(1.2, 2.6), label, by: c });
      return;
    }
  }
  flag(h, level, label) {
    if (h.dead || h.mode === "booked" || level <= h.flag) return;
    const was = h.flag;
    h.flag = level;
    const name = h.info ? h.info.name : "Suspect";
    if (level === 2) {
      h.lost = 0;
      Sound.play("alert");
      this.toast(was === 1 ? `Got eyes on the ${name.toLowerCase()}!` : `Spotted: ${name}`, "#ff4a3a", label);
      if (this.def.tutorial && h.role === "litter")
        this.tip("litterbug", "A litterbug! Run up and touch them to write a ticket.");
      if (h.role === "jay")
        this.tip("jay", "Jaywalker! Tickets for anyone crossing away from the zebra stripes.");
      if (h.role === "magpie" && !h.guilty)
        this.tip(
          "tail",
          "That's the Magpie! Tail her without being seen. Once she robs the GEMS store, pounce!",
        );
      if (!h.info.minor)
        this.tip(
          "struggle",
          "Big crooks struggle. When the ring appears, hit Pounce as the needle crosses the gold zone.",
        );
    } else {
      h.ping = { x: h.x + rand(-1.5, 1.5) * T, y: h.y + rand(-1.5, 1.5) * T, r: 3.6 * T, t: 4 };
      h.lost = 0;
      Sound.play("report");
      this.toast(`Report: ${name}`, "#ff9a2a", this.describe(h));
    }
  }
  describe(h) {
    const L = h.look;
    const bits = [];
    const cn = (c) =>
      ({
        "#e85d5d": "red",
        "#5d8de8": "blue",
        "#f2c14e": "yellow",
        "#6cc46c": "green",
        "#b07ad9": "purple",
        "#f28c3a": "orange",
        "#4ac0c0": "teal",
        "#ef6fa6": "pink",
        "#ffffff": "white",
        "#7a8a9a": "grey",
        "#3a5a8a": "navy",
        "#c9a27a": "tan",
        "#f4f4f4": "striped",
        "#3a3a4a": "dark",
        "#5a2a6a": "purple",
        "#2a4a3a": "green",
        "#6a3a2a": "brown",
        "#6a7a5a": "olive",
        "#5a5a6a": "grey",
        "#7a6a5a": "brown",
        "#e8e8e8": "white",
        "#1c1c24": "black",
      })[c] || "odd";
    if (L.hood) bits.push(cn(L.shirt) + " hoodie");
    else if (L.coat) bits.push("long coat, flat cap");
    else if (L.stripes) bits.push("striped shirt, mask");
    else bits.push(cn(L.shirt) + " top");
    if (L.hat === "rain") bits.push("yellow rain hat");
    if (L.helmet) bits.push("helmet");
    return bits.join(", ");
  }
  escape(h, why) {
    if (h.dead) return;
    h.dead = true;
    if (!h.flag) return; // nobody knew, nobody cares
    this.trust -= h.flag === 1 ? 4 : h.info && h.info.minor ? 6 : 10;
    this.stats_.escaped++;
    this.toast(
      `${h.info ? h.info.name : "Suspect"} got away`,
      "#8a8aa0",
      why === "left town" ? "Left the district" : "Lost in the crowd",
    );
    Sound.play("escape");
    this.fx.puff(h.x, h.y - 16, 8, "#c8c8d8");
    if (h.role === "magpie") this.endShift(false, "The Magpie got away!");
  }
  tackle(h, pounce) {
    const c = this.cat;
    if (!h.guilty && h.role === "magpie") {
      if (!pounce) return;
      c.dizzy = 0.4;
      c.state = "land";
      c.st = 0.1;
      this.shake(0.2);
      h.aware = 1.2;
      h.onAlert();
      h.say("Can I help you, kitty?", 1.8, "#b05aff");
      this.toast("No evidence yet!", "#b05aff", "Let her strike first, then pounce");
      return;
    }
    if (!h.guilty) {
      if (!pounce) return;
      h.mode = "fallen";
      h.timer = 1.6;
      h.angry = true;
      h.say(pick(BUBBLE_SAYS.wrong), 1.6, "#ff4a3a");
      h.hopUp(120);
      this.trust -= 12;
      this.score = Math.max(0, this.score - 150);
      this.stats_.wrong++;
      this.combo = 0;
      Sound.play("wrong");
      this.shake(0.35);
      c.dizzy = 0.6;
      c.state = "land";
      c.st = 0.1;
      this.fx.text(h.x, h.y - 56, "Wrong cat-ch! -150", "#ff6a6a", 18);
      this.toast("That was an innocent citizen!", "#ff4a3a", "City trust drops");
      this.tip("innocent", "Only pounce people you saw breaking a rule. Wrong tackles cost City Trust.");
      return;
    }
    const silent =
      h.mode !== "flee" && h.mode !== "tired" && h.mode !== "stunned" && h.aware < 1 && !h.alertedOnce;
    this.hitstop = 0.085;
    this.shake(pounce ? 0.45 : 0.3);
    this.cam.punch = 0.06;
    Sound.play("tackle");
    this.fx.stars(h.x, h.y - 20, 8);
    this.fx.dust(h.x, h.y, 6);
    c.vx *= 0.2;
    c.vy *= 0.2;
    if (c.state === "pounce") {
      c.state = "land";
      c.st = 0.14;
      c.z = 0;
      c.pcd = this.stats.pcd * 0.5;
    }
    if (h.role === "magpie") {
      this.startQTE(h, pounce);
      return;
    }
    if (h.info.minor || silent || h.mode === "tired" || h.mode === "stunned")
      this.book(h, { silent, pounce });
    else this.startQTE(h, pounce);
  }
  startQTE(h, pounce) {
    const boss = h.role === "magpie";
    const easy = h.mode === "tired" || h.mode === "stunned";
    this.qte = {
      h,
      need: boss ? 2 + (h.maxHearts - h.hearts) : 1,
      hits: 0,
      ang: -Math.PI / 2,
      travelled: 0,
      speed: boss ? 5.2 + (h.maxHearts - h.hearts) * 0.8 : 4.4,
      zone: rand(0.6, TAU - 0.6) - Math.PI / 2,
      size: (pounce ? 1.05 : 0.8) + (easy ? 0.35 : 0) - (boss ? 0.15 : 0),
      flash: 0,
      result: null,
      rt: 0,
    };
    h.mode = "held";
    h.vx = h.vy = 0;
    h.say(boss ? "Unhand me!" : "Let go!", 1.2, "#ff4a3a");
    this.cat.state = "qte";
    this.cat.vx = this.cat.vy = 0;
    this.tip("struggle", "Hit Pounce when the needle is in the gold zone!");
  }
  updateQTE(dt) {
    const q = this.qte;
    if (q.result) {
      q.rt -= dt;
      if (q.rt <= 0) this.resolveQTE();
      return;
    }
    q.ang += q.speed * dt;
    q.travelled += q.speed * dt;
    q.flash = Math.max(0, q.flash - dt * 4);
    if (Math.floor(q.travelled / (TAU / 8)) !== Math.floor((q.travelled - q.speed * dt) / (TAU / 8)))
      Sound.play("qtick");
    const press = Input.tap("pounce") || this.tapAny;
    if (press) {
      const d = Math.abs(angDiff(q.ang, q.zone));
      if (d < q.size / 2) {
        q.hits++;
        q.flash = 1;
        Sound.play("qhit");
        this.shake(0.15);
        this.fx.stars(q.h.x, q.h.y - 24, 5);
        if (q.hits >= q.need) {
          q.result = "win";
          q.rt = 0.25;
        } else {
          q.zone = q.ang + Math.PI + rand(-1.2, 1.2);
          q.speed *= 1.14;
          q.size *= 0.9;
          q.travelled = 0;
        }
      } else {
        q.result = "lose";
        q.rt = 0.35;
        Sound.play("qmiss");
        this.shake(0.2);
      }
    } else if (q.travelled > TAU * 2.6) {
      q.result = "lose";
      q.rt = 0.35;
      Sound.play("qmiss");
    }
  }
  resolveQTE() {
    const q = this.qte,
      h = q.h,
      c = this.cat;
    this.qte = null;
    c.state = "move";
    if (q.result === "win") {
      if (h.role === "magpie" && h.hearts > 1) {
        h.hearts--;
        this.bossBreakFree(h);
        return;
      }
      this.book(h, { struggle: true });
    } else {
      h.mode = "flee";
      h.boost = 1.0;
      h.stamina = Math.max(h.stamina, 0.6);
      h.say(h.role === "magpie" ? "Ta-ta, kitty!" : "Ha! Slippery!", 1.2, "#ff4a3a");
      const a = Math.atan2(h.y - c.y, h.x - c.x);
      h.vx = Math.cos(a) * 260;
      h.vy = Math.sin(a) * 260;
      c.dizzy = 0.7;
      this.fx.puff(h.x, h.y - 10, 5);
      if (h.role === "magpie") this.smokeBomb(h.x, h.y);
    }
  }
  bossBreakFree(h) {
    h.mode = "flee";
    h.boost = 1.4;
    h.stamina = 1;
    h.run += 12;
    h.aware = 1.2;
    h.fleeT = 0;
    this.smokeBomb(h.x, h.y);
    h.say(h.hearts === 2 ? "Not tonight, kitty!" : "You're persistent... for a cat!", 2, "#b05aff");
    this.cat.dizzy = 0.5;
    this.shake(0.4);
    this.slowmo = 0.5;
    this.spawnPickup("gem", h.x + rand(-20, 20), h.y + rand(-20, 20));
    this.toast(`The Magpie broke free! ${h.hearts} left`, "#b05aff", "She dropped a gem");
    Sound.play("book");
  }
  book(h, o = {}) {
    const info = h.info;
    let bonus = 1;
    const tags = [];
    if (o.silent) {
      bonus *= 2;
      tags.push("SILENT PAWS x2");
      this.stats_.silent++;
    }
    const inAct = h.mode === "spray" || (h.offenseAt && this.elapsed - h.offenseAt.t < 2.5);
    if (inAct) {
      bonus *= 1.5;
      tags.push("IN THE ACT +50%");
      this.stats_.inAct++;
    }
    if (!h.flag && !inAct) {
      bonus *= 1.25;
      tags.push("CAT'S INTUITION");
    }
    const win = this.stats.combo;
    this.combo = this.elapsed - this.lastCatch < win ? this.combo + 1 : 1;
    this.lastCatch = this.elapsed;
    this.stats_.maxCombo = Math.max(this.stats_.maxCombo, this.combo);
    const mult = Math.min(4, 1 + 0.5 * (this.combo - 1));
    const pts = Math.round(info.pts * bonus * mult);
    this.score += pts;
    this.caught++;
    this.trust = Math.min(100, this.trust + 3);
    this.stats_.byType[h.role] = (this.stats_.byType[h.role] || 0) + 1;
    h.mode = "booked";
    h.timer = 1.4;
    h.angry = false;
    h.shocked = 0;
    h.vx = h.vy = 0;
    h.say(pick(info.minor ? BUBBLE_SAYS.caughtMinor : BUBBLE_SAYS.caughtMajor), 1.4);
    this.cat.happyT = 1.2;
    const verb = info.minor ? "TICKETED" : "BOOKED";
    this.fx.text(h.x, h.y - 62, `+${pts} ${verb}`, "#ffd23f", 22, 1.5);
    tags.forEach((t, i) => this.fx.text(h.x, h.y - 84 - i * 20, t, "#7ae8ff", 15, 1.6));
    if (this.combo > 1)
      this.fx.text(this.cat.x, this.cat.y - 48, `COMBO x${mult.toFixed(1)}`, "#ff8ad0", 17, 1.2);
    Sound.play(info.minor ? "ticket" : "book");
    if (info.minor) this.fx.paper(h.x, h.y - 30);
    else this.fx.confetti(h.x, h.y - 30, 24);
    // returned goods
    if (h.carry === "sack") {
      this.fx.coins(h.x, h.y - 10, 8);
      for (let i = 0; i < 3; i++) this.spawnPickup("coin", h.x + rand(-30, 30), h.y + rand(-20, 20));
    }
    if (h.carry === "fish") {
      for (let i = 0; i < 2; i++) this.spawnPickup("fish", h.x + rand(-30, 30), h.y + rand(-20, 20));
      this.fx.text(h.x, h.y - 100, "Fish returned!", "#9ae8ff", 14);
    }
    if (h.carry === "wallet") {
      this.spawnPickup("coin", h.x + rand(-20, 20), h.y + 10);
      this.fx.text(h.x, h.y - 100, "Wallet returned!", "#9ae8ff", 14);
    }
    h.carry = null;
    if (h.role === "litter" && this.def.tutorial)
      this.tip(
        "pounce",
        Input.usingTouch
          ? "Nice! Tap Pounce to leap at fleeing suspects."
          : "Nice! Press Space to pounce. Great for runners.",
      );
    if (this.caught === 2)
      this.tip(
        "sneak",
        Input.usingTouch
          ? "Hold Sneak to creep up unnoticed for a Silent Paws bonus."
          : "Hold C (or Ctrl) to sneak. Catch suspects before they notice you for Silent Paws x2.",
      );
    if (this.caught === 3)
      this.tip(
        "meow",
        Input.usingTouch
          ? "Tap Meow to freeze runners near you for a moment."
          : "Press E to meow. It freezes nearby runners, but warns everyone you're here.",
      );
    // quota
    if (!this.def.endless && !this.def.boss && !this.quotaMet && this.caught >= this.def.quota) {
      this.quotaMet = true;
      this.slowmo = 0.8;
      this.setBanner("Quota met!", "Keep patrolling for points or clock out");
      Sound.play("whistle");
      this.tip(
        "clockout",
        Input.usingTouch
          ? "Tap Clock out (top) to finish the shift, or keep patrolling."
          : "Press Enter to clock out, or keep patrolling for bonus points.",
      );
    }
    if (h.role === "magpie") {
      this.slowmo = 1.6;
      this.fx.confetti(h.x, h.y - 30, 80);
      this.shake(0.6);
      this.setBanner("Case closed!", "The Magpie is behind bars");
      this.ending = 2.6;
      this.endWin = true;
      Sound.play("win");
    }
  }
  finishBooking(h) {
    if ((h.role === "litter" || h.role === "jay") && Math.random() < 0.85) {
      h.mode = "reform";
      h.timer = 1.5;
      h.say(pick(BUBBLE_SAYS.reform), 1.5, "#3ab06a");
      h.happy = true;
      return;
    }
    h.dead = true;
    this.fx.puff(h.x, h.y - 16, 8, "#ffffff");
  }
  meow() {
    const c = this.cat,
      S = this.stats;
    c.mcd = S.mcd;
    Sound.meow(0.85, 0.5);
    this.fx.ring(c.x, c.y - 12, S.meowR, "#ffffff");
    this.fx.ring(c.x, c.y - 12, S.meowR * 0.6, "#ffd23f");
    this.fx.text(c.x, c.y - 50, "MEOW!", "#ffffff", 26, 0.9);
    this.shake(0.2);
    c.sy = 1.25;
    c.sx = 0.85;
    c.hidden = 0;
    c.hideT = -0.5;
    let stunned = 0;
    for (const h of this.humans) {
      if (!h.catchable()) continue;
      const d = dist(h, c);
      if (d < S.meowR) {
        if (
          h.guilty &&
          (h.mode === "flee" || h.mode === "tired" || h.mode === "walk" || h.mode === "spray")
        ) {
          h.mode = "stunned";
          h.stun = h.role === "magpie" ? 0.8 : 1.4;
          h.shocked = 1.4;
          h.hopUp(130);
          stunned++;
          if (!h.alertedOnce) h.alertedOnce = true;
        } else {
          h.hopUp(110);
          h.shocked = 0.8;
        }
      }
      if (h.isOffender() && d < S.meowR * 2) {
        h.aware = 1.2;
        if (h.guilty && h.mode !== "stunned" && h.mode !== "held") h.onAlert();
      }
    }
    for (const p of this.pigeons) if (dist(p, c) < S.meowR * 1.5) p.scare(c.x, c.y, this);
    if (stunned)
      this.fx.text(c.x, c.y - 74, stunned > 1 ? `${stunned} FROZEN!` : "FROZEN!", "#7ae8ff", 16, 1);
  }
  smokeBomb(x, y) {
    this.smokes.push({ x, y, r: 78, t: 3.6 });
    this.fx.smoke(x, y, 22);
    Sound.play("smoke", x, y);
    this.shake(0.15);
  }

  /* ---------- UI messaging ---------- */
  toast(text, col = "#fff", sub = "") {
    this.toasts.unshift({ text, col, sub, t: 3.4 });
    if (this.toasts.length > 3) this.toasts.length = 3;
  }
  tip(key, text) {
    if (this.tipsShown[key]) return;
    this.tipsShown[key] = true;
    this.tipQ.push({ text, t: 6.5 });
  }
  setBanner(text, sub) {
    this.banner = { text, sub, t: 0, m: 2.2 };
  }
  shake(v) {
    if (this.save.shake) this.trauma = Math.min(1, this.trauma + v);
  }

  /* ---------- spawning director ---------- */
  activeOffenders() {
    return this.humans.filter((h) => h.isOffender() && !h.dead && h.mode !== "reform").length;
  }
  spawnOffender(role) {
    const def = this.def,
      w = this.world,
      c = this.cat;
    if (!role) {
      const entries = Object.entries(def.crimes).filter(
        ([k]) => k !== "scooter" || !this.humans.some((h) => h.role === "scooter" && !h.dead),
      );
      let sum = entries.reduce((a, [, v]) => a + v, 0),
        r = Math.random() * sum;
      for (const [k, v] of entries) {
        r -= v;
        if (r <= 0) {
          role = k;
          break;
        }
      }
      role = role || entries[0][0];
    }
    const near = def.tutorial && this.caught < 2;
    let tile = null;
    for (let i = 0; i < 40; i++) {
      const t = w.randomPedTile(
        c.x,
        c.y,
        near ? 7 * T : 9 * T,
        near ? 12 * T : 22 * T,
        role === "scooter" ? (x, y) => w.tile(x, y) === TL.SIDE : null,
      );
      const px = (t[0] + 0.5) * T,
        py = (t[1] + 0.5) * T;
      if (!this.onScreen(px, py, 30)) {
        tile = t;
        break;
      }
      tile = t;
    }
    const h = new Human(this, (tile[0] + 0.5) * T, (tile[1] + 0.5) * T, role);
    if (near) h.crimeT = rand(2.5, 4);
    this.humans.push(h);
    if (!this.save.seenCrimes[role]) {
      this.save.seenCrimes[role] = 1;
    }
    return h;
  }

  /* ---------- update ---------- */
  update(rdt) {
    this.time += rdt;
    if (this.state === "title" || this.state === "menu") {
      this.updateAttract(rdt);
      return;
    }
    if (this.state !== "play") return;
    Input.pollPad();
    if (Input.tap("pause") && !this.ending) {
      this.pause();
      return;
    }
    if (this.quotaMet && Input.tap("clockout") && !this.ending) {
      this.endShift(true);
      return;
    }
    // hitstop & slowmo
    if (this.hitstop > 0) {
      this.hitstop -= rdt;
      this.updateCamera(rdt);
      return;
    }
    const c = this.cat,
      S = this.stats;
    // cat eyes
    const wantEyes = Input.act("eyes") && c.focus > 0.02;
    if (wantEyes && !this.eyesOn && c.focus < 0.15) this.eyesOn = false;
    else this.eyesOn = wantEyes;
    if (this.eyesOn) {
      c.focus = Math.max(0, c.focus - rdt * S.eyesDrain);
      if (!this.tipsShown.eyes2)
        this.tip("eyes2", "Cat Eyes: guilty people glow red, even if nobody reported them.");
    } else c.focus = Math.min(1, c.focus + rdt * 0.07);
    let ts = 1;
    if (this.slowmo > 0) {
      this.slowmo -= rdt;
      ts = 0.3;
    }
    if (this.eyesOn) ts = Math.min(ts, 0.55);
    this.timeScale = lerp(this.timeScale, ts, 1 - Math.exp(-rdt * 12));
    const dt = Math.min(rdt, 1 / 30) * this.timeScale;
    const catDt = Math.min(rdt, 1 / 30) * Math.max(this.timeScale, this.eyesOn ? 0.85 : 0);
    if (this.qte) {
      this.updateQTE(Math.min(rdt, 1 / 30));
      this.fx.update(dt * 0.3);
      this.updateCamera(rdt);
      this.updateMessages(rdt);
      Input.endFrame();
      this.tapAny = false;
      return;
    }
    this.elapsed += dt;
    if (!this.def.endless) this.clock -= dt;
    else this.clock += dt;
    this.lightT += dt;
    c.update(catDt);
    Sound.listener.x = c.x;
    Sound.listener.y = c.y;
    // cat field for fleeing AI
    this.catFieldT -= dt;
    if (this.catFieldT <= 0) {
      this.catFieldT = 0.25;
      this.catField = this.world.bfs([[Math.floor(c.x / T), Math.floor(c.y / T)]]);
    }
    for (const h of this.humans) h.update(dt);
    // separation between people
    const hs = this.humans;
    for (let i = 0; i < hs.length; i++) {
      const a = hs[i];
      if (a.dead || a.inside) continue;
      for (let j = i + 1; j < hs.length; j++) {
        const b = hs[j];
        if (b.dead || b.inside) continue;
        const dx = b.x - a.x,
          dy = b.y - a.y,
          d2 = dx * dx + dy * dy;
        if (d2 < 324 && d2 > 0.01) {
          const d = Math.sqrt(d2),
            p = ((18 - d) / d) * 0.5;
          a.x -= dx * p * 0.5;
          a.y -= dy * p * 0.5;
          b.x += dx * p * 0.5;
          b.y += dy * p * 0.5;
        }
      }
    }
    // cat vs people
    if (c.state === "pounce") {
      let hit = null;
      for (const h of hs)
        if (h.catchable() && h.mode !== "held" && h.guilty && dist(c, h) < c.r + h.r + 10) {
          hit = h;
          break;
        }
      if (!hit)
        for (const h of hs)
          if (h.catchable() && h.mode !== "held" && !h.guilty && dist(c, h) < c.r + h.r - 2) {
            hit = h;
            break;
          }
      if (hit) this.tackle(hit, true);
    }
    for (const h of hs) {
      if (!h.catchable() || h.mode === "held") continue;
      const d = dist(c, h);
      if (c.state === "move" && d < c.r + h.r + 3) {
        if (h.guilty && (h.flag || h.mode === "spray" || this.eyesOn)) {
          this.tackle(h, false);
          break;
        }
        // gentle push
        if (d > 0.01) {
          const p = ((c.r + h.r + 3 - d) / d) * 0.5;
          h.x += (h.x - c.x) * p;
          h.y += (h.y - c.y) * p;
        }
      }
    }
    for (const car of this.cars) car.update(dt);
    for (const p of this.pigeons) p.update(dt, this);
    this.pigeons = this.pigeons.filter((p) => !p.dead);
    this.flockT -= dt;
    if (this.flockT <= 0) {
      this.flockT = 18;
      const s = pick(this.world.pigeonSpots);
      if (s && !this.onScreen(s.x, s.y) && this.pigeons.filter((p) => dist(p, s) < 100).length < 2)
        this.spawnFlock(s);
    }
    // reports
    for (const r of this.reports) {
      r.t -= dt;
      if (r.t <= 0) {
        r.done = true;
        if (!r.h.dead && r.h.guilty && r.h.mode !== "booked") {
          this.flag(r.h, 1, r.label);
          if (r.by && !r.by.dead) {
            r.by.say(
              r.label === "Littering"
                ? "Hey! Litterbug!"
                : r.label === "Shoplifting"
                  ? "Stop, thief!"
                  : "Officer! Over here!",
              1.8,
              "#ff9a2a",
            );
            r.by.hopUp(100);
          }
        }
      }
    }
    this.reports = this.reports.filter((r) => !r.done);
    // tracking flagged suspects
    for (const h of hs) {
      if (h.dead || !h.guilty || h.mode === "booked" || h.mode === "held" || h.mode === "reform") continue;
      const sees = this.catSees(h);
      if (h.flag === 1) {
        h.ping.t -= dt;
        if (h.ping.t <= 0) {
          h.ping = { x: h.x + rand(-1.6, 1.6) * T, y: h.y + rand(-1.6, 1.6) * T, r: 3.6 * T, t: 4 };
        }
        if (sees && (dist(c, h) < 4.5 * T || this.eyesOn)) this.flag(h, 2, h.label);
      }
      if (h.flag) {
        if (sees) {
          h.lost = 0;
          h.seenT += dt;
        } else if (!h.inside) {
          h.lost += dt;
          const lim = h.role === "magpie" ? 32 : h.flag === 2 ? 13 : 28;
          if (h.lost > lim) this.escape(h, "lost");
        }
      }
    }
    // remove the dead
    this.humans = hs.filter((h) => !h.dead);
    // population
    const civs = this.humans.filter((h) => h.role === "civ").length;
    if (civs < this.def.civ) {
      const [x, y] = this.world.randomPedTile(c.x, c.y, 12 * T, 40 * T);
      this.humans.push(new Human(this, (x + 0.5) * T, (y + 0.5) * T, "civ"));
    }
    // offender director
    const prog = this.def.endless
      ? clamp(this.elapsed / 300, 0, 1)
      : clamp(this.elapsed / this.def.time, 0, 1);
    const maxOff = this.def.endless ? Math.round(lerp(3, this.def.maxOff, prog)) : this.def.maxOff;
    this.spawnT -= dt;
    if (this.spawnT <= 0) {
      this.spawnT = lerp(this.def.rate[0], this.def.rate[1], prog) * rand(0.8, 1.2);
      if (this.activeOffenders() < maxOff) this.spawnOffender();
    }
    if (this.def.boss) this.updateBoss(dt);
    // pickups
    this.pickT -= dt;
    if (this.pickT <= 0) {
      this.pickT = 6;
      if (this.pickups.filter((p) => p.k === "fish").length < 5) this.spawnPickup("fish");
    }
    this.catnipT -= dt;
    if (this.catnipT <= 0) {
      this.catnipT = rand(45, 65);
      if (!this.pickups.some((p) => p.k === "catnip")) this.spawnPickup("catnip");
    }
    for (const p of this.pickups) {
      p.t += dt;
      if (dist(p, c) < 24 && c.state !== "qte") {
        p.got = true;
        if (p.k === "fish") {
          this.fishEarned += 1;
          this.score += 20;
          Sound.play("coin");
          this.fx.text(p.x, p.y - 20, "+1 fish", "#9ae8ff", 14, 0.9);
        } else if (p.k === "coin") {
          this.fishEarned += 2;
          this.score += 50;
          Sound.play("coin");
          this.fx.text(p.x, p.y - 20, "+2 fish", "#ffd23f", 14, 0.9);
        } else if (p.k === "gem") {
          this.fishEarned += 5;
          this.score += 300;
          Sound.play("star");
          this.fx.text(p.x, p.y - 20, "+300 gem", "#a7e8ff", 16, 1);
        } else if (p.k === "catnip") {
          c.zoom = 7;
          Sound.play("catnip");
          this.toast("Catnip zoomies!", "#7ae87a", "Super speed, endless sprint");
          this.fx.confetti(c.x, c.y - 20, 20);
        }
      }
    }
    this.pickups = this.pickups.filter((p) => !p.got);
    // litter pickup by the cat
    for (const l of this.litter)
      if (!l.gone && dist2(l.x, l.y, c.x, c.y) < 400) {
        l.gone = true;
        this.score += 10;
        this.stats_.litter++;
        Sound.play("litter");
        this.fx.text(l.x, l.y - 16, "+10 tidy", "#b4ff9a", 13, 0.8);
      }
    this.litter = this.litter.filter((l) => !l.gone);
    // marbles
    for (const m of this.marbles) {
      m.t -= dt;
      if (m.t > 0 && c.state === "move" && c.slip <= 0 && dist2(m.x, m.y, c.x, c.y) < 26 * 26) {
        c.slip = 0.9;
        m.t = 0;
        Sound.play("slip");
        this.fx.text(c.x, c.y - 40, "Whoa!", "#fff", 16, 0.8);
        this.tip("marble", "Marbles! Jump over them with a pounce.");
      }
    }
    this.marbles = this.marbles.filter((m) => m.t > 0);
    for (const s of this.smokes) s.t -= dt;
    this.smokes = this.smokes.filter((s) => s.t > 0);
    for (const b of this.world.buildings) if (b.alarm > 0) b.alarm -= dt;
    this.fx.update(dt);
    // music intensity
    const chasing = this.humans.some(
      (h) => h.flag && (h.mode === "flee" || h.mode === "tired") && dist(h, c) < 14 * T,
    );
    Music.setIntensity(chasing ? 1 : this.humans.some((h) => h.flag) ? 0.35 : 0);
    this.updateCamera(rdt);
    this.updateMessages(rdt);
    // end conditions
    if (this.ending > 0) {
      this.ending -= rdt;
      if (this.ending <= 0) this.endShift(this.endWin, this.endWhy);
    } else if (this.trust <= 0) this.endShift(false, "Suspended! City trust hit zero.");
    else if (!this.def.endless && this.clock <= 0) {
      const ok = !this.def.boss && this.caught >= this.def.quota;
      this.endShift(
        ok,
        this.def.boss
          ? "Time's up! The Magpie slipped away."
          : ok
            ? "Clocked out at the bell."
            : `Quota missed: ${this.caught} of ${this.def.quota}.`,
      );
    }
    if (
      !this.def.endless &&
      this.clock < 10 &&
      this.clock > 0 &&
      Math.floor(this.clock) !== Math.floor(this.clock + dt)
    )
      Sound.play("qtick");
    Input.endFrame();
    this.tapAny = false;
  }
  updateMessages(rdt) {
    for (const t of this.toasts) t.t -= rdt;
    this.toasts = this.toasts.filter((t) => t.t > 0);
    if (!this.tipCur && this.tipQ.length) this.tipCur = this.tipQ.shift();
    if (this.tipCur) {
      this.tipCur.t -= rdt;
      if (this.tipCur.t <= 0) this.tipCur = null;
    }
    if (this.banner) {
      this.banner.t += rdt;
      if (this.banner.t > this.banner.m) this.banner = null;
    }
  }
  updateBoss(dt) {
    const w = this.world;
    if (!this.bossH) {
      this.bossT -= dt;
      if (this.bossT <= 0 && w.jewel) {
        // spawn the Magpie far from the cat, on her way to the gem store
        const c = this.cat;
        const t = w.randomPedTile(c.x, c.y, 12 * T, 30 * T);
        const h = new Human(this, (t[0] + 0.5) * T, (t[1] + 0.5) * T, "magpie");
        h.walk = 80;
        h.maxHearts = this.def.hard ? 4 : 3;
        h.hearts = h.maxHearts;
        h.shop = w.jewel;
        h.goTo(w.jewel.door.tx, w.jewel.door.ty);
        h.plan = "toShop";
        this.humans.push(h);
        this.bossH = h;
        this.toast("Tip-off: the Magpie is in town", "#b05aff", "She's heading for the GEMS store");
      }
      return;
    }
    const h = this.bossH;
    if (h.dead) return;
    if (h.mode === "flee" || h.mode === "tired") {
      const c = this.cat,
        d = dist(h, c);
      h.smokeCD -= dt;
      h.marbleCD -= dt;
      if (h.mode === "flee" && d < 3.4 * T && h.smokeCD <= 0) {
        this.smokeBomb(h.x, h.y);
        h.boost = 1.1;
        h.smokeCD = rand(5, 7) - (h.maxHearts - h.hearts);
        h.say(pick(["Poof!", "Catch me if you can!", "Smoke and mirrors!"]), 1.2, "#b05aff");
        this.tip("smoke", "Smoke blocks your sight and slows you. Go around it!");
      }
      if (h.mode === "flee" && d < 8 * T && h.marbleCD <= 0) {
        this.marbles.push({ x: h.x, y: h.y, t: 9, seed: randi(1, 1e5) });
        h.marbleCD = this.def.hard ? rand(2.5, 4) : rand(3.5, 5.5);
      }
    }
  }
  updateCamera(rdt) {
    const c = this.cat;
    if (!c) return;
    let tx = c.x + c.vx * 0.28,
      ty = c.y - 16 + c.vy * 0.28;
    // lean toward the nearest chased suspect
    let best = null,
      bd = 9 * T;
    for (const h of this.humans)
      if (h.flag === 2 && (h.mode === "flee" || h.mode === "tired")) {
        const d = dist(h, c);
        if (d < bd) {
          bd = d;
          best = h;
        }
      }
    if (best) {
      tx = lerp(tx, best.x, 0.3);
      ty = lerp(ty, best.y, 0.3);
    }
    const k = 1 - Math.exp(-rdt * 5);
    this.cam.x = lerp(this.cam.x, tx, k);
    this.cam.y = lerp(this.cam.y, ty, k);
    this.cam.punch = Math.max(0, this.cam.punch - rdt * 0.3);
    const wantZ = this.baseZoom * (this.qte ? 1.25 : this.eyesOn ? 0.92 : 1) + this.cam.punch;
    this.cam.z = lerp(this.cam.z, wantZ, 1 - Math.exp(-rdt * 6));
    const w = this.world,
      hw = this.vw / 2 / this.cam.z,
      hh = this.vh / 2 / this.cam.z;
    this.cam.x = clamp(this.cam.x, Math.min(hw, (w.W * T) / 2), Math.max(w.W * T - hw, (w.W * T) / 2));
    this.cam.y = clamp(this.cam.y, Math.min(hh, (w.H * T) / 2), Math.max(w.H * T - hh, (w.H * T) / 2));
    this.trauma = Math.max(0, this.trauma - rdt * 1.8);
  }
  updateAttract(rdt) {
    if (!this.world) return;
    const dt = Math.min(rdt, 1 / 30);
    this.lightT += dt;
    // a fake cat far away so nobody flees
    if (!this.cat) this.cat = new Cat(this, -9999, -9999);
    this.cat.hidden = 1;
    if (!this.catField) this.catField = this.world.bfs([[1, 1]]);
    for (const h of this.humans) h.update(dt);
    this.humans = this.humans.filter((h) => !h.dead);
    for (const car of this.cars) car.update(dt);
    for (const p of this.pigeons) p.update(dt, this);
    this.fx.update(dt);
    const w = this.world,
      a = this.time * 0.05;
    this.cam.z = this.baseZoom * 0.9;
    this.cam.x = (w.W * T) / 2 + Math.cos(a) * w.W * T * 0.28;
    this.cam.y = (w.H * T) / 2 + Math.sin(a * 1.3) * w.H * T * 0.25;
  }

  /* ---------- flow ---------- */
  pause() {
    this.state = "paused";
    UI.show("pause");
    Music.setIntensity(0);
  }
  resume() {
    this.state = "play";
    UI.hide();
    Input.endFrame();
  }
  endShift(win, why) {
    if (this.state !== "play") return;
    this.state = "results";
    const def = this.def,
      idx = this.shiftIdx;
    let stars = 0;
    if (win) {
      stars = 1;
      if (this.score >= def.stars[0]) stars = 2;
      if (this.score >= def.stars[1]) stars = 3;
    }
    if (def.endless) {
      stars = this.score >= def.stars[1] ? 3 : this.score >= def.stars[0] ? 2 : this.score > 1000 ? 1 : 0;
      win = true;
    }
    const fish = Math.floor(this.score / 45) + this.fishEarned;
    const s = this.save;
    s.fish += fish;
    s.fishTotal = (s.fishTotal || 0) + fish;
    let newBest = false;
    if (def.endless) {
      if (this.score > s.patrolBest) {
        s.patrolBest = this.score;
        newBest = true;
      }
    } else {
      if (win && idx + 1 > s.unlocked - 1 && idx + 1 < SHIFTS.length)
        s.unlocked = Math.max(s.unlocked, idx + 2);
      if (win && idx === SHIFTS.length - 1) s.unlocked = SHIFTS.length;
      if (stars > (s.stars[idx] || 0)) s.stars[idx] = stars;
      if (this.score > (s.best[idx] || 0)) {
        s.best[idx] = this.score;
        newBest = true;
      }
    }
    const earned = [];
    const mission = !!(def.mission && def.mission.test(this, win));
    let missionNow = false;
    if (mission) {
      s.missions = s.missions || {};
      if (!s.missions[idx]) {
        s.missions[idx] = true;
        missionNow = true;
        s.fish += 30;
        s.fishTotal = (s.fishTotal || 0) + 30;
      }
    }
    s.badges = s.badges || {};
    for (const a of ACHIEVEMENTS)
      if (!s.badges[a.id] && a.test(this, win, stars, s)) {
        s.badges[a.id] = true;
        earned.push(a.name);
      }
    this.persist();
    this.result = {
      win,
      why: why || (win ? "Shift complete" : "Shift failed"),
      stars,
      fish,
      newBest,
      earned,
      missionNow,
    };
    Sound.play(win ? "win" : "lose");
    Music.setIntensity(0);
    setTimeout(() => {
      if (this.state === "results") UI.show("results");
    }, 400);
  }

  /* ---------- rendering ---------- */
  render() {
    const g = this.ctx,
      dpr = this.dpr;
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    g.fillStyle = "#2b4a2f";
    g.fillRect(0, 0, this.vw, this.vh);
    if (!this.world) return;
    const z = this.cam.z;
    let sx = 0,
      sy = 0;
    if (this.trauma > 0) {
      const t = this.trauma * this.trauma * 16;
      sx = (Math.sin(this.time * 71) + Math.sin(this.time * 37)) * 0.5 * t;
      sy = (Math.cos(this.time * 63) + Math.sin(this.time * 29)) * 0.5 * t;
    }
    const ox = this.vw / 2 - this.cam.x * z + sx,
      oy = this.vh / 2 - this.cam.y * z + sy;
    g.setTransform(dpr * z, 0, 0, dpr * z, dpr * ox, dpr * oy);
    // sprites are pre-drawn a little sharper than the resting zoom, like the city layer
    Sprites.begin(dpr * this.baseZoom * 1.15);
    // visible world rect
    const vx0 = Math.max(0, Math.floor(this.cam.x - this.vw / 2 / z - 40)),
      vy0 = Math.max(0, Math.floor(this.cam.y - this.vh / 2 / z - 40));
    const vx1 = Math.min(this.cache.width, Math.ceil(this.cam.x + this.vw / 2 / z + 40)),
      vy1 = Math.min(this.cache.height, Math.ceil(this.cam.y + this.vh / 2 / z + 40));
    g.imageSmoothingEnabled = true;
    g.drawImage(this.cache, vx0, vy0, vx1 - vx0, vy1 - vy0, vx0, vy0, vx1 - vx0, vy1 - vy0);
    const inView = (x, y, m = 80) => x > vx0 - m && x < vx1 + m && y > vy0 - m && y < vy1 + m;
    this.drawDecals(g, inView);
    // y-sorted scene
    const list = [];
    for (const h of this.humans) if (!h.inside && inView(h.x, h.y)) list.push({ y: h.y, k: "h", o: h });
    for (const car of this.cars)
      if (inView(car.x, car.y, 100))
        list.push({ y: car.y + (car.lane.axis === "v" ? car.L / 2 : 14), k: "car", o: car });
    for (const p of this.world.tall) if (inView(p.x, p.y, 100)) list.push({ y: p.y, k: "tall", o: p });
    for (const p of this.pigeons) if (inView(p.x, p.y)) list.push({ y: p.y, k: "pg", o: p });
    if (this.cat && this.state !== "title" && this.state !== "menu")
      list.push({ y: this.cat.y, k: "cat", o: this.cat });
    list.sort((a, b) => a.y - b.y);
    const eyes = this.eyesOn;
    for (const it of list) {
      if (it.k === "h") {
        const h = it.o;
        if ((h.flag === 2 || (eyes && h.guilty)) && h.mode !== "booked" && h.mode !== "reform") {
          ell(g, h.x, h.y, 16, 7);
          g.strokeStyle = eyes ? "#ff3a5a" : "#ff4a3a";
          g.lineWidth = 3;
          g.stroke();
        }
        if (eyes && h.guilty && h.mode !== "booked") {
          g.save();
          g.shadowColor = "#ff2a4a";
          g.shadowBlur = 18;
          drawHumanCached(g, h);
          g.restore();
        } else drawHumanCached(g, h);
        if (h.reformed > 0) {
          h.reformed -= 1 / 60;
        }
      } else if (it.k === "car") {
        const c = it.o;
        drawCarCached(g, c, this.night);
        if (c.honk > 0) {
          g.font = '14px "Lilita One"';
          g.fillStyle = "#fff";
          g.strokeStyle = INK;
          g.lineWidth = 3;
          g.textAlign = "center";
          g.strokeText("HONK!", c.x, c.y - 30);
          g.fillText("HONK!", c.x, c.y - 30);
        }
      } else if (it.k === "tall") drawTallPropCached(g, it.o, this);
      else if (it.k === "pg") drawPigeon(g, it.o, this.time);
      else if (it.k === "cat") this.drawCatFull(g);
    }
    this.fx.draw(g, "smoke");
    // smoke clouds (solid feel)
    for (const s of this.smokes) {
      const a = clamp(s.t / 1.2, 0, 1) * 0.55;
      g.globalAlpha = a;
      circ(g, s.x, s.y, s.r);
      g.fillStyle = "#8a86a0";
      g.fill();
      g.globalAlpha = 1;
    }
    this.fx.draw(g, "main");
    this.drawOverheads(g, inView);
    this.fx.drawTexts(g);
    // lighting
    if (this.night) this.drawLighting(ox, oy, z, vx0, vy0, vx1, vy1);
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    const tod = this.def && this.def.tod;
    if (tod === "morning") {
      g.fillStyle = "rgba(255,214,170,0.08)";
      g.fillRect(0, 0, this.vw, this.vh);
    }
    if (tod === "afternoon") {
      g.fillStyle = "rgba(255,160,70,0.1)";
      g.fillRect(0, 0, this.vw, this.vh);
    }
    if (eyes) {
      const grd = g.createRadialGradient(
        this.vw / 2,
        this.vh / 2,
        Math.min(this.vw, this.vh) * 0.25,
        this.vw / 2,
        this.vh / 2,
        Math.max(this.vw, this.vh) * 0.7,
      );
      grd.addColorStop(0, "rgba(40,10,90,0.05)");
      grd.addColorStop(1, "rgba(40,10,90,0.55)");
      g.fillStyle = grd;
      g.fillRect(0, 0, this.vw, this.vh);
    }
    if (this.state === "play" || this.state === "paused" || this.state === "results") {
      this.drawHUD(g);
      if (this.qte) this.drawQTE(g, ox, oy, z);
    }
  }
  drawCatFull(g) {
    const c = this.cat;
    for (const t of c.trail) {
      g.globalAlpha = t.l * 1.6;
      ell(g, t.x, t.y - 10, 10, 6);
      g.fillStyle = c.zoom > 0 ? `hsl(${(this.time * 500) % 360},90%,65%)` : "#ffd9a8";
      g.fill();
    }
    g.globalAlpha = 1;
    // pounce cooldown ring and stamina arc
    if (c.pcd > 0 && c.state === "move") {
      g.beginPath();
      g.arc(c.x, c.y, 17, -Math.PI / 2, -Math.PI / 2 + TAU * (1 - c.pcd / this.stats.pcd));
      g.strokeStyle = "rgba(255,255,255,0.7)";
      g.lineWidth = 2.5;
      g.stroke();
    }
    if (c.hidden) drawHiddenCat(g, c, this.time, c.hidden);
    else drawCat(g, c, this.time);
    if (c.stamina < 0.99 && !c.hidden) {
      const x = c.x + 22,
        y = c.y - 30;
      g.beginPath();
      g.arc(x, y, 7, 0, TAU);
      g.fillStyle = "rgba(29,27,46,0.55)";
      g.fill();
      g.beginPath();
      g.moveTo(x, y);
      g.arc(x, y, 6, -Math.PI / 2, -Math.PI / 2 + TAU * c.stamina);
      g.closePath();
      g.fillStyle = c.exhausted ? "#ff6a4a" : "#7ae87a";
      g.fill();
    }
    if (c.dizzy > 0)
      for (let i = 0; i < 3; i++) {
        const a = this.time * 6 + (i * TAU) / 3;
        star(g, c.x + Math.cos(a) * 12, c.y - 40 + Math.sin(a) * 4, 4, 1.8);
        blob(g, "#ffd23f", 1);
      }
  }
  drawDecals(g, inView) {
    // graffiti on facades
    for (const gr of this.graffiti) {
      const x = gr.tx * T,
        y = (gr.ty + 1) * T - FH + 16;
      if (!inView(x, y)) continue;
      const r = mulberry32(gr.seed);
      g.save();
      g.beginPath();
      g.rect(x - 4, y - 6, T + 8, 46);
      g.clip();
      g.lineCap = "round";
      g.lineJoin = "round";
      const n = 5,
        shown = gr.p * n;
      const pts = [];
      for (let i = 0; i <= n; i++) pts.push([x + 4 + (i * (T - 8)) / n, y + 8 + r() * 22]);
      for (const [lw, col] of [
        [8, INK],
        [5, gr.col],
      ]) {
        g.strokeStyle = col;
        g.lineWidth = lw;
        g.beginPath();
        g.moveTo(pts[0][0], pts[0][1]);
        for (let i = 1; i <= Math.ceil(shown) && i <= n; i++) {
          const f = Math.min(1, shown - (i - 1));
          const [px, py] = pts[i - 1],
            [qx, qy] = pts[i];
          g.quadraticCurveTo(
            px + (qx - px) * 0.5,
            py - 16 * (i % 2 ? 1 : -0.4),
            px + (qx - px) * f,
            py + (qy - py) * f,
          );
        }
        g.stroke();
      }
      if (gr.p >= 1) {
        star(g, x + T - 10, y + 6, 6, 2.5);
        blob(g, "#ffffff", 1.2);
      }
      g.restore();
    }
    // shop alarms
    for (const b of this.world.buildings)
      if (b.alarm > 0) {
        const x = (b.door.tx + 0.5) * T,
          y = (b.y + b.h) * T - FH + 4;
        if (!inView(x, y)) continue;
        const on = Math.floor(this.time * 6) % 2;
        circ(g, x, y, 7);
        blob(g, on ? "#ff3a2a" : "#7a1a1a", 1.5);
        if (on) {
          g.globalAlpha = 0.35;
          circ(g, x, y, 22);
          g.fillStyle = "#ff3a2a";
          g.fill();
          g.globalAlpha = 1;
        }
      }
    for (const l of this.litter) if (inView(l.x, l.y)) drawLitter(g, l);
    for (const m of this.marbles)
      if (inView(m.x, m.y)) {
        const r = mulberry32(m.seed);
        for (let i = 0; i < 9; i++) {
          const a = r() * TAU,
            d = r() * 22;
          circ(g, m.x + Math.cos(a) * d, m.y + Math.sin(a) * d * 0.7, 3.2);
          blob(g, ["#7ad0ff", "#ff7ab0", "#b4ff7a", "#ffd23f"][i % 4], 1);
          circ(g, m.x + Math.cos(a) * d - 1, m.y + Math.sin(a) * d * 0.7 - 1, 1);
          g.fillStyle = "#fff";
          g.fill();
        }
      }
    for (const p of this.pickups) {
      if (!inView(p.x, p.y)) continue;
      const bob = Math.sin(this.time * 4 + p.x) * 3;
      ell(g, p.x, p.y + 6, 9, 3.5);
      g.fillStyle = "rgba(25,20,50,0.25)";
      g.fill();
      if (p.k === "fish") drawFish(g, p.x, p.y - 6 + bob, 0.9, "#ff9a5a", Math.sin(this.time * 3) * 0.2);
      else if (p.k === "coin") {
        circ(g, p.x, p.y - 6 + bob, 7);
        blob(g, "#ffd23f", 1.5);
        g.fillStyle = "#b8860b";
        g.font = "bold 9px sans-serif";
        g.textAlign = "center";
        g.textBaseline = "middle";
        g.fillText("$", p.x, p.y - 5 + bob);
      } else if (p.k === "gem") {
        star(g, p.x, p.y - 8 + bob, 10, 4, 4);
        blob(g, "#a7e8ff", 1.6);
      } else if (p.k === "catnip") {
        g.save();
        g.translate(p.x, p.y - 8 + bob);
        for (let i = 0; i < 5; i++) {
          g.save();
          g.rotate((i * TAU) / 5 + this.time);
          ell(g, 0, -7, 4, 7);
          blob(g, "#5fd06a", 1.3);
          g.restore();
        }
        circ(g, 0, 0, 3.5);
        blob(g, "#c8ff9a", 1);
        g.restore();
        g.globalAlpha = 0.3 + Math.sin(this.time * 6) * 0.15;
        circ(g, p.x, p.y - 8, 20);
        g.fillStyle = "#9aff9a";
        g.fill();
        g.globalAlpha = 1;
      }
    }
    // report search circles
    for (const h of this.humans)
      if (h.flag === 1 && h.ping && !h.dead && h.mode !== "booked") {
        const p = h.ping;
        g.save();
        g.setLineDash([10, 8]);
        g.lineDashOffset = -this.time * 30;
        circ(g, p.x, p.y, p.r);
        g.strokeStyle = "rgba(255,154,42,0.9)";
        g.lineWidth = 3;
        g.stroke();
        g.globalAlpha = 0.08 + Math.sin(this.time * 4) * 0.04;
        g.fillStyle = "#ff9a2a";
        g.fill();
        g.restore();
        g.font = '14px "Lilita One"';
        g.textAlign = "center";
        g.fillStyle = "#ff9a2a";
        g.strokeStyle = INK;
        g.lineWidth = 3;
        g.strokeText("?", p.x, p.y);
        g.fillText("?", p.x, p.y);
      }
  }
  drawOverheads(g, inView) {
    for (const h of this.humans) {
      if (h.inside || !inView(h.x, h.y)) continue;
      const top = h.y - 54 * (h.look.s || 1) - (h.hop || 0);
      // awareness meter
      if (
        h.isOffender() &&
        h.mode !== "booked" &&
        h.mode !== "reform" &&
        h.mode !== "flee" &&
        h.mode !== "tired" &&
        h.mode !== "held" &&
        h.aware > 0.05 &&
        !(h.mode === "stunned")
      ) {
        const a = Math.min(1, h.aware);
        circ(g, h.x, top - 6, 9);
        g.fillStyle = "rgba(29,27,46,0.75)";
        g.fill();
        g.beginPath();
        g.moveTo(h.x, top - 6);
        g.arc(h.x, top - 6, 8, -Math.PI / 2, -Math.PI / 2 + TAU * a);
        g.closePath();
        g.fillStyle = a > 0.75 ? "#ff4a3a" : a > 0.45 ? "#ff9a2a" : "#ffd23f";
        g.fill();
        g.font = '13px "Lilita One"';
        g.textAlign = "center";
        g.textBaseline = "middle";
        g.fillStyle = "#fff";
        g.fillText(a >= 1 ? "!" : "?", h.x, top - 5);
      }
      // flagged marker
      if (h.flag === 2 && h.mode !== "booked" && h.mode !== "reform" && h.mode !== "held") {
        const b = Math.abs(Math.sin(this.time * 6)) * 5;
        g.save();
        g.translate(h.x, top - 10 - b);
        g.beginPath();
        g.moveTo(0, 8);
        g.lineTo(-9, -6);
        g.lineTo(9, -6);
        g.closePath();
        blob(g, "#ff4a3a", 2);
        g.fillStyle = "#fff";
        g.font = '12px "Lilita One"';
        g.textAlign = "center";
        g.textBaseline = "middle";
        g.fillText("!", 0, -1);
        g.restore();
      }
      if (h.mode === "stunned" || (h.mode === "tired" && h.role !== "civ")) {
        for (let i = 0; i < 3; i++) {
          const a = this.time * 5 + (i * TAU) / 3;
          star(g, h.x + Math.cos(a) * 12, top + 4 + Math.sin(a) * 4, 3.5, 1.5);
          blob(g, h.mode === "stunned" ? "#7ae8ff" : "#ffd23f", 1);
        }
      }
      if (h.mode === "booked") {
        // paw-cuffs
        g.save();
        g.translate(h.x, h.y - 26);
        g.strokeStyle = "#c8ccd8";
        g.lineWidth = 3;
        circ(g, -5, 0, 4);
        g.stroke();
        circ(g, 5, 0, 4);
        g.stroke();
        g.restore();
      }
      if (h.bubble) this.drawBubble(g, h.x, top - (h.flag === 2 ? 28 : 14), h.bubble);
    }
    // cat speech
    if (this.cat && this.cat.bubble) this.drawBubble(g, this.cat.x, this.cat.y - 50, this.cat.bubble);
  }
  drawBubble(g, x, y, b) {
    g.font = "700 12px Nunito, sans-serif";
    const w = g.measureText(b.text).width + 14,
      h = 20;
    const a = Math.min(1, b.t * 4);
    g.globalAlpha = a;
    rr(g, x - w / 2, y - h, w, h, 8);
    blob(g, "#ffffff", 1.6);
    g.beginPath();
    g.moveTo(x - 4, y - 1);
    g.lineTo(x, y + 5);
    g.lineTo(x + 4, y - 1);
    g.fillStyle = "#fff";
    g.fill();
    g.strokeStyle = INK;
    g.lineWidth = 1.6;
    g.beginPath();
    g.moveTo(x - 4, y);
    g.lineTo(x, y + 5);
    g.lineTo(x + 4, y);
    g.stroke();
    g.fillStyle = b.col || INK;
    g.textAlign = "center";
    g.textBaseline = "middle";
    g.fillText(b.text, x, y - h / 2 + 0.5);
    g.globalAlpha = 1;
  }
  drawLighting(ox, oy, z, vx0, vy0, vx1, vy1) {
    const L = this.light,
      lg = this.lctx,
      s = this.dpr / 3;
    lg.setTransform(1, 0, 0, 1, 0, 0);
    lg.globalCompositeOperation = "source-over";
    lg.fillStyle = "rgba(10,12,38,0.7)";
    lg.fillRect(0, 0, L.width, L.height);
    lg.globalCompositeOperation = "destination-out";
    lg.setTransform(s * z, 0, 0, s * z, s * ox, s * oy);
    if (!this.holeSprite) {
      const hs = document.createElement("canvas");
      hs.width = hs.height = 128;
      const hg = hs.getContext("2d");
      const gr = hg.createRadialGradient(64, 64, 0, 64, 64, 64);
      gr.addColorStop(0, "rgba(0,0,0,1)");
      gr.addColorStop(0.6, "rgba(0,0,0,0.6)");
      gr.addColorStop(1, "rgba(0,0,0,0)");
      hg.fillStyle = gr;
      hg.fillRect(0, 0, 128, 128);
      this.holeSprite = hs;
    }
    const HS = this.holeSprite;
    const hole = (x, y, r, a = 1) => {
      lg.globalAlpha = a;
      lg.drawImage(HS, x - r, y - r, r * 2, r * 2);
    };
    const vis = (x, y, m) => x > vx0 - m && x < vx1 + m && y > vy0 - m && y < vy1 + m;
    for (const l of this.world.lamps) if (vis(l.x, l.y, 140)) hole(l.x, l.y - 10, 125, 0.95);
    for (const w of this.world.windows) if (w.lit && vis(w.x, w.y, 60)) hole(w.x, w.y + 20, 42, 0.6);
    for (const car of this.cars)
      if (vis(car.x, car.y, 160)) {
        const fx = car.x + Math.cos(car.ang) * 70,
          fy = car.y + Math.sin(car.ang) * 70;
        hole(fx, fy, 70, 0.8);
        hole(car.x, car.y, 36, 0.5);
      }
    for (const b of this.world.buildings)
      if (b.alarm > 0 && vis(b.x * T, b.y * T, 200)) hole((b.door.tx + 0.5) * T, (b.y + b.h) * T, 80, 0.7);
    for (const f of this.world.fountains) if (vis(f.x, f.y, 80)) hole(f.x, f.y, 60, 0.5);
    const c = this.cat;
    hole(c.x, c.y - 10, this.eyesOn ? 320 : 150, this.eyesOn ? 0.95 : 0.8);
    for (const h of this.humans)
      if (h.flag === 2 && !h.inside && vis(h.x, h.y, 60)) hole(h.x, h.y - 20, 60, 0.75);
    lg.globalAlpha = 1;
    const g = this.ctx;
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.drawImage(L, 0, 0, this.cv.width, this.cv.height);
    // additive glows
    g.setTransform(this.dpr * z, 0, 0, this.dpr * z, this.dpr * ox, this.dpr * oy);
    g.globalCompositeOperation = "lighter";
    if (!this.glowSprite) {
      const gs = document.createElement("canvas");
      gs.width = gs.height = 64;
      const gg = gs.getContext("2d");
      const gr = gg.createRadialGradient(32, 32, 0, 32, 32, 32);
      gr.addColorStop(0, "rgba(255,230,150,0.55)");
      gr.addColorStop(1, "rgba(255,230,150,0)");
      gg.fillStyle = gr;
      gg.fillRect(0, 0, 64, 64);
      this.glowSprite = gs;
    }
    for (const l of this.world.lamps)
      if (vis(l.x, l.y, 60)) g.drawImage(this.glowSprite, l.x - 26, l.y - 80, 52, 52);
    g.globalCompositeOperation = "source-over";
  }

  drawHUD(g) {
    const W = this.vw,
      H = this.vh,
      def = this.def,
      m = this.mobile;
    const pad = m ? 8 : 14;
    const panel = (x, y, w, h, col = "rgba(255,255,255,0.94)") => {
      rr(g, x + 3, y + 4, w, h, 12);
      g.fillStyle = "rgba(29,27,46,0.35)";
      g.fill();
      rr(g, x, y, w, h, 12);
      blob(g, col, 2.5);
    };
    g.textBaseline = "middle";
    // timer / shift
    const tw = m ? 112 : 150;
    panel(pad, pad, tw, m ? 50 : 62);
    g.fillStyle = "#5a5a78";
    g.font = `700 ${m ? 11 : 12}px Nunito, sans-serif`;
    g.textAlign = "left";
    g.fillText(def.name, pad + 12, pad + (m ? 13 : 15));
    const t = Math.max(0, this.clock);
    const ts = def.endless
      ? `${Math.floor(t / 60)}:${String(Math.floor(t % 60)).padStart(2, "0")}`
      : `${Math.floor(t / 60)}:${String(Math.floor(t % 60)).padStart(2, "0")}`;
    const low = !def.endless && t < 30;
    g.font = `${m ? 24 : 30}px "Lilita One", sans-serif`;
    g.fillStyle = low ? (Math.floor(this.time * 4) % 2 ? "#ff3a2a" : INK) : INK;
    g.fillText(ts, pad + 12, pad + (m ? 34 : 42));
    // trust bar
    const ty = pad + (m ? 58 : 72);
    panel(pad, ty, tw, m ? 24 : 28);
    g.save();
    g.translate(pad + 16, ty + (m ? 12 : 14));
    g.scale(0.9, 0.9);
    g.beginPath();
    g.moveTo(0, 5);
    g.bezierCurveTo(-9, -2, -4, -9, 0, -4);
    g.bezierCurveTo(4, -9, 9, -2, 0, 5);
    blob(g, "#ff5a7a", 1.5);
    g.restore();
    rr(g, pad + 28, ty + 7, tw - 40, m ? 10 : 13, 5);
    g.fillStyle = "#e4e0ee";
    g.fill();
    rr(g, pad + 28, ty + 7, (tw - 40) * clamp(this.trust / 100, 0, 1), m ? 10 : 13, 5);
    g.fillStyle = this.trust > 50 ? "#3ad07a" : this.trust > 25 ? "#ffb02a" : "#ff3a2a";
    g.fill();
    rr(g, pad + 28, ty + 7, tw - 40, m ? 10 : 13, 5);
    g.strokeStyle = INK;
    g.lineWidth = 1.5;
    g.stroke();
    // quota
    if (!def.endless && m) {
      // compact quota panel under the trust bar on phones
      const qy = ty + 32;
      panel(pad, qy, tw, 28, def.boss ? "#efe6ff" : this.quotaMet ? "#fff3b0" : undefined);
      g.textAlign = "left";
      g.font = '14px "Lilita One", sans-serif';
      if (def.boss) {
        const h = this.bossH;
        g.fillStyle = "#5a2a8a";
        g.fillText("MAGPIE", pad + 10, qy + 14);
        if (h)
          for (let i = 0; i < (h.maxHearts || 3); i++) {
            star(g, pad + tw - 16 - i * 16, qy + 14, 6.5, 2.8, 4);
            blob(g, i < h.hearts ? "#b05aff" : "#d8d0e8", 1.3);
          }
      } else {
        this.drawPaw(g, pad + 18, qy + 14, 8, true);
        g.fillStyle = INK;
        g.fillText(`${this.caught} / ${def.quota} caught`, pad + 32, qy + 15);
      }
      if (this.quotaMet && !def.boss) {
        const bw = 120,
          bx = W / 2 - bw / 2,
          by = pad + 4;
        rr(g, bx, by, bw, 30, 10);
        blob(g, "#3ad07a", 2);
        g.font = '13px "Lilita One"';
        g.fillStyle = "#fff";
        g.textAlign = "center";
        g.fillText("Clock out", W / 2, by + 15);
        this.clockBtn = { x: bx, y: by, w: bw, h: 30 };
      }
    } else if (!def.endless) {
      const qw = def.boss ? (m ? 170 : 230) : Math.min(W - 2 * tw - 4 * pad, (m ? 22 : 30) * def.quota + 120);
      const qx = W / 2 - qw / 2;
      if (!def.boss) {
        panel(qx, pad, qw, m ? 40 : 48, this.quotaMet ? "#fff3b0" : undefined);
        g.font = `${m ? 13 : 16}px "Lilita One", sans-serif`;
        g.fillStyle = INK;
        g.textAlign = "left";
        g.fillText("CAUGHT", qx + 12, pad + (m ? 20 : 24));
        const ps = m ? 18 : 24;
        for (let i = 0; i < def.quota; i++)
          this.drawPaw(g, qx + (m ? 76 : 92) + i * ps, pad + (m ? 20 : 24), ps * 0.42, i < this.caught);
        if (this.caught > def.quota) {
          g.textAlign = "right";
          g.fillText("+" + (this.caught - def.quota), qx + qw - 10, pad + (m ? 20 : 24));
        }
      } else {
        const h = this.bossH;
        panel(qx, pad, qw, m ? 40 : 48, "#efe6ff");
        g.font = `${m ? 13 : 16}px "Lilita One", sans-serif`;
        g.fillStyle = "#5a2a8a";
        g.textAlign = "left";
        g.fillText(
          h
            ? h.mode === "inside"
              ? "THE MAGPIE: inside!"
              : h.guilty
                ? "THE MAGPIE"
                : "THE MAGPIE: casing"
            : "Awaiting tip-off...",
          qx + 12,
          pad + (m ? 20 : 24),
        );
        if (h)
          for (let i = 0; i < (h.maxHearts || 3); i++) {
            star(g, qx + qw - 22 - i * (m ? 18 : 22), pad + (m ? 20 : 24), m ? 7 : 9, m ? 3 : 4, 4);
            blob(g, i < h.hearts ? "#b05aff" : "#d8d0e8", 1.5);
          }
      }
      if (this.quotaMet && !def.boss) {
        // clock-out hint
        const bw = m ? 120 : 160,
          bx = W / 2 - bw / 2,
          by = pad + (m ? 46 : 56);
        rr(g, bx, by, bw, m ? 24 : 26, 10);
        blob(g, "#3ad07a", 2);
        g.font = `${m ? 12 : 14}px "Lilita One"`;
        g.fillStyle = "#fff";
        g.textAlign = "center";
        g.fillText(Input.usingTouch ? "Tap to clock out" : "Enter: clock out", W / 2, by + (m ? 12 : 13));
        this.clockBtn = { x: bx, y: by, w: bw, h: m ? 24 : 26 };
      }
    }
    // score / combo
    const sw = m ? 118 : 160;
    panel(W - pad - sw, pad, sw, m ? 50 : 62);
    g.textAlign = "right";
    g.fillStyle = "#5a5a78";
    g.font = `700 ${m ? 11 : 12}px Nunito, sans-serif`;
    g.fillText("SCORE", W - pad - 12, pad + (m ? 13 : 15));
    g.font = `${m ? 22 : 28}px "Lilita One", sans-serif`;
    g.fillStyle = INK;
    g.fillText(String(this.score), W - pad - 12, pad + (m ? 34 : 42));
    const cw = this.stats.combo,
      since = this.elapsed - this.lastCatch;
    if (this.combo > 1 && since < cw) {
      const mult = Math.min(4, 1 + 0.5 * (this.combo - 1));
      g.textAlign = "left";
      g.fillStyle = "#ff4aa0";
      g.font = `${m ? 13 : 15}px "Lilita One"`;
      g.fillText("x" + mult.toFixed(1), W - pad - sw + 10, pad + (m ? 13 : 15));
      rr(g, W - pad - sw + 10, pad + (m ? 44 : 54), (sw - 20) * (1 - since / cw), 4, 2);
      g.fillStyle = "#ff4aa0";
      g.fill();
    }
    // minimap
    this.drawMinimap(g, W - pad - (m ? 118 : 160), pad + (m ? 58 : 72), m ? 118 : 160);
    // fish counter
    g.font = `${m ? 12 : 14}px "Lilita One"`;
    g.textAlign = "right";
    g.fillStyle = "#fff";
    g.strokeStyle = INK;
    g.lineWidth = 3;
    // abilities (desktop)
    if (!Input.usingTouch) this.drawAbilities(g, W, H);
    // toasts
    let yy = m ? pad + 132 : pad + 64 + (this.quotaMet && !def.boss ? 32 : 0);
    for (const t of this.toasts) {
      const a = Math.min(1, t.t * 3, (3.4 - t.t) * 6);
      g.globalAlpha = clamp(a, 0, 1);
      g.font = `${m ? 14 : 17}px "Lilita One"`;
      const w1 = g.measureText(t.text).width;
      g.font = `700 ${m ? 11 : 12}px Nunito`;
      const w2 = t.sub ? g.measureText(t.sub).width : 0;
      const w = Math.max(w1, w2) + 30,
        h = t.sub ? (m ? 40 : 46) : m ? 26 : 30;
      rr(g, W / 2 - w / 2, yy, w, h, 10);
      blob(g, "rgba(29,27,46,0.88)", 0);
      g.fillStyle = t.col;
      g.fillRect(W / 2 - w / 2 + 6, yy + 7, 4, h - 14);
      g.textAlign = "center";
      g.fillStyle = t.col;
      g.font = `${m ? 14 : 17}px "Lilita One"`;
      g.fillText(t.text, W / 2 + 4, yy + (m ? 13 : 15));
      if (t.sub) {
        g.fillStyle = "#d8d4ea";
        g.font = `700 ${m ? 11 : 12}px Nunito`;
        g.fillText(t.sub, W / 2 + 4, yy + (m ? 30 : 33));
      }
      yy += h + 6;
      g.globalAlpha = 1;
    }
    // tip
    if (this.tipCur) {
      const tp = this.tipCur,
        a = clamp(Math.min(tp.t * 2, (6.5 - tp.t) * 4), 0, 1);
      g.globalAlpha = a;
      g.font = `700 ${m ? 13 : 15}px Nunito`;
      const maxW = Math.min(W - 40, 560);
      const lines = this.wrap(g, tp.text, maxW - 60);
      const h = 18 * lines.length + 20,
        w = Math.min(maxW, Math.max(...lines.map((l) => g.measureText(l).width)) + 64);
      const by = H - (Input.usingTouch ? 200 : 110) - h;
      rr(g, W / 2 - w / 2, by, w, h, 12);
      blob(g, "#fff8d6", 2.5);
      g.save();
      g.translate(W / 2 - w / 2 + 22, by + h / 2);
      this.drawPaw(g, 0, 0, 9, true);
      g.restore();
      g.fillStyle = INK;
      g.textAlign = "left";
      lines.forEach((l, i) => g.fillText(l, W / 2 - w / 2 + 42, by + 19 + i * 18));
      g.globalAlpha = 1;
    }
    // offscreen arrows to flagged suspects
    this.drawArrows(g);
    // banner
    if (this.banner) {
      const b = this.banner,
        k = b.t / b.m;
      const sc = k < 0.15 ? easeOutBack(k / 0.15) : k > 0.85 ? 1 - ((k - 0.85) / 0.15) * 0.3 : 1;
      g.globalAlpha = k > 0.85 ? (1 - k) / 0.15 : 1;
      g.save();
      g.translate(W / 2, H * 0.38);
      g.scale(sc, sc);
      g.rotate(-0.03);
      g.font = `${m ? 40 : 64}px "Lilita One", sans-serif`;
      g.textAlign = "center";
      g.lineWidth = m ? 8 : 12;
      g.strokeStyle = INK;
      g.lineJoin = "round";
      g.strokeText(b.text, 0, 0);
      g.fillStyle = "#ffd23f";
      g.fillText(b.text, 0, 0);
      if (b.sub) {
        g.font = `${m ? 16 : 22}px "Lilita One"`;
        g.lineWidth = 6;
        g.strokeText(b.sub, 0, m ? 36 : 52);
        g.fillStyle = "#fff";
        g.fillText(b.sub, 0, m ? 36 : 52);
      }
      g.restore();
      g.globalAlpha = 1;
    }
  }
  wrap(g, text, maxW) {
    const words = text.split(" "),
      lines = [];
    let cur = "";
    for (const w of words) {
      const t = cur ? cur + " " + w : w;
      if (g.measureText(t).width > maxW && cur) {
        lines.push(cur);
        cur = w;
      } else cur = t;
    }
    if (cur) lines.push(cur);
    return lines;
  }
  drawPaw(g, x, y, r, filled) {
    const col = filled ? "#ff8a3a" : "#e4e0ee";
    ell(g, x, y + r * 0.35, r * 0.62, r * 0.5);
    blob(g, col, 1.4);
    for (const [dx, dy] of [
      [-0.6, -0.35],
      [-0.22, -0.72],
      [0.22, -0.72],
      [0.6, -0.35],
    ]) {
      circ(g, x + dx * r, y + dy * r, r * 0.24);
      blob(g, col, 1.2);
    }
  }
  drawAbilities(g, W, H) {
    const c = this.cat,
      S = this.stats;
    const items = [
      { key: "SPACE", label: "Pounce", v: c.pcd > 0 ? 1 - c.pcd / S.pcd : 1, col: "#ff8a3a" },
      { key: "E", label: "Meow", v: c.mcd > 0 ? 1 - c.mcd / S.mcd : 1, col: "#7ae8ff" },
      { key: "Q", label: "Cat Eyes", v: c.focus, col: "#b05aff", bar: true },
      { key: "SHIFT", label: "Sprint", v: c.stamina, col: c.exhausted ? "#ff4a3a" : "#3ad07a", bar: true },
      { key: "C", label: "Sneak", v: c.sneak ? 1 : 0, col: "#5a7cff", toggle: true },
    ];
    const bw = 92,
      gap = 8,
      total = items.length * bw + (items.length - 1) * gap;
    let x = W / 2 - total / 2;
    const y = H - 64;
    for (const it of items) {
      const ready = it.bar || it.toggle ? true : it.v >= 1;
      rr(g, x + 2, y + 4, bw, 50, 10);
      g.fillStyle = "rgba(29,27,46,0.35)";
      g.fill();
      rr(g, x, y, bw, 50, 10);
      blob(g, it.toggle && it.v ? "#dfe6ff" : ready ? "#ffffff" : "#e8e6f0", 2.2);
      rr(g, x + 6, y + 38, bw - 12, 6, 3);
      g.fillStyle = "#e4e0ee";
      g.fill();
      rr(g, x + 6, y + 38, (bw - 12) * clamp(it.v, 0, 1), 6, 3);
      g.fillStyle = it.col;
      g.fill();
      g.textAlign = "center";
      g.fillStyle = INK;
      g.font = '15px "Lilita One"';
      g.fillText(it.label, x + bw / 2, y + 26);
      g.font = "800 10px Nunito";
      g.fillStyle = "#6a6a88";
      g.fillText(it.key, x + bw / 2, y + 11);
      x += bw + gap;
    }
  }
  drawArrows(g) {
    const W = this.vw,
      H = this.vh,
      z = this.cam.z,
      m = 36;
    for (const h of this.humans) {
      if (h.dead || h.inside || !h.flag || h.mode === "booked" || h.mode === "reform" || h.mode === "held")
        continue;
      const tx = h.flag === 2 ? h.x : h.ping.x,
        ty = h.flag === 2 ? h.y - 20 : h.ping.y;
      const sx = (tx - this.cam.x) * z + W / 2,
        sy = (ty - this.cam.y) * z + H / 2;
      if (sx > m && sx < W - m && sy > m + 60 && sy < H - m) continue;
      const ang = Math.atan2(sy - H / 2, sx - W / 2);
      const ex = clamp(sx, m, W - m),
        ey = clamp(sy, m + 70, H - m - (Input.usingTouch ? 150 : 70));
      const col = h.role === "magpie" ? "#b05aff" : h.flag === 2 ? "#ff4a3a" : "#ff9a2a";
      g.save();
      g.translate(ex, ey);
      circ(g, 0, 0, 15);
      blob(g, col, 2.5);
      g.rotate(ang);
      g.beginPath();
      g.moveTo(24, 0);
      g.lineTo(14, -8);
      g.lineTo(14, 8);
      g.closePath();
      blob(g, col, 2);
      g.restore();
      g.font = '15px "Lilita One"';
      g.fillStyle = "#fff";
      g.textAlign = "center";
      g.textBaseline = "middle";
      g.fillText(h.flag === 2 ? "!" : "?", ex, ey + 1);
      const d = Math.round(dist(h, this.cat) / T);
      g.font = "800 10px Nunito";
      g.fillStyle = INK;
      g.strokeStyle = "#fff";
      g.lineWidth = 3;
      g.strokeText(d + "m", ex, ey + 24);
      g.fillText(d + "m", ex, ey + 24);
    }
  }
  renderMinimap() {
    const w = this.world,
      c = document.createElement("canvas");
    c.width = w.W * 3;
    c.height = w.H * 3;
    const g = c.getContext("2d");
    const col = {
      [TL.WALL]: "#2f5a33",
      [TL.SIDE]: "#d8d2c4",
      [TL.ROAD]: "#5a5f6a",
      [TL.ISECT]: "#5a5f6a",
      [TL.CROSS]: "#8a8f9a",
      [TL.GRASS]: "#79b65c",
      [TL.PLAZA]: "#e3cfae",
      [TL.ALLEY]: "#8a847e",
      [TL.BLDG]: "#a9705a",
      [TL.WATER]: "#3f8fc8",
      [TL.PATH]: "#e6d2a3",
      [TL.PIER]: "#b5804e",
      [TL.LOT]: "#6a6f78",
    };
    for (let y = 0; y < w.H; y++)
      for (let x = 0; x < w.W; x++) {
        g.fillStyle = col[w.tile(x, y)] || "#000";
        g.fillRect(x * 3, y * 3, 3, 3);
      }
    for (const b of w.buildings) {
      g.fillStyle =
        b.kind === "jewel"
          ? "#b05aff"
          : b.kind === "shop" || b.kind === "fish" || b.kind === "bank"
            ? "#c98a5a"
            : "#9a6a5a";
      g.fillRect(b.x * 3, b.y * 3, b.w * 3, b.h * 3);
    }
    return c;
  }
  drawMinimap(g, x, y, wpx) {
    const mm = this.minimap,
      s = wpx / mm.width,
      hpx = mm.height * s;
    rr(g, x + 3, y + 4, wpx, hpx, 8);
    g.fillStyle = "rgba(29,27,46,0.35)";
    g.fill();
    g.save();
    rr(g, x, y, wpx, hpx, 8);
    g.clip();
    g.globalAlpha = 0.92;
    g.drawImage(mm, x, y, wpx, hpx);
    g.globalAlpha = 1;
    if (this.night) {
      g.fillStyle = "rgba(10,12,38,0.35)";
      g.fillRect(x, y, wpx, hpx);
    }
    const k = (s * 3) / T;
    // view rect
    const z = this.cam.z;
    g.strokeStyle = "rgba(255,255,255,0.8)";
    g.lineWidth = 1;
    g.strokeRect(
      x + (this.cam.x - this.vw / 2 / z) * k,
      y + (this.cam.y - this.vh / 2 / z) * k,
      (this.vw / z) * k,
      (this.vh / z) * k,
    );
    for (const h of this.humans) {
      if (h.dead || h.inside || h.mode === "booked" || h.mode === "reform") continue;
      if (h.flag === 1 && h.ping) {
        circ(g, x + h.ping.x * k, y + h.ping.y * k, h.ping.r * k);
        g.fillStyle = "rgba(255,154,42,0.35)";
        g.fill();
        g.strokeStyle = "#ff9a2a";
        g.lineWidth = 1.2;
        g.stroke();
      }
      if (h.flag === 2 || (this.eyesOn && h.guilty && dist(h, this.cat) < this.sightR())) {
        const on = Math.floor(this.time * 5) % 2 || h.role === "magpie";
        circ(g, x + h.x * k, y + h.y * k, h.role === "magpie" ? 4 : 3);
        g.fillStyle = on ? (h.role === "magpie" ? "#b05aff" : "#ff3a2a") : "#fff";
        g.fill();
      }
    }
    for (const p of this.pickups)
      if (p.k === "catnip") {
        circ(g, x + p.x * k, y + p.y * k, 2.5);
        g.fillStyle = "#5fd06a";
        g.fill();
      }
    if (this.def.boss && this.world.jewel && !(this.bossH && this.bossH.guilty)) {
      const j = this.world.jewel;
      star(g, x + (j.x + j.w / 2) * T * k, y + (j.y + j.h / 2) * T * k, 5, 2, 4);
      blob(g, "#b05aff", 1);
    }
    const c = this.cat;
    circ(g, x + c.x * k, y + c.y * k, 3.5);
    blob(g, "#ffd23f", 1.5);
    g.restore();
    rr(g, x, y, wpx, hpx, 8);
    g.strokeStyle = INK;
    g.lineWidth = 2.5;
    g.stroke();
  }
  drawQTE(g, ox, oy, z) {
    const q = this.qte,
      h = q.h;
    const cx = h.x * z + ox,
      cy = (h.y - 26) * z + oy;
    const R = 58;
    g.save();
    g.translate(cx, cy);
    g.fillStyle = "rgba(29,27,46,0.55)";
    circ(g, 0, 0, R + 16);
    g.fill();
    g.lineWidth = 12;
    g.strokeStyle = "#e4e0ee";
    circ(g, 0, 0, R);
    g.stroke();
    g.beginPath();
    g.arc(0, 0, R, q.zone - q.size / 2, q.zone + q.size / 2);
    g.strokeStyle = "#ffd23f";
    g.lineWidth = 14;
    g.stroke();
    g.beginPath();
    g.arc(0, 0, R, q.zone - q.size / 6, q.zone + q.size / 6);
    g.strokeStyle = "#ff8a3a";
    g.lineWidth = 14;
    g.stroke();
    g.lineWidth = 2.5;
    g.strokeStyle = INK;
    circ(g, 0, 0, R + 7);
    g.stroke();
    circ(g, 0, 0, R - 7);
    g.stroke();
    g.save();
    g.rotate(q.ang);
    g.beginPath();
    g.moveTo(R - 18, 0);
    g.lineTo(R + 14, -5);
    g.lineTo(R + 14, 5);
    g.closePath();
    blob(g, "#ffffff", 2);
    g.restore();
    for (let i = 0; i < q.need; i++) {
      circ(g, (i - (q.need - 1) / 2) * 16, R + 30, 6);
      blob(g, i < q.hits ? "#3ad07a" : "#ffffff", 2);
    }
    g.font = '20px "Lilita One"';
    g.textAlign = "center";
    g.textBaseline = "middle";
    g.lineWidth = 5;
    g.strokeStyle = INK;
    const txt =
      q.result === "win"
        ? "GOTCHA!"
        : q.result === "lose"
          ? "SLIPPED!"
          : Input.usingTouch
            ? "TAP!"
            : "SPACE!";
    g.strokeText(txt, 0, -R - 28);
    g.fillStyle = q.result === "lose" ? "#ff6a6a" : "#ffd23f";
    g.fillText(txt, 0, -R - 28);
    if (q.flash > 0) {
      g.globalAlpha = q.flash;
      circ(g, 0, 0, R + 10);
      g.strokeStyle = "#fff";
      g.lineWidth = 8;
      g.stroke();
      g.globalAlpha = 1;
    }
    g.restore();
  }
}
