/* ============ ENTITIES ============ */
const CRIMES = {
  litter: {
    name: "Litterbug",
    desc: "Drops wrappers on the pavement. Look for someone snacking who suddenly glances around.",
    pts: 100,
    minor: true,
    run: 105,
    drain: 0.16,
  },
  jay: {
    name: "Jaywalker",
    desc: "Strolls across the road away from the zebra crossings. Cars have to slam the brakes.",
    pts: 100,
    minor: true,
    run: 110,
    drain: 0.16,
  },
  tagger: {
    name: "Spray Tagger",
    desc: "Hoodie, spray can, shop walls. Catch them mid-spray for an In-the-Act bonus.",
    pts: 200,
    minor: true,
    run: 125,
    drain: 0.13,
  },
  scooter: {
    name: "Pavement Scooter",
    desc: "Zooms along the sidewalk scaring people. Very fast but turns wide: cut them off and pounce.",
    pts: 200,
    minor: true,
    run: 182,
    drain: 0,
  },
  pickpocket: {
    name: "Pickpocket",
    desc: "Flat cap, long coat. Tails a shopper, lifts a wallet, then walks off calmly. Reports give a search circle.",
    pts: 300,
    minor: false,
    run: 140,
    drain: 0.1,
  },
  fish: {
    name: "Fish Snatcher",
    desc: "Yellow rain hat. Grabs fish from market stalls and bolts. An insult to every cat.",
    pts: 300,
    minor: false,
    run: 135,
    drain: 0.11,
  },
  shoplifter: {
    name: "Shoplifter",
    desc: "Striped shirt, mask, sack. Slips into a shop and runs out with the alarm ringing.",
    pts: 400,
    minor: false,
    run: 150,
    drain: 0.09,
  },
  magpie: {
    name: "The Magpie",
    desc: "Jewel thief. Smoke bombs, marbles, a cape. Has never been caught. Until tonight.",
    pts: 2500,
    minor: false,
    run: 168,
    drain: 0.075,
    boss: true,
  },
};
const BUBBLE_SAYS = {
  caughtMinor: ["Okay, okay!", "Sorry, officer!", "It was an accident!", "I'll pick it up!", "A cat cop?!"],
  caughtMajor: ["Curses!", "Not the claws!", "I want my lawyer!", "Outsmarted by a cat...", "Fine, fine!"],
  wrong: ["Hey!", "What did I do?!", "Rude!", "Ow, my groceries!"],
  flee: ["Uh oh!", "Gotta go!", "Cop!", "Scram!", "Nope!"],
  robbed: ["My wallet!", "Thief!", "Stop them!", "Help!"],
  reform: ["My bad!", "Won't happen again", "Bin it!"],
};

