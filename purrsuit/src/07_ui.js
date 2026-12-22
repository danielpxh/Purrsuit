/* ============ MENUS & SCREENS ============ */
const svgStar = (on, s = 26) =>
  `<svg width="${s}" height="${s}" viewBox="-12 -12 24 24" aria-hidden="true"><polygon points="${Array.from(
    { length: 10 },
    (_, i) => {
      const a = -Math.PI / 2 + (i * Math.PI) / 5,
        r = i % 2 ? 4.6 : 10.5;
      return (Math.cos(a) * r).toFixed(2) + "," + (Math.sin(a) * r).toFixed(2);
    },
  ).join(
    " ",
  )}" fill="${on ? "#ffd23f" : "#e4e0ee"}" stroke="#1d1b2e" stroke-width="2" stroke-linejoin="round"/></svg>`;
const svgFish = (s = 22) =>
  `<svg width="${s}" height="${s * 0.7}" viewBox="-16 -8 32 16" aria-hidden="true"><path d="M-10 0 Q-2 -7 8 0 Q-2 7 -10 0Z M-9 0 L-15 -5 L-15 5Z" fill="#ff9a5a" stroke="#1d1b2e" stroke-width="1.6" stroke-linejoin="round"/><circle cx="4" cy="-1" r="1.3" fill="#1d1b2e"/></svg>`;
const KOFI_URL = "https://ko-fi.com/zephrous";
// A coffee mug with cat ears, a heart and a tail for a handle.
const svgMug = () => `<svg viewBox="0 0 64 64" aria-hidden="true" stroke="#1d1b2e" stroke-width="3" stroke-linejoin="round" stroke-linecap="round" fill="none">
  <path class="steam" d="M24 13 Q20 9 24 5" stroke="#fff"/><path class="steam" d="M34 13 Q30 9 34 5" stroke="#fff"/>
  <path d="M45 33 Q58 29 57 40 Q56 49 44 48" stroke-width="9"/><path d="M45 33 Q58 29 57 40 Q56 49 44 48" stroke="#fff" stroke-width="3.5"/>
  <path d="M12 27 L13 15 L23 22 L35 22 L45 15 L46 27 L46 46 Q46 57 35 57 L23 57 Q12 57 12 46 Z" fill="#fff"/>
  <path d="M29 50 C15 41 19 32 25 32 Q28 32 29 35.5 Q30 32 33 32 C39 32 43 41 29 50Z" fill="#ff4a3a" stroke-width="2.5"/></svg>`;
const THEME_COLS = {
  maple: ["#8cc866", "#f0b85a"],
  market: ["#f2a93b", "#e94e4e"],
  harbor: ["#3f8fc8", "#ff8c5a"],
  downtown: ["#2b2f5a", "#ffd23f"],
  heist: ["#3a1f55", "#b05aff"],
  patrol: ["#2747c9", "#ffd23f"],
};