class Cat {
  constructor(g, x, y) {
    this.g = g;
    this.x = x;
    this.y = y;
    this.vx = 0;
    this.vy = 0;
    this.r = 11;
    this.face = "right";
    this.ang = 0;
    this.state = "move";
    this.st = 0;
    this.stamina = 1;
    this.focus = 1;
    this.pcd = 0;
    this.mcd = 0;
    this.hidden = 0;
    this.hideT = 0;
    this.sneak = false;
    this.sprinting = false;
    this.exhausted = false;
    this.noise = 0;
    this.dizzy = 0;
    this.slip = 0;
    this.zoom = 0;
    this.spin = 0;
    this.sx = 1;
    this.sy = 1;
    this.z = 0;
    this.phase = 0;
    this.spd = 0;
    this.seed = rand(10);
    this.stepAcc = 0;
    this.buffer = 0;
    this.happyT = 0;
    this.pdx = 1;
    this.pdy = 0;
    this.pdur = 0.28;
    this.trail = [];
  }
  update(dt) {
    const g = this.g,
      S = g.stats,
      ax = Input.axis();
    this.pcd -= dt;
    this.mcd -= dt;
    this.dizzy -= dt;
    this.slip -= dt;
    this.zoom -= dt;
    this.happyT -= dt;
    if (Input.tap("pounce")) this.buffer = 0.15;
    else this.buffer -= dt;
    this.sneak = !!Input.act("sneak");
    const wantSprint = Input.act("sprint") && ax.m > 0.1;
    if (this.slip > 0) this.spin += dt * 14;
    else this.spin = approach(this.spin % TAU, 0, dt * 20);
    if (this.state === "move") {
      let max = S.speed * (this.sneak ? 0.5 : 1);
      this.sprinting = wantSprint && !this.sneak && ((this.stamina > 0 && !this.exhausted) || this.zoom > 0);
      if (this.sprinting) max *= S.sprintMul;
      if (this.zoom > 0) max *= 1.28;
      if (g.inSmoke(this.x, this.y)) max *= 0.6;
      if (this.dizzy > 0) max = 0;
      const accel = this.slip > 0 ? 260 : 2300;
      const tx = ax.x * max,
        ty = ax.y * max;
      const dvx = tx - this.vx,
        dvy = ty - this.vy,
        dl = Math.hypot(dvx, dvy),
        step = accel * dt;
      if (dl <= step) {
        this.vx = tx;
        this.vy = ty;
      } else {
        this.vx += (dvx / dl) * step;
        this.vy += (dvy / dl) * step;
      }
      if (ax.m > 0.15 && this.dizzy <= 0) {
        this.ang = Math.atan2(ax.y, ax.x);
        this.face = faceFromAngle(this.ang);
      }
      if (this.sprinting && this.zoom <= 0) {
        this.stamina -= dt * S.drain;
        if (this.stamina <= 0) {
          this.stamina = 0;
          this.exhausted = true;
        }
      } else {
        this.stamina = Math.min(1, this.stamina + dt * (this.sneak ? 0.42 : 0.3));
        if (this.stamina > 0.35) this.exhausted = false;
      }
      if (this.buffer > 0 && this.pcd <= 0 && this.dizzy <= 0) this.startPounce(ax);
      if (Input.tap("meow") && this.mcd <= 0 && this.dizzy <= 0) g.meow();
    } else if (this.state === "windup") {
      this.st -= dt;
      this.vx *= 0.7;
      this.vy *= 0.7;
      if (this.st <= 0) {
        this.state = "pounce";
        this.st = this.pdur;
        const sp = S.pdist / this.pdur;
        this.vx = this.pdx * sp;
        this.vy = this.pdy * sp;
        if (this.face === "up" || this.face === "down") {
          this.sx = 0.78;
          this.sy = 1.3;
        } else {
          this.sx = 1.32;
          this.sy = 0.78;
        }
        Sound.play("pounce");
        g.addNoise(this.x, this.y, 3 * T);
      }
    } else if (this.state === "pounce") {
      this.st -= dt;
      const t = 1 - this.st / this.pdur;
      this.z = Math.sin(Math.PI * clamp(t, 0, 1)) * 18;
      this.trail.push({ x: this.x, y: this.y - this.z, l: 0.25 });
      if (this.st <= 0) this.land();
    } else if (this.state === "land") {
      this.st -= dt;
      this.vx *= 0.75;
      this.vy *= 0.75;
      if (this.st <= 0) this.state = "move";
    } else if (this.state === "qte") {
      this.vx = 0;
      this.vy = 0;
    }
    // integrate
    this.x += this.vx * dt;
    this.y += this.vy * dt;
    const air = this.state === "pounce";
    if (g.world.collide(this, air) && air) {
      this.land();
    }
    if (!air) g.pushFromCars(this);
    for (const tr of this.trail) tr.l -= dt;
    this.trail = this.trail.filter((t) => t.l > 0);
    this.spd = Math.hypot(this.vx, this.vy);
    this.phase += this.spd * dt * 0.11;
    // squash spring
    this.sx += (1 - this.sx) * Math.min(1, dt * 10);
    this.sy += (1 - this.sy) * Math.min(1, dt * 10);
    // hiding
    const k = g.world.idx(Math.floor(this.x / T), Math.floor(this.y / T));
    const hk = g.world.hide[k];
    if (hk && this.state === "move" && this.spd < 20) {
      this.hideT += dt;
      if (this.hideT > 0.25 && !this.hidden) {
        this.hidden = hk;
        g.onHide();
      }
    } else {
      this.hideT = 0;
      this.hidden = 0;
    }
    // noise radius
    this.noise = this.hidden
      ? 0
      : this.sprinting
        ? 5 * T
        : this.sneak
          ? 0.6 * T
          : this.spd > 20
            ? 2.4 * T
            : 0;
    // footsteps
    if (this.state === "move" && this.spd > 20) {
      this.stepAcc += this.spd * dt;
      if (this.stepAcc > (this.sprinting ? 34 : 44)) {
        this.stepAcc = 0;
        if (!this.sneak) Sound.play("step");
        if (this.sprinting) g.fx.dust(this.x - this.vx * 0.04, this.y, 2);
      }
    }
    if (this.zoom > 0 && Math.random() < 0.6)
      g.fx.spark(this.x + rand(-6, 6), this.y - rand(4, 20), `hsl(${rand(360)},90%,65%)`);
  }
  startPounce(ax) {
    const g = this.g,
      S = g.stats;
    this.buffer = 0;
    let a = ax.m > 0.2 ? Math.atan2(ax.y, ax.x) : this.ang;
    // aim assist with pursuit prediction (T = d / pounceSpeed)
    let best = null,
      bestScore = 1e9;
    const sp = S.pdist / this.pdur;
    for (const h of g.humans) {
      if (!h.catchable() || !(h.guilty && h.flag)) continue;
      const d = dist(this, h);
      if (d > S.pdist * 1.35) continue;
      const ah = Math.atan2(h.y - this.y, h.x - this.x),
        dd = Math.abs(angDiff(a, ah));
      if (dd > 0.65) continue;
      const sc = dd * 120 + d * 0.3;
      if (sc < bestScore) {
        bestScore = sc;
        best = h;
      }
    }
    if (best) {
      const Tp = dist(this, best) / sp + 0.1;
      const px = best.x + best.vx * Tp,
        py = best.y + best.vy * Tp;
      a = Math.atan2(py - this.y, px - this.x);
    }
    this.ang = a;
    this.face = faceFromAngle(a);
    this.pdx = Math.cos(a);
    this.pdy = Math.sin(a);
    this.state = "windup";
    this.st = 0.1;
    if (this.face === "up" || this.face === "down") {
      this.sx = 1.2;
      this.sy = 0.8;
    } else {
      this.sx = 0.85;
      this.sy = 0.82;
    }
    Sound.play("windup");
    this.hidden = 0;
    this.hideT = 0;
  }
  land() {
    const g = this.g;
    this.state = "land";
    this.st = 0.12;
    this.z = 0;
    this.pcd = g.stats.pcd;
    if (this.face === "up" || this.face === "down") {
      this.sx = 1.25;
      this.sy = 0.8;
    } else {
      this.sx = 1.2;
      this.sy = 0.82;
    }
    g.fx.dust(this.x, this.y, 7);
    Sound.play("land");
    g.addNoise(this.x, this.y, 3.5 * T);
    // water splash?
    if (g.world.tileAt(this.x, this.y) === TL.WATER) g.splash();
  }
}