function encodeSave(save) {
  const json = JSON.stringify(save);
  return "PURR1:" + btoa(unescape(encodeURIComponent(json)));
}
function decodeSave(code) {
  try {
    code = (code || "").trim();
    if (!code.startsWith("PURR1:")) return null;
    const obj = JSON.parse(decodeURIComponent(escape(atob(code.slice(6)))));
    return obj && typeof obj === "object" && Array.isArray(obj.stars) ? obj : null;
  } catch (e) {
    return null;
  }
}
// iPhone Safari has no fullscreen for pages (and none inside itch.io's frame), so the
// Fullscreen chip only shows where the browser offers it; F11 still works on desktop.
const canFullscreen = () => !!(document.fullscreenEnabled || document.webkitFullscreenEnabled);
const isFullscreen = () => !!(document.fullscreenElement || document.webkitFullscreenElement);
const UI = {
  el: null,
  cur: null,
  titleCat: null,
  init(game) {
    this.g = game;
    this.el = document.getElementById("ui");
    this.el.addEventListener("click", (e) => {
      const b = e.target.closest("[data-act]");
      if (!b) return;
      Sound.unlock();
      Sound.play("ui");
      this.act(b.dataset.act, b.dataset.arg);
    });
    // The wheel still scrolls the menu when the pointer is over the fixed buttons or beside the card.
    this.el.addEventListener(
      "wheel",
      (e) => {
        const s = this.scroller();
        if (s === this.el || s.contains(e.target) || e.ctrlKey) return;
        s.scrollTop += e.deltaY * (e.deltaMode === 1 ? 32 : e.deltaMode === 2 ? s.clientHeight : 1);
      },
      { passive: true },
    );
    addEventListener("keydown", (e) => {
      if (!this.cur) return;
      if (e.target && e.target.tagName === "INPUT") return; // typing in a box, e.g. Yes to reset
      if (e.code === "Enter" && e.target && e.target.tagName === "A") return; // let Enter open a focused link
      const s = this.scroller();
      if (s !== this.el && !(e.target && e.target.tagName === "TEXTAREA")) {
        const page = s.clientHeight * 0.85;
        const to = { PageDown: s.scrollTop + page, PageUp: s.scrollTop - page, Home: 0, End: s.scrollHeight }[e.code];
        if (to !== undefined) {
          e.preventDefault();
          s.scrollTop = to;
        }
      }
      if (e.code === "Enter") {
        const p = this.el.querySelector("[data-primary]");
        if (p) {
          e.preventDefault();
          p.click();
        }
      }
      if (e.code === "Escape") {
        if (this.cur === "pause") this.act("resume");
        else if (["select", "shop", "help"].includes(this.cur)) this.act("title");
      }
    });
  },
  hide() {
    this.el.classList.remove("on");
    this.el.innerHTML = "";
    this.cur = null;
    document.body.classList.toggle("playing", this.g.state === "play");
  },
  // The part of the open menu that scrolls: the card body when the buttons are fixed below it.
  scroller() {
    return this.el.querySelector(".card-body") || this.el;
  },
  show(name, arg) {
    // Redrawing the same menu (buying an upgrade, loading a save) keeps your place in it.
    const keep = this.cur === name ? this.scroller().scrollTop : 0;
    this.cur = name;
    this.el.classList.add("on");
    document.body.classList.remove("playing");
    this.el.className = "on scr-" + name;
    this.el.innerHTML = this[name](arg);
    this.el.scrollTop = 0;
    this.scroller().scrollTop = keep;
    if (name === "title") this.mountTitleCat();
    if (name === "brief")
      this.el
        .querySelectorAll("canvas[data-role]")
        .forEach((c) =>
          drawPortrait(
            c,
            makeLook(
              c.dataset.role,
              mulberry32([...c.dataset.role].reduce((h, ch) => h * 31 + ch.charCodeAt(0), 7) >>> 0),
            ),
            c.dataset.role,
          ),
        );
    const p = this.el.querySelector("[data-primary]");
    if (p) p.focus({ preventScroll: true });
  },
  act(a, arg) {
    const g = this.g;
    switch (a) {
      case "title":
        g.state = "title";
        this.show("title");
        Music.start("menu");
        Music.setIntensity(0);
        break;
      case "play":
        this.show("select");
        break;
      case "shop":
        this.show("shop");
        break;
      case "help":
        this.show("help");
        break;
      case "brief":
        this.show("brief", arg);
        break;
      case "start":
        this.hide();
        g.startShift(arg === "patrol" ? "patrol" : +arg);
        document.body.classList.add("playing");
        break;
      case "resume":
        g.resume();
        document.body.classList.add("playing");
        break;
      case "restart":
        this.hide();
        g.state = "menu";
        g.startShift(g.shiftIdx);
        document.body.classList.add("playing");
        break;
      case "quit":
        this.toMenu();
        break;
      case "next": {
        const n = g.shiftIdx + 1;
        if (n < SHIFTS.length) this.show("brief", n);
        else this.show("select");
        break;
      }
      case "buy": {
        const u = UPGRADES.find((x) => x.id === arg),
          lv = g.save.upg[arg];
        if (lv < 3 && g.save.fish >= u.cost[lv]) {
          g.save.fish -= u.cost[lv];
          g.save.upg[arg]++;
          g.persist();
          Sound.play("star");
          this.show("shop");
        } else Sound.play("wrong");
        break;
      }
      case "look": {
        const owned = g.save.owned || (g.save.owned = { tabby: true });
        const cost = CAT_LOOKS[arg] ? CAT_LOOKS[arg].cost : 0;
        if (!owned[arg]) {
          if (g.save.fish < cost) {
            Sound.play("wrong");
            this.msg(`Need ${cost} Fish Treats for that coat.`);
            break;
          }
          g.save.fish -= cost;
          owned[arg] = true;
          Sound.play("star");
        }
        g.save.look = arg;
        setCatLook(arg);
        g.persist();
        this.show("shop");
        break;
      }
      case "copycode": {
        const box = document.getElementById("savecode");
        box.value = encodeSave(g.save);
        box.select();
        this.msg("Select and copy the code above.");
        break;
      }
      case "loadcode": {
        const box = document.getElementById("savecode");
        const data = decodeSave(box.value);
        if (!data) {
          this.msg("That code did not work. Check it and try again.");
          Sound.play("wrong");
          break;
        }
        const d = defaultSave();
        g.save = Object.assign(d, data);
        g.save.upg = Object.assign(d.upg, data.upg || {});
        setCatLook(g.save.look || "tabby");
        Input.setMode(g.save.controls);
        g.persist();
        Sound.play("uiok");
        this.show("shop");
        this.msg("Progress loaded on this device.");
        break;
      }
      case "sound":
        g.save.sound = !g.save.sound;
        Sound.setEnabled(g.save.sound);
        g.persist();
        this.show(this.cur);
        break;
      case "music":
        g.save.music = !g.save.music;
        Sound.setMusic(g.save.music);
        g.persist();
        this.show(this.cur);
        break;
      case "shake":
        g.save.shake = !g.save.shake;
        g.persist();
        this.show(this.cur);
        break;
      case "fullscreen": {
        const d = document,
          el = d.documentElement;
        if (d.fullscreenElement || d.webkitFullscreenElement)
          (d.exitFullscreen || d.webkitExitFullscreen).call(d);
        else {
          const req = el.requestFullscreen || el.webkitRequestFullscreen;
          if (req) {
            const p = req.call(el);
            if (p && p.catch) p.catch(() => {});
          }
        }
        break;
      }
      case "controls": {
        const m = { auto: "touch", touch: "keys", keys: "auto" }[Input.mode] || "auto";
        if (m === "auto") delete g.save.controls;
        else g.save.controls = m;
        g.persist();
        Input.setMode(m);
        this.show(this.cur);
        break;
      }
      case "reset":
        if (!this.confirmReset) {
          this.confirmReset = true;
          this.show("shop");
          break;
        }
        if ((document.getElementById("resetyes")?.value || "").trim().toLowerCase() !== "yes") {
          this.msg("Type Yes in the box to confirm.");
          Sound.play("wrong");
          break;
        }
        g.save = defaultSave();
        Input.setMode("auto");
        g.persist();
        this.confirmReset = false;
        this.show("title");
        break;
      case "resetcancel":
        this.confirmReset = false;
        this.show("shop");
        break;
    }
  },
  msg(t) {
    const el = document.getElementById("savemsg");
    if (el) el.textContent = t;
  },
  toMenu() {
    const g = this.g;
    g.state = "title";
    g.cat = null;
    g.qte = null;
    g.eyesOn = false;
    if (g.humans) g.humans = g.humans.filter((h) => h.role === "civ" && !h.dead);
    g.smokes = [];
    g.catField = null;
    this.show("title");
    Music.start("menu");
    Music.setIntensity(0);
  },
  toggles() {
    const s = this.g.save;
    return `<div class="toggles">
      <button class="chip" data-act="sound" aria-pressed="${s.sound}">Sound ${s.sound ? "On" : "Off"}</button>
      <button class="chip" data-act="music" aria-pressed="${s.music}">Music ${s.music ? "On" : "Off"}</button>
      <button class="chip" data-act="shake" aria-pressed="${s.shake}">Screen Shake ${s.shake ? "On" : "Off"}</button>
      ${canFullscreen() ? `<button class="chip" data-act="fullscreen" aria-pressed="${isFullscreen()}">Fullscreen ${isFullscreen() ? "On" : "Off"}</button>` : ""}
      <button class="chip" data-act="controls" title="Auto shows touch controls after you touch the screen">Controls: ${{ auto: "Auto", touch: "Touch", keys: "Keyboard" }[Input.mode]}</button></div>`;
  },
  title() {
    const s = this.g.save,
      total = s.stars.reduce((a, b) => a + b, 0);
    return `<div class="title-wrap">
      <div class="title-left">
        <div class="rotate-tip">Turn your phone sideways for the best view</div>
        <div class="badge-line">City Paws Police Department</div>
        <h1 class="logo">Purrsuit</h1>
        <p class="tag">Officer Whiskers is on patrol. Litterbugs, jaywalkers, taggers and thieves: nobody breaks the rules on these streets.</p>
        <div class="row">
          <button class="btn big" data-act="play" data-primary>Start Patrol</button>
          <button class="btn blue" data-act="shop">Precinct</button>
          <button class="btn ghost" data-act="help">How to Play?</button>
        </div>
        <div class="meta"><span>${svgStar(true, 20)} ${total} / 15 Stars</span><span>${svgFish(24)} ${s.fish} Fish Treats</span><span>Badges ${Object.keys(s.badges || {}).length} / ${ACHIEVEMENTS.length}</span>${s.patrolBest ? `<span>Patrol Best ${s.patrolBest}</span>` : ""}</div>
        ${this.toggles()}
      </div>
      <div class="title-right"><canvas id="titlecat" width="520" height="520" aria-label="Officer Whiskers, a tabby cat in a police cap"></canvas></div>
      <a class="kofi" href="${KOFI_URL}" target="_blank" rel="noopener">
        <span class="kofi-mug">${svgMug()}</span>
        <span class="kofi-text"><b>Support Me on Ko-fi</b><span>Treat Officer Whiskers to a coffee</span></span>
      </a>
    </div>`;
  },
  mountTitleCat() {
    const cv = document.getElementById("titlecat");
    if (!cv) return;
    this.titleCat = { cv, g: cv.getContext("2d"), t: 0 };
  },
  animTitle(dt) {
    const tc = this.titleCat;
    if (!tc || !document.body.contains(tc.cv)) return;
    tc.t += dt;
    const g = tc.g,
      W = tc.cv.width,
      H = tc.cv.height;
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.clearRect(0, 0, W, H);
    // badge backdrop
    g.save();
    g.translate(W / 2, H / 2 + 10);
    g.rotate(Math.sin(tc.t * 0.6) * 0.03);
    star(g, 0, 0, 230, 175, 7, -Math.PI / 2 + tc.t * 0.05);
    g.fillStyle = "#ffd23f";
    g.fill();
    g.lineWidth = 8;
    g.strokeStyle = INK;
    g.stroke();
    star(g, 0, 0, 200, 152, 7, -Math.PI / 2 + tc.t * 0.05);
    g.strokeStyle = "#e8b820";
    g.lineWidth = 4;
    g.stroke();
    g.restore();
    const cat = {
      x: 0,
      y: 0,
      face: "down",
      phase: 0,
      spd: 0,
      state: "move",
      z: 0,
      sx: 1,
      sy: 1,
      zoom: 0,
      sneak: false,
      seed: 1,
      alert: false,
      dizzy: 0,
      happyT: Math.sin(tc.t * 0.8) > 0.93 ? 1 : 0,
      spin: 0,
    };
    const breathe = 1 + Math.sin(tc.t * 2.2) * 0.012;
    g.setTransform(7 * breathe, 0, 0, 7 / breathe, W / 2, H / 2 + 150);
    drawCat(g, cat, tc.t);
  },
  select() {
    const s = this.g.save;
    const cards = SHIFTS.map((d, i) => {
      const locked = i >= s.unlocked,
        [c1, c2] = THEME_COLS[d.theme];
      return `<button class="shift ${locked ? "locked" : ""}" ${locked ? "disabled" : `data-act="brief" data-arg="${i}"`} style="--c1:${c1};--c2:${c2}" ${i === Math.min(s.unlocked - 1, SHIFTS.length - 1) ? "data-primary" : ""}>
        <span class="band"><span class="num">Shift ${i + 1}</span><span class="tod">${d.sub}</span></span>
        <span class="sname">${d.name}</span>
        <span class="sstars">${[0, 1, 2].map((k) => svgStar(k < s.stars[i], 22)).join("")}</span>
        <span class="sbest">${locked ? "Locked: clear the previous shift" : s.best[i] ? "Best " + s.best[i] : d.boss ? "Boss shift" : "Quota " + d.quota}</span>
      </button>`;
    }).join("");
    const pl = s.unlocked >= 2;
    return `<div class="card wide">
      <div class="head"><h2>Choose Shift to Start</h2><button class="btn ghost small" data-act="title">Back</button></div>
      <div class="shifts">${cards}
        <button class="shift ${pl ? "" : "locked"}" ${pl ? 'data-act="brief" data-arg="patrol"' : "disabled"} style="--c1:#2747c9;--c2:#ffd23f">
          <span class="band"><span class="num">Endless</span><span class="tod">Random city</span></span>
          <span class="sname">Free Patrol</span>
          <span class="sbest">${pl ? "Every crime, rising chaos. Best " + s.patrolBest : "Clear Shift 1 to unlock"}</span>
        </button>
      </div></div>`;
  },
  brief(arg) {
    const idx = arg === "patrol" ? "patrol" : +arg;
    const d = idx === "patrol" ? PATROL : SHIFTS[idx];
    const roles = Object.keys(d.crimes);
    if (d.boss) roles.unshift("magpie");
    const seen = this.g.save.seenCrimes;
    const wanted = roles
      .map(
        (r) => `<div class="wanted ${r === "magpie" ? "boss" : ""}">
      <canvas data-role="${r}" width="96" height="120"></canvas>
      <div><div class="wn">${CRIMES[r].name} ${seen[r] ? "" : '<span class="new">New</span>'}</div><div class="wd">${CRIMES[r].desc}</div>
      <div class="wp">${CRIMES[r].pts} pts${CRIMES[r].minor ? ", ticket on touch" : ", struggles when grabbed"}</div></div></div>`,
      )
      .join("");
    const goal = d.endless
      ? "No timer. Keep City Trust above zero as long as you can."
      : d.boss
        ? "Catch the Magpie before she escapes. She breaks free twice, so you need to win three struggles."
        : `Catch ${d.quota} rule-breakers in ${Math.floor(d.time / 60)}:${String(d.time % 60).padStart(2, "0")}.`;
    return `<div class="card wide brief fixed" style="--c1:${THEME_COLS[d.theme][0]}">
      <div class="card-body">
      <div class="head"><div><div class="kicker">${d.endless ? "Free patrol" : "Shift " + (idx + 1)} · ${d.sub}</div><h2>${d.name}</h2></div><button class="btn ghost small" data-act="play">Back</button></div>
      <p class="goal">${goal}</p>
      ${d.mission ? `<p class="goal mission">Bonus mission: ${d.mission.text}. <b>${(this.g.save.missions || {})[idx] ? "Done!" : "+30 Fish Treats"}</b></p>` : ""}
      <h3>Wanted in This Area</h3>
      <div class="wantlist">${wanted}</div>
      </div>
      <div class="row end"><span class="hint">${Input.usingTouch ? "" : "Enter to Start"}</span><button class="btn big" data-act="start" data-arg="${idx}" data-primary>Start Shift</button></div>
    </div>`;
  },
  shop() {
    const s = this.g.save;
    const cards = UPGRADES.map((u) => {
      const lv = s.upg[u.id],
        max = lv >= 3,
        cost = max ? 0 : u.cost[lv];
      return `<div class="upg"><div class="un">${u.name}</div><div class="ud">${u.desc}</div>
        <div class="pips">${[0, 1, 2].map((i) => `<span class="pip ${i < lv ? "on" : ""}"></span>`).join("")}</div>
        <button class="btn ${max ? "ghost" : s.fish >= cost ? "" : "ghost"} small" ${max ? "disabled" : `data-act="buy" data-arg="${u.id}"`}>${max ? "Maxed" : `${svgFish(20)} ${cost}`}</button></div>`;
    }).join("");
    return `<div class="card wide fixed">
      <div class="card-body">
      <div class="head"><div><div class="kicker">Precinct</div><h2>Upgrades</h2></div><div class="fishbank">${svgFish(30)} <b>${s.fish}</b> Fish Treats</div></div>
      <p class="goal">Earn fish treats by scoring on shifts and picking up fish around town. Spend them on better paws.</p>
      <h3>Officer Whiskers' coat</h3>
      <div class="toggles">${Object.entries(CAT_LOOKS)
        .map(
          ([k, v]) =>
            `<button class="chip" data-act="look" data-arg="${k}" aria-pressed="${s.look === k}">${v.name}${(s.owned || {})[k] || !v.cost ? "" : ` · ${v.cost} Fish`}</button>`,
        )
        .join("")}</div>
      <div class="upgs">${cards}</div>
      <h3>Badges</h3>
      <div class="badges">${ACHIEVEMENTS.map((a) => `<div class="badge ${s.badges && s.badges[a.id] ? "got" : ""}"><b>${s.badges && s.badges[a.id] ? a.name : "???"}</b><span>${a.hint}</span></div>`).join("")}</div>
      <h3>Offline Save</h3>
      <p class="small">Your progress is saved on this device, so it works without internet. To move it to another device, copy the save code and paste it there.</p>
      <textarea id="savecode" class="savecode" rows="3" aria-label="Save code" placeholder="Paste a save code here"></textarea>
      <div class="row"><button class="btn small" data-act="copycode">Show Saved Code</button><button class="btn small blue" data-act="loadcode">Load Pasted Code</button><span id="savemsg" class="small"></span></div>
      ${this.confirmReset ? `<div class="resetbox"><p><b>This erases all your progress</b>: stars, fish treats, upgrades and saved records. It cannot be undone.</p><p>Type <b>Yes</b> below and press Erase Everything to confirm.</p><div class="row"><input id="resetyes" class="chip" style="min-width:160px;text-align:center" autocomplete="off" maxlength="3" placeholder="Yes"><button class="chip danger" data-act="reset">Erase Everything</button><button class="chip" data-act="resetcancel">Cancel</button></div></div>` : ""}
      </div>
      <div class="row end"><button class="chip danger" data-act="reset">Reset Progress</button><button class="btn" data-act="title" data-primary>Done</button></div>
    </div>`;
  },
  help() {
    // Small icons that show where each touch button is on the screen.
    const TOUCH_ICONS = {
      Move: "&#x2725;",
      Sprint: "&#x26A1;",
      Sneak: "&#x1F463;",
      Pounce: "&#x1F43E;",
      "Meow (stun)": "&#x1F4E2;",
      "Cat Eyes": "&#x1F441;",
      "Clock out": "&#x1F7E2;",
      Pause: "&#x23F8;",
    };
    const rows = [
      ["Move", "WASD or arrows", "Left side: drag"],
      ["Sprint", "Hold Shift", "Hold Sprint"],
      ["Sneak", "Hold C or Ctrl", "Hold Sneak"],
      ["Pounce", "Space", "Pounce button"],
      ["Meow (stun)", "E", "Meow button"],
      ["Cat Eyes", "Hold Q", "Hold Eyes"],
      ["Clock out", "Enter (after quota)", "Tap the green button"],
      ["Pause", "Esc or P", "Pause button"],
    ];
    return `<div class="card wide">
      <div class="head"><h2>How to Play</h2><button class="btn ghost small" data-act="title" data-primary>Back</button></div>
      <div class="help-grid">
        <div>
          <h3>Controls</h3>
          <table class="controls"><thead><tr><th>Action</th><th>Keyboard</th><th>Touch</th></tr></thead><tbody>
          ${rows.map((r) => `<tr><td>${r[0]}</td><td><kbd>${r[1]}</kbd></td><td><span class="touchicon" aria-hidden="true">${TOUCH_ICONS[r[0]] || ""}</span> ${r[2]}</td></tr>`).join("")}
          </tbody></table>
          <p class="small">A gamepad works too: left stick, A to pounce, X to meow, Y for Cat Eyes, bumpers to sprint and sneak.</p>
        </div>
        <div>
          <h3>Your Patrol Area</h3>
          <ol class="steps">
            <li><b>Spot it.</b> Rule-breakers look shifty right before they act. If you see the act, they're marked with a red <b>!</b>. If a citizen reports it, you get an orange search circle instead.</li>
            <li><b>Stay sneaky.</b> The ring over a suspect's head fills as they notice you. Sneak, hide in boxes and bushes, or come from behind. Catch them before it fills for <b>Silent Paws x2</b>.</li>
            <li><b>Chase.</b> Spotted suspects run for the city edge or try to lose you. Keep them in sight. Sprint, pounce, and meow to freeze them.</li>
            <li><b>Book 'em.</b> Small fry get a ticket on touch. Big crooks struggle: hit Pounce when the needle crosses the gold zone.</li>
            <li><b>Careful.</b> Pouncing innocent people or letting suspects escape costs City Trust. Hit zero and you're suspended.</li>
          </ol>
          <p class="small">Quick catches chain into combos. Grab catnip for zoomies, and pick up litter for tidy points.</p>
        </div>
      </div>
    </div>`;
  },
  pause() {
    return `<div class="card narrow">
      <div class="head"><h2>Paused</h2></div>
      <div class="col">
        <button class="btn big" data-act="resume" data-primary>Resume</button>
        <button class="btn blue" data-act="restart">Restart Shift</button>
        <button class="btn ghost" data-act="quit">Quit to Menu</button>
      </div>
      ${this.toggles()}
    </div>`;
  },
  results() {
    const g = this.g,
      r = g.result,
      st = g.stats_,
      d = g.def;
    const rows =
      Object.entries(st.byType)
        .map(([k, v]) => `<div class="rrow"><span>${CRIMES[k].name}</span><b>${v}</b></div>`)
        .join("") || '<div class="rrow"><span>Nobody caught</span><b>0</b></div>';
    const extra = [
      ["Silent Paws catches", st.silent],
      ["Caught in the act", st.inAct],
      ["Best combo", st.maxCombo > 1 ? "x" + Math.min(4, 1 + 0.5 * (st.maxCombo - 1)).toFixed(1) : "-"],
      ["Crimes deterred", st.deterred],
      ["Litter tidied", st.litter],
      ["Wrong tackles", st.wrong],
      ["Got away", st.escaped],
      ["Pigeons startled", st.pigeons],
    ]
      .map(([a, b]) => `<div class="rrow"><span>${a}</span><b>${b}</b></div>`)
      .join("");
    const hasNext = r.win && typeof g.shiftIdx === "number" && g.shiftIdx + 1 < SHIFTS.length;
    return `<div class="card wide results fixed ${r.win ? "win" : "lose"}">
      <div class="card-body">
      <div class="rhead">
        <div class="kicker">${d.name}</div>
        <h2>${r.win ? (d.boss ? "Case closed!" : d.endless ? "Patrol over" : "Shift complete!") : "Shift failed"}</h2>
        <p class="why">${r.win && !d.endless ? (d.boss ? "The Magpie is behind bars. Great work, Officer Whiskers." : `Quota met: ${g.caught} of ${d.quota}. Great work, Officer Whiskers.`) : r.why}</p>
        <div class="bigstars">${[0, 1, 2].map((k) => `<span style="animation-delay:${0.3 + k * 0.25}s" class="${k < r.stars ? "pop" : ""}">${svgStar(k < r.stars, 54)}</span>`).join("")}</div>
        <div class="score">${g.score}${r.newBest ? '<span class="new">New best</span>' : ""}</div>
        <div class="fishgain">${svgFish(26)} +${r.fish} Fish Treats</div>${r.missionNow ? `<div class="fishgain">Bonus mission complete: +30 Fish Treats</div>` : ""}${(r.earned || []).length ? `<div class="fishgain">New badge: ${r.earned.join(", ")}!</div>` : ""}
      </div>
      <div class="rcols"><div><h3>Booked</h3>${rows}</div><div><h3>Shift Report</h3>${extra}</div></div>
      </div>
      <div class="row end">
        <button class="btn ghost" data-act="quit">Menu</button>
        <button class="btn blue" data-act="shop">Precinct</button>
        <button class="btn ${hasNext ? "ghost" : "big"}" data-act="restart" ${hasNext ? "" : "data-primary"}>Retry</button>
        ${hasNext ? '<button class="btn big" data-act="next" data-primary>Next Shift</button>' : ""}
      </div>
    </div>`;
  },
};

/* ============ TOUCH CONTROLS ============ */
const Touch = {
  init(game) {
    this.g = game;
    const root = document.getElementById("touch"),
      stick = document.getElementById("stick"),
      knob = document.getElementById("knob");
    let stickId = null,
      ox = 0,
      oy = 0;
    const R = 52;
    const setStick = (x, y) => {
      let dx = x - ox,
        dy = y - oy;
      const m = Math.hypot(dx, dy);
      if (m > R) {
        dx = (dx / m) * R;
        dy = (dy / m) * R;
      }
      knob.style.transform = `translate(${dx}px,${dy}px)`;
      Input.touch.jx = Math.abs(dx) < 6 ? 0 : dx / R;
      Input.touch.jy = Math.abs(dy) < 6 ? 0 : dy / R;
    };
    const enable = () => {
      if (!Input.lastTouch || !Input.usingTouch) Input.noteTouch();
    };
    addEventListener("touchstart", enable, { passive: true });
    root.addEventListener(
      "touchstart",
      (e) => {
        enable();
        Sound.unlock();
        if (game.state !== "play" || !Input.usingTouch) return;
        for (const t of e.changedTouches) {
          const b = t.target.closest && t.target.closest("[data-b]");
          if (b) {
            const n = b.dataset.b;
            Input.touch.btn[n] = true;
            Input.touch.tap[n] = true;
            b.classList.add("down");
            if (game.qte) game.tapAny = true;
            continue;
          }
          if (t.target.id === "tpause") {
            Input.touch.tap.pause = true;
            continue;
          }
          if (game.qte) {
            game.tapAny = true;
            continue;
          }
          const cb = game.clockBtn;
          if (
            game.quotaMet &&
            cb &&
            t.clientX > cb.x &&
            t.clientX < cb.x + cb.w &&
            t.clientY > cb.y &&
            t.clientY < cb.y + cb.h + 8
          ) {
            Input.touch.tap.clockout = true;
            continue;
          }
          if (stickId === null && t.clientX < innerWidth * 0.6) {
            stickId = t.identifier;
            ox = t.clientX;
            oy = t.clientY;
            stick.style.left = ox - 60 + "px";
            stick.style.top = oy - 60 + "px";
            stick.classList.add("on");
            setStick(ox, oy);
          }
        }
        e.preventDefault();
      },
      { passive: false },
    );
    root.addEventListener(
      "touchmove",
      (e) => {
        for (const t of e.changedTouches) if (t.identifier === stickId) setStick(t.clientX, t.clientY);
        e.preventDefault();
      },
      { passive: false },
    );
    const end = (e) => {
      for (const t of e.changedTouches) {
        if (t.identifier === stickId) {
          stickId = null;
          Input.touch.jx = Input.touch.jy = 0;
          knob.style.transform = "";
          stick.classList.remove("on");
        }
      }
      // release buttons no longer touched
      const held = new Set(
        [...e.touches]
          .map((t) => t.target.closest && t.target.closest("[data-b]"))
          .filter(Boolean)
          .map((b) => b.dataset.b),
      );
      root.querySelectorAll("[data-b]").forEach((b) => {
        if (!held.has(b.dataset.b)) {
          Input.touch.btn[b.dataset.b] = false;
          b.classList.remove("down");
        }
      });
    };
    root.addEventListener("touchend", end);
    root.addEventListener("touchcancel", end);
    // mouse clicks on the clock-out pill for desktop users too (also through the touch
    // layer when touch controls are switched on by hand)
    const clockClick = (e) => {
      const cb = game.clockBtn;
      if (
        game.state === "play" &&
        game.quotaMet &&
        cb &&
        e.clientX > cb.x &&
        e.clientX < cb.x + cb.w &&
        e.clientY > cb.y &&
        e.clientY < cb.y + cb.h
      )
        Input.touch.tap.clockout = true;
    };
    document.getElementById("cv").addEventListener("click", clockClick);
    root.addEventListener("click", (e) => {
      if (e.target === root) clockClick(e);
      else if (e.target.id === "tpause" && e.detail) Input.touch.tap.pause = true;
    });
  },
};