let HUMAN_ID = 0;
class Human {
  constructor(g, x, y, role = "civ") {
    this.id = ++HUMAN_ID;
    this.g = g;
    this.x = x;
    this.y = y;
    this.vx = 0;
    this.vy = 0;
    this.r = 10;
    this.role = role;
    this.look = makeLook(role);
    this.face = "down";
    this.ang = Math.PI / 2;
    this.phase = rand(10);
    this.spd = 0;
    this.mode = "walk";
    this.path = null;
    this.pi = 0;
    this.idle = rand(0, 1.5);
    this.timer = 0;
    this.aware = 0;
    this.guilty = false;
    this.flag = 0;
    this.ping = null;
    this.lost = 0;
    this.seenT = 0;
    this.plan = "wander";
    this.crimeT = rand(4, 9);
    this.walk = role === "scooter" ? 112 : rand(50, 68);
    this.info = CRIMES[role] || null;
    this.run = this.info ? this.info.run : 120;
    this.stamina = 1;
    this.stun = 0;
    this.hop = 0;
    this.hopV = 0;
    this.bubble = null;
    this.dead = false;
    this.off = { x: rand(-9, 9), y: rand(-9, 9) };
    this.stuck = 0;
    this.hasSnack = role === "litter";
    this.hearts = role === "magpie" ? 3 : 1;
    this.profile = role === "jay" ? "lawful" : role === "scooter" ? "scooter" : "lawful";
    this.juke = 0;
    this.smokeCD = 3;
    this.marbleCD = 4;
    this.alertedOnce = false;
    if (role === "scooter") {
      this.guilty = true;
      this.walk = 115;
    }
    this.inside = false;
    this.carry = null;
    this.offenseAt = null;
  }
  isOffender() {
    return this.role !== "civ";
  }
  catchable() {
    return !this.dead && !this.inside && this.mode !== "booked" && this.mode !== "reform";
  }
  say(text, t = 1.6, col) {
    this.bubble = { text, t, col };
  }
  tile() {
    return [Math.floor(this.x / T), Math.floor(this.y / T)];
  }
  hopUp(v = 140) {
    if (this.hop <= 0.01) this.hopV = v;
  }

  newDest(minD = 5 * T, maxD = 22 * T) {
    const w = this.g.world;
    const pool = this.role === "scooter" ? w.sideTiles : null;
    let tgt;
    if (pool) {
      for (let k = 0; k < 30; k++) {
        const t = pick(pool);
        const d = Math.hypot((t[0] + 0.5) * T - this.x, (t[1] + 0.5) * T - this.y);
        if (d > minD && d < maxD) {
          tgt = t;
          break;
        }
      }
    }
    if (!tgt) tgt = w.randomPedTile(this.x, this.y, minD, maxD);
    this.goTo(tgt[0], tgt[1]);
  }
  goTo(tx, ty, profile) {
    const [sx, sy] = this.tile();
    this.path = this.g.world.astar(sx, sy, tx, ty, profile || this.profile);
    this.pi = 0;
    return !!this.path;
  }
  steer(nx, ny, speed, dt, accel = 700) {
    const tx = nx * speed,
      ty = ny * speed;
    const dvx = tx - this.vx,
      dvy = ty - this.vy,
      dl = Math.hypot(dvx, dvy),
      st = accel * dt;
    if (dl <= st) {
      this.vx = tx;
      this.vy = ty;
    } else {
      this.vx += (dvx / dl) * st;
      this.vy += (dvy / dl) * st;
    }
  }
  followPath(dt, speed, accel) {
    if (!this.path || this.pi >= this.path.length) {
      this.steer(0, 0, 0, dt, 900);
      return true;
    }
    const [tx, ty] = this.path[this.pi];
    const last = this.pi === this.path.length - 1;
    const cx = (tx + 0.5) * T + (last ? 0 : this.off.x),
      cy = (ty + 0.5) * T + (last ? 0 : this.off.y);
    const dx = cx - this.x,
      dy = cy - this.y,
      d = Math.hypot(dx, dy);
    if (d < (last ? 6 : 14)) {
      this.pi++;
    }
    if (d > 0.01) this.steer(dx / d, dy / d, speed, dt, accel);
    return false;
  }

  update(dt) {
    if (this.dead) return;
    const g = this.g;
    if (this.bubble) {
      this.bubble.t -= dt;
      if (this.bubble.t <= 0) this.bubble = null;
    }
    if (this.hopV || this.hop > 0) {
      this.hopV -= 900 * dt;
      this.hop += this.hopV * dt;
      if (this.hop <= 0) {
        this.hop = 0;
        this.hopV = 0;
      }
    }
    this.shocked = Math.max(0, (this.shocked || 0) - dt);
    if (this.mode === "inside") {
      this.timer -= dt;
      if (this.timer <= 0) this.exitShop();
      return;
    }
    if (this.isOffender() && this.mode !== "booked" && this.mode !== "reform") this.updateAwareness(dt);
    switch (this.mode) {
      case "booked":
        this.vx *= 0.8;
        this.vy *= 0.8;
        this.timer -= dt;
        if (this.timer <= 0) g.finishBooking(this);
        break;
      case "stunned":
        this.vx *= 0.85;
        this.vy *= 0.85;
        this.stun -= dt;
        if (this.stun <= 0) {
          this.mode = this.guilty ? "flee" : "walk";
          if (this.guilty) this.say(pick(BUBBLE_SAYS.flee));
        }
        break;
      case "tired": {
        this.timer -= dt;
        const [nx, ny] = this.fleeDir(dt);
        this.steer(nx, ny, this.run * 0.3, dt, 500);
        if (Math.random() < dt * 3) g.fx.sweat(this.x, this.y - 44);
        if (this.timer <= 0) {
          this.stamina = this.role === "magpie" ? 0.8 : 0.65;
          this.mode = "flee";
        }
        break;
      }
      case "flee":
        this.updateFlee(dt);
        break;
      case "spray":
        this.updateSpray(dt);
        break;
      case "robbed":
        this.vx *= 0.8;
        this.vy *= 0.8;
        this.timer -= dt;
        if (this.timer <= 0) {
          this.mode = "walk";
          this.shocked = 0;
        }
        break;
      case "fallen":
        this.vx *= 0.8;
        this.vy *= 0.8;
        this.timer -= dt;
        if (this.timer <= 0) {
          this.mode = "walk";
          this.angry = false;
        }
        break;
      case "reform":
        this.updateReform(dt);
        break;
      case "held":
        this.vx = 0;
        this.vy = 0;
        break;
      default:
        this.updateWalk(dt);
    }
    // integrate
    this.x += this.vx * dt;
    this.y += this.vy * dt;
    g.world.collide(this, false);
    this.spd = Math.hypot(this.vx, this.vy);
    if (this.spd > 5) {
      this.ang = Math.atan2(this.vy, this.vx);
      if (this.mode !== "spray" && this.plan !== "shifty") this.face = faceFromAngle(this.ang);
    }
    this.phase += this.spd * dt * 0.12;
    // stuck detection when walking
    if (this.mode === "walk" && this.path && this.pi < this.path.length && this.spd < 8) {
      this.stuck += dt;
      if (this.stuck > 1.6) {
        this.stuck = 0;
        this.path = null;
        this.idle = 0.2;
      }
    } else this.stuck = 0;
    // scooter: flagged when the cat sees them ride on the pavement
    if (
      (this.role === "scooter" || this.role === "magpie") &&
      !this.flag &&
      this.mode !== "booked" &&
      g.catSees(this)
    )
      g.flag(this, 2, this.role === "magpie" ? "Wanted jewel thief" : "Riding on the pavement");
    // jaywalking check
    if (this.role === "jay" && this.plan === "crossing") {
      const t = g.world.tileAt(this.x, this.y);
      if ((t === TL.ROAD || t === TL.ISECT) && !this.guilty) {
        this.guilty = true;
        g.offense(this, "Jaywalking");
      }
    }
  }