/* ============ BOOT ============ */
let GAME = null;
async function boot(data) {
  const cv = document.getElementById("cv");
  const game = new Game(cv);
  GAME = game;
  game.loadSave(data || {});
  setCatLook(game.save.look || "tabby");
  Input.init();
  Input.setMode(game.save.controls);
  UI.init(game);
  Touch.init(game);
  try {
    await Promise.race([
      Promise.all([document.fonts.load('20px "Lilita One"'), document.fonts.load("700 14px Nunito")]),
      new Promise((r) => setTimeout(r, 2500)),
    ]);
  } catch (e) {}
  game.buildWorld(SHIFTS[0], 99);
  game.state = "title";
  document.getElementById("loading").remove();
  UI.show("title");
  Music.start("menu");
  window.claude?.hot?.snapshot?.(() => ({ save: game.save }));
  for (const ev of ["fullscreenchange", "webkitfullscreenchange"])
    document.addEventListener(ev, () => {
      if (UI.cur === "title" || UI.cur === "pause") UI.show(UI.cur);
    });
  addEventListener("visibilitychange", () => {
    if (document.hidden && game.state === "play") game.pause();
  });
  let last = performance.now();
  const frame = (now) => {
    const dt = Math.min(0.05, (now - last) / 1000);
    last = now;
    try {
      game.update(dt);
      game.render();
      if (UI.cur === "title") UI.animTitle(dt);
    } catch (err) {
      console.error(err);
    }
    if (game.state !== "play") Input.endFrame();
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}
{
  const h = window.claude?.hot;
  if (h && h.ready) h.ready((d) => boot(d));
  else boot(h?.data ?? {});
}