  updateAwareness(dt) {
    const g = this.g,
      c = g.cat;
    if (this.mode === "stunned") return;
    let rate = 0;
    if (!c.hidden) {
      const dx = c.x - this.x,
        dy = c.y - this.y,
        d = Math.hypot(dx, dy);
      const VR = (g.night ? 5.5 : 7) * T * (this.role === "magpie" ? 1.25 : 1);
      if (d < VR) {
        const facing = this.plan === "shifty" ? 1.6 : 0.95;
        if (
          Math.abs(angDiff(this.ang, Math.atan2(dy, dx))) < facing &&
          g.world.los(this.x, this.y - 20, c.x, c.y - 10) &&
          !g.smokeBetween(this, c)
        )
          rate += (1.25 - d / VR) * 2.3;
      }
      if (d < 2.2 * T) rate += c.sneak ? 0.22 : 1.4;
      if (d < c.noise) rate += 0.9;
      if (c.sneak) rate *= 0.45;
      if (!g.onScreen(this.x, this.y)) rate *= 0.5; // fairness: offscreen suspects notice you less
    }
    const prev = this.aware;
    if (rate > 0) this.aware = Math.min(1.2, this.aware + rate * dt);
    else this.aware = Math.max(0, this.aware - 0.22 * dt);
    if (prev < 1 && this.aware >= 1) this.onAlert();
  }
  onAlert() {
    const g = this.g;
    if (this.mode === "flee" || this.mode === "tired" || this.mode === "booked") return;
    if (this.guilty) {
      this.startFlee();
      if (!this.flag && g.catSees(this)) g.flag(this, 2, "Acting suspicious");
    } else if (this.role !== "scooter") {
      // abort the plan, act innocent
      this.plan = "wander";
      this.crimeT = rand(7, 13);
      this.path = null;
      this.idle = 0.6;
      this.say("♪ ~", 1.4, "#5a7cff");
      this.happy = true;
      g.stats_.deterred++;
    }
  }
  startFlee() {
    if (this.mode === "booked" || this.dead) return;
    const first = !this.alertedOnce;
    this.mode = "flee";
    this.angry = true;
    this.alertedOnce = true;
    this.plan = "flee";
    this.happy = false;
    if (first) {
      this.say(pick(BUBBLE_SAYS.flee), 1.2, "#ff4a3a");
      this.hopUp(160);
      Sound.play("shout", this.x, this.y);
    }
    this.fleeT = 0;
    this.fleeNext = 0;
  }
  fleeDir(dt) {
    const g = this.g,
      w = g.world;
    this.fleeNext -= dt;
    if (this.fleeNext <= 0 || !this.fleeTarget) {
      this.fleeNext = 0.18;
      const [tx, ty] = this.tile();
      const cf = g.catField,
        ex = w.exitDist;
      let best = null,
        bs = -1e9;
      const k0 = w.idx(tx, ty);
      const exW = this.role === "magpie" ? (this.fleeT > 22 ? 0.4 : 0.06) : 0.3;
      for (let dy = -1; dy <= 1; dy++)
        for (let dx = -1; dx <= 1; dx++) {
          if (!dx && !dy) continue;
          const nx = tx + dx,
            ny = ty + dy;
          if (!w.walk(nx, ny)) continue;
          if (dx && dy && (!w.walk(tx + dx, ty) || !w.walk(tx, ty + dy))) continue;
          const k = w.idx(nx, ny);
          const cd = Math.min(cf[k], 40),
            ed = Math.min(ex[k], 200);
          let sc = cd * 1.0 - ed * exW + Math.random() * 0.5;
          if (cf[k0] < 4) sc += cd * 0.8; // panic: distance matters more when the cat is close
          if (w.hide[k]) sc -= 0.4;
          if (sc > bs) {
            bs = sc;
            best = [nx, ny];
          }
        }
      if (best) this.fleeTarget = { x: (best[0] + 0.5) * T, y: (best[1] + 0.5) * T };
    }
    if (!this.fleeTarget) return [0, 0];
    const dx = this.fleeTarget.x - this.x,
      dy = this.fleeTarget.y - this.y,
      d = Math.hypot(dx, dy) || 1;
    return [dx / d, dy / d];
  }
  updateFlee(dt) {
    const g = this.g,
      c = g.cat;
    this.fleeT += dt;
    if (this.info && this.info.drain && !this.layLow)
      this.stamina -= dt * this.info.drain * (g.cat.sprinting ? 1.1 : 0.85);
    if (this.stamina <= 0) {
      this.mode = "tired";
      this.timer = this.role === "magpie" ? 2.6 : 2.2;
      this.stamina = 0;
      this.say(this.role === "magpie" ? "Huff... huff..." : "*pant*", 1.5, "#5a7cff");
      return;
    }
    let [nx, ny] = this.fleeDir(dt);
    let speed = this.run * (this.boost > 0 ? 1.55 : 1);
    // lay low: when the cat is far away, walk briskly and catch their breath
    const [ctx_, cty_] = this.tile();
    const far = g.catField[g.world.idx(ctx_, cty_)] > 13 && this.role !== "scooter";
    this.layLow = far;
    if (far && this.boost <= 0) {
      speed = this.walk * 1.4;
      this.stamina = Math.min(1, this.stamina + dt * (this.info ? this.info.drain : 0.1) * 1.6);
    }
    if (this.boost > 0) this.boost -= dt;
    if (g.inSmoke(this.x, this.y) && this.role !== "magpie") speed *= 0.7;
    // juke: sidestep a cat that winds up a pounce nearby
    this.juke -= dt;
    if (
      c.state === "windup" &&
      this.juke <= 0 &&
      dist(this, c) < 3.2 * T &&
      (!this.info.minor || this.role === "scooter")
    ) {
      if (Math.random() < (this.role === "magpie" ? 0.75 : 0.35)) {
        const px = -ny,
          py = nx,
          s = Math.random() < 0.5 ? 1 : -1;
        this.vx += px * s * 260;
        this.vy += py * s * 260;
        g.fx.dust(this.x, this.y, 4);
        this.say(this.role === "magpie" ? "Too slow!" : "Whoa!", 0.8);
      }
      this.juke = 1.5;
    }
    const accel = this.role === "scooter" ? 330 : 1000;
    this.steer(nx, ny, speed, dt, accel);
    // escape via exit
    const [tx, ty] = this.tile();
    if (
      (tx <= 0 || ty <= 0 || tx >= g.world.W - 1 || ty >= g.world.H - 1) &&
      (this.role !== "magpie" || (this.fleeT > 22 && g.catField[g.world.idx(tx, ty)] > 8))
    )
      g.escape(this, "left town");
  }

  updateWalk(dt) {
    const g = this.g;
    if (this.isOffender() && this.role !== "scooter") this.thinkCrime(dt);
    let sp = this.walk;
    if (this.plan === "getaway") sp *= 1.45;
    if (this.plan === "stalk") sp *= 1.25;
    if (this.plan === "shifty") {
      this.timer -= dt;
      this.steer(0, 0, 0, dt, 600);
      this.glanceT = (this.glanceT || 0) - dt;
      if (this.glanceT <= 0) {
        this.glanceT = 0.35;
        this.glance = this.glance === 1 ? -1 : 1;
        this.face = pick(["left", "right", "down", "up"]);
        this.ang = { left: Math.PI, right: 0, down: Math.PI / 2, up: -Math.PI / 2 }[this.face];
      }
      if (this.aware > 0.6) {
        this.onAlertAbort();
        return;
      }
      if (this.timer <= 0) {
        this.glance = 0;
        this.commit();
      }
      return;
    }
    if (this.plan === "stalk" && this.victim) {
      const v = this.victim;
      if (v.dead || v.mode === "robbed") {
        this.plan = "wander";
        this.victim = null;
        this.crimeT = rand(3, 6);
      } else {
        this.repath = (this.repath || 0) - dt;
        if (this.repath <= 0) {
          this.repath = 0.6;
          const [vx, vy] = v.tile();
          this.goTo(vx, vy, "flee");
        }
        if (dist(this, v) < 22 && this.aware < 0.5) {
          this.commit();
          return;
        }
      }
    }
    const arrived = this.followPath(dt, sp, 700);
    if (arrived) {
      if (this.plan !== "wander" && this.plan !== "getaway") {
        this.arrive();
        return;
      }
      if (this.plan === "getaway") this.plan = "wander";
      this.idle -= dt;
      if (this.idle <= 0) {
        this.idle = rand(0.5, 3.5);
        this.newDest();
      }
    }
    // react to a sprinting cat brushing past
    if (this.role === "civ" && g.cat.sprinting && dist(this, g.cat) < 30 && !this.shocked) {
      this.shocked = 0.8;
      this.hopUp(120);
    }
  }
  onAlertAbort() {
    this.plan = "wander";
    this.crimeT = rand(7, 12);
    this.path = null;
    this.idle = 0.5;
    this.glance = 0;
    this.say("♪ ~", 1.4, "#5a7cff");
    this.g.stats_.deterred++;
  }

  thinkCrime(dt) {
    const g = this.g,
      w = g.world;
    if (this.plan !== "wander") return;
    this.crimeT -= dt;
    if (this.crimeT > 0 || this.aware > 0.4) return;
    switch (this.role) {
      case "litter":
        if (this.hasSnack) {
          this.plan = "shifty";
          this.timer = rand(1, 1.5);
        } else {
          this.hasSnack = true;
          this.crimeT = rand(5, 9);
        }
        break;
      case "jay": {
        const [tx, ty] = this.tile();
        let best = null,
          bd = 1e9;
        for (const cx of w.vroads)
          for (let y = 1; y < w.H - 1; y++) {
            if (
              w.tile(cx - 1, y) !== TL.SIDE ||
              w.tile(cx + 2, y) !== TL.SIDE ||
              w.tile(cx, y) !== TL.ROAD ||
              w.tile(cx + 1, y) !== TL.ROAD
            )
              continue;
            const d = Math.abs(cx - tx) + Math.abs(y - ty);
            if (d < bd) {
              bd = d;
              best = {
                a: [cx - 1, y],
                b: [cx + 2, y],
                mid: [
                  [cx, y],
                  [cx + 1, y],
                ],
              };
            }
          }
        for (const cy of w.hroads)
          for (let x = 1; x < w.W - 1; x++) {
            if (
              w.tile(x, cy - 1) !== TL.SIDE ||
              w.tile(x, cy + 2) !== TL.SIDE ||
              w.tile(x, cy) !== TL.ROAD ||
              w.tile(x, cy + 1) !== TL.ROAD
            )
              continue;
            const d = Math.abs(x - tx) + Math.abs(cy - ty) + rand(0, 3);
            if (d < bd) {
              bd = d;
              best = {
                a: [x, cy - 1],
                b: [x, cy + 2],
                mid: [
                  [x, cy],
                  [x, cy + 1],
                ],
              };
            }
          }
        if (best) {
          // start from the nearer side
          const da = Math.abs(best.a[0] - tx) + Math.abs(best.a[1] - ty),
            db = Math.abs(best.b[0] - tx) + Math.abs(best.b[1] - ty);
          const [s, e] = da < db ? [best.a, best.b] : [best.b, best.a];
          const mid = da < db ? best.mid : best.mid.slice().reverse();
          this.crossPlan = [...mid, e];
          if (this.goTo(s[0], s[1])) this.plan = "toCross";
          else this.crimeT = 3;
        } else this.crimeT = 5;
        break;
      }
      case "tagger": {
        const cands = [];
        for (const b of w.buildings)
          for (let k = 0; k < b.w; k++) {
            const fx = b.x + k,
              fy = b.y + b.h;
            if (
              fx === b.door.tx ||
              !w.walk(fx, fy) ||
              g.graffiti.some((gr) => gr.tx === fx && gr.ty === fy - 1)
            )
              continue;
            const d = Math.hypot((fx + 0.5) * T - this.x, (fy + 0.5) * T - this.y);
            if (d < 14 * T) cands.push([fx, fy, d]);
          }
        if (cands.length) {
          const c = pick(cands);
          this.wall = c;
          if (this.goTo(c[0], c[1])) this.plan = "toWall";
          else this.crimeT = 3;
        } else this.crimeT = 4;
        break;
      }
      case "pickpocket": {
        const vs = g.humans.filter(
          (h) => h.role === "civ" && h.mode === "walk" && dist(h, this) < 12 * T && dist(h, this) > 2 * T,
        );
        if (vs.length) {
          this.victim = pick(vs);
          this.plan = "stalk";
          this.repath = 0;
        } else this.crimeT = 3;
        break;
      }
      case "fish": {
        const stalls = w.stalls.filter((s) => s.t === "fishstall");
        const pool = stalls.length ? stalls : w.stalls;
        const st = pool.slice().sort((a, b) => dist(a, this) - dist(b, this))[0];
        if (st) {
          const fronts = [
            [st.tx + 1, st.ty + 1],
            [st.tx + 1, st.ty - 1],
            [st.tx, st.ty + 1],
            [st.tx + 2, st.ty + 1],
          ];
          const f = fronts.find(([x, y]) => w.walk(x, y));
          if (f && this.goTo(f[0], f[1])) {
            this.plan = "toStall";
            this.stall = st;
          } else this.crimeT = 4;
        } else this.crimeT = 6;
        break;
      }
      case "magpie": {
        if (w.jewel && this.goTo(w.jewel.door.tx, w.jewel.door.ty)) {
          this.plan = "toShop";
          this.shop = w.jewel;
        } else this.crimeT = 3;
        break;
      }
      case "shoplifter": {
        const shops = w.shops
          .filter((s) => s.kind !== "jewel")
          .sort(
            (a, b) =>
              dist2((a.door.tx + 0.5) * T, (a.door.ty + 0.5) * T, this.x, this.y) -
              dist2((b.door.tx + 0.5) * T, (b.door.ty + 0.5) * T, this.x, this.y),
          );
        const s = shops[Math.floor(Math.random() * Math.min(3, shops.length))];
        if (s && this.goTo(s.door.tx, s.door.ty)) {
          this.plan = "toShop";
          this.shop = s;
        } else this.crimeT = 4;
        break;
      }
    }
  }
  arrive() {
    switch (this.plan) {
      case "toCross":
        this.path = this.crossPlan;
        this.pi = 0;
        this.plan = "crossing";
        break;
      case "crossing":
        this.plan = "wander";
        this.crimeT = rand(10, 18);
        this.idle = 0.5;
        this.path = null;
        break;
      case "toWall":
        this.plan = "shifty";
        this.timer = rand(0.9, 1.4);
        break;
      case "toStall":
        this.plan = "shifty";
        this.timer = rand(0.6, 1.1);
        break;
      case "toShop":
        this.plan = "shifty";
        this.timer = rand(0.5, 0.9);
        break;
      case "stalk":
        this.repath = 0;
        return;
      default:
        this.plan = "wander";
        this.path = null;
    }
    this.nextAct = this.plan === "shifty" ? this.role : null;
  }
  commit() {
    const g = this.g;
    switch (this.role) {
      case "litter": {
        this.hasSnack = false;
        this.guilty = true;
        this.plan = "wander";
        this.crimeT = rand(14, 22);
        this.litterRef = g.dropLitter(this.x + rand(-6, 6), this.y + rand(2, 8));
        g.offense(this, "Littering");
        this.idle = 0.3;
        this.path = null;
        break;
      }
      case "tagger": {
        this.plan = "spraying";
        this.mode = "spray";
        this.timer = 4.5;
        this.face = "up";
        this.ang = -Math.PI / 2;
        this.guilty = true;
        const [fx, fy] = this.wall;
        this.gr = g.addGraffiti(fx, fy - 1, this.look.spray);
        g.offense(this, "Graffiti");
        break;
      }
      case "pickpocket": {
        const v = this.victim;
        this.guilty = true;
        this.carry = "wallet";
        this.plan = "getaway";
        if (v) {
          v.mode = "robbed";
          v.timer = 2.2;
          v.shocked = 2;
          v.say(pick(BUBBLE_SAYS.robbed), 2.2, "#ff4a3a");
          v.hopUp(150);
          Sound.play("shout", v.x, v.y);
        }
        this.newDest(10 * T, 25 * T);
        g.offense(this, "Pickpocketing", { report: 0.6, by: v });
        break;
      }
      case "fish": {
        this.guilty = true;
        this.carry = "fish";
        g.offense(this, "Stealing fish", { report: 0.4 });
        this.startFlee();
        break;
      }
      case "magpie":
      case "shoplifter": {
        this.mode = "inside";
        this.inside = true;
        this.timer = rand(2.5, 4);
        this.plan = "inside";
        this.vx = this.vy = 0;
        g.fx.puff(this.x, this.y - 14, 4, "#ffffff");
        break;
      }
    }
  }
  exitShop() {
    const g = this.g,
      s = this.shop;
    this.inside = false;
    this.carry = "sack";
    this.guilty = true;
    this.x = (s.door.tx + 0.5) * T;
    this.y = (s.door.ty + 0.5) * T;
    s.alarm = 6;
    Sound.play("alarm", this.x, this.y);
    g.offense(this, this.role === "magpie" ? "Jewel heist" : "Shoplifting", { report: 0.2, shop: s });
    if (this.role === "magpie") {
      g.flag(this, 2, "Jewel heist");
      g.toast("ALARM at the GEMS store!", "#b05aff", "The Magpie struck. Chase her down!");
      g.shake(0.3);
    }
    this.startFlee();
    this.stamina = 1;
  }
  updateSpray(dt) {
    const g = this.g;
    this.vx *= 0.7;
    this.vy *= 0.7;
    this.timer -= dt;
    if (this.gr) this.gr.p = Math.min(1, this.gr.p + dt / 4.5);
    if (Math.random() < dt * 25) g.fx.spray(this.x + rand(-8, 8), this.y - 48, this.look.spray);
    Sound.play("spray", this.x, this.y);
    if (this.timer <= 0) {
      this.mode = "walk";
      this.plan = "getaway";
      this.newDest(8 * T, 20 * T);
      this.crimeT = rand(14, 20);
    }
  }
  updateReform(dt) {
    const g = this.g,
      l = this.litterRef;
    if (l && !l.gone) {
      const dx = l.x - this.x,
        dy = l.y - this.y,
        d = Math.hypot(dx, dy);
      if (d < 10) {
        l.gone = true;
        g.fx.heart(this.x, this.y - 50);
        this.say(pick(BUBBLE_SAYS.reform), 1.6, "#3ab06a");
        this.finishReform();
      } else this.steer(dx / d, dy / d, this.walk, dt);
    } else {
      this.timer -= dt;
      this.steer(0, 0, 0, dt);
      if (this.timer <= 0) this.finishReform();
    }
  }
  finishReform() {
    this.role = "civ";
    this.mode = "walk";
    this.guilty = false;
    this.flag = 0;
    this.plan = "wander";
    this.angry = false;
    this.happy = true;
    this.info = null;
    this.reformed = 8;
    this.path = null;
    this.idle = 0.5;
    this.aware = 0;
    this.litterRef = null;
  }
}

class Car {
  constructor(g, lane, pos) {
    this.g = g;
    this.lane = lane;
    this.pos = pos;
    this.type =
      Math.random() < 0.12 ? "van" : Math.random() < 0.12 ? "taxi" : Math.random() < 0.05 ? "bus" : "sedan";
    this.color =
      this.type === "taxi"
        ? "#f6c63a"
        : this.type === "bus"
          ? "#e8603a"
          : pick([
              "#d94b4b",
              "#3e7bd6",
              "#e8e8e8",
              "#5aa06a",
              "#8a5ad6",
              "#333a44",
              "#f28c3a",
              "#4ac0c0",
              "#c0c0c8",
            ]);
    this.L = this.type === "van" ? 72 : this.type === "bus" ? 92 : 62;
    this.max = rand(105, 145) * (this.type === "bus" ? 0.8 : 1);
    this.speed = this.max * 0.8;
    this.wait = 0;
    this.braking = false;
    this.place();
  }
  place() {
    const l = this.lane;
    if (l.axis === "v") {
      this.x = l.c;
      this.y = this.pos;
      this.ang = l.dir > 0 ? Math.PI / 2 : -Math.PI / 2;
    } else {
      this.y = l.c;
      this.x = this.pos;
      this.ang = l.dir > 0 ? 0 : Math.PI;
    }
  }
  front() {
    return this.pos + (this.lane.dir * this.L) / 2;
  }
  update(dt) {
    const g = this.g,
      l = this.lane,
      w = g.world;
    let want = this.max;
    const f = this.front();
    // traffic lights
    const ls = g.lightState(l.axis);
    if (ls !== "g") {
      const roads = l.axis === "v" ? w.hroads : w.vroads;
      for (const r of roads) {
        const near = l.dir > 0 ? r * T - 4 : (r + 2) * T + 4;
        const dd = (near - f) * l.dir;
        if (dd > 0 && dd < (ls === "y" ? 40 : 70)) want = Math.min(want, Math.max(0, (dd - 6) * 2.2));
      }
    }
    // obstacles in lane ahead
    const look = 34 + this.speed * 0.45;
    let blockedBy = null;
    const check = (e, rad) => {
      const along = l.axis === "v" ? e.y : e.x,
        lat = l.axis === "v" ? e.x - l.c : e.y - l.c;
      if (Math.abs(lat) > 16 + rad) return;
      const dd = (along - f) * l.dir;
      if (dd > -rad && dd < look + rad) {
        want = Math.min(want, Math.max(0, (dd - rad - 4) * 2.5));
        blockedBy = blockedBy || e;
      }
    };
    const c = g.cat;
    if (c.state !== "pounce") check(c, 12);
    for (const h of g.humans) if (!h.inside && !h.dead) check(h, 12);
    for (const o of g.cars)
      if (o !== this && o.lane === l) {
        const dd = (o.pos - this.pos) * l.dir;
        if (dd > 0 && dd < (this.L + o.L) / 2 + 26 + this.speed * 0.3)
          want = Math.min(want, Math.max(0, (dd - (this.L + o.L) / 2 - 10) * 2));
      }
    this.braking = want < this.speed - 5;
    this.speed = approach(this.speed, want, (want < this.speed ? 520 : 150) * dt);
    if (blockedBy && this.speed < 10) {
      this.wait += dt;
      if (this.wait > 1.1 && (blockedBy === c || blockedBy.role) && Sound.sv(this.x, this.y, 9 * T) > 0.1) {
        Sound.play("honk", this.x, this.y);
        this.wait = -1.5;
        this.honk = 0.5;
      }
    } else this.wait = Math.max(0, this.wait - dt);
    this.honk = Math.max(0, (this.honk || 0) - dt);
    this.pos += this.speed * l.dir * dt;
    const maxP = (l.axis === "v" ? w.H : w.W) * T;
    if (this.pos > maxP + 60) this.pos = -60;
    if (this.pos < -60) this.pos = maxP + 60;
    this.place();
  }
  rect() {
    const hl = this.L / 2,
      hw = this.type === "bus" ? 18 : 16;
    return this.lane.axis === "v"
      ? { x0: this.x - hw, x1: this.x + hw, y0: this.y - hl, y1: this.y + hl }
      : { x0: this.x - hl, x1: this.x + hl, y0: this.y - hw, y1: this.y + hw };
  }
}

class Pigeon {
  constructor(x, y) {
    this.x = x;
    this.y = y;
    this.z = 0;
    this.vx = rand(-1, 1);
    this.vy = 0;
    this.vz = 0;
    this.seed = rand(100);
    this.fly = false;
    this.t = 0;
    this.hopT = rand(0.5, 2);
    this.dead = false;
  }
  update(dt, g) {
    if (this.fly) {
      this.t += dt;
      this.x += this.vx * dt;
      this.y += this.vy * dt;
      this.z += this.vz * dt;
      this.vz = Math.max(50, this.vz - 200 * dt);
      if (this.t > 3) this.dead = true;
      return;
    }
    this.hopT -= dt;
    if (this.hopT <= 0) {
      this.hopT = rand(0.6, 2.2);
      this.x += rand(-8, 8);
      this.y += rand(-6, 6);
      this.vx = rand(-1, 1);
    }
    const c = g.cat,
      d = dist(this, c);
    if (d < (c.sprinting ? 120 : c.sneak ? 28 : 64) && !c.hidden && (c.spd > 30 || d < 30))
      this.scare(c.x, c.y, g);
    else
      for (const h of g.humans)
        if (h.mode === "flee" && dist(h, this) < 60) {
          this.scare(h.x, h.y, g);
          break;
        }
  }
  scare(fx, fy, g) {
    if (this.fly) return;
    this.fly = true;
    const a = Math.atan2(this.y - fy, this.x - fx) + rand(-0.6, 0.6);
    this.vx = Math.cos(a) * rand(120, 180);
    this.vy = Math.sin(a) * rand(120, 180) - 40;
    this.vz = 160;
    Sound.play("flap", this.x, this.y);
    if (g) {
      g.stats_.pigeons++;
      g.fx.feather(this.x, this.y - 6);
    }
  }
}
