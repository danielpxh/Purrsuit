/* ============ PARTICLES & FLOATING TEXT ============ */
class FX {
  constructor() {
    this.p = [];
    this.texts = [];
  }
  add(o) {
    if (this.p.length < 1200) {
      o.l = 0;
      this.p.push(o);
    }
  }
  dust(x, y, n = 4) {
    for (let i = 0; i < n; i++)
      this.add({
        k: "dust",
        x: x + rand(-6, 6),
        y: y + rand(-2, 2),
        vx: rand(-50, 50),
        vy: rand(-35, 5),
        m: rand(0.3, 0.6),
        s: rand(3, 6.5),
        c: "#efe7d6",
      });
  }
  spark(x, y, c) {
    this.add({ k: "spark", x, y, vx: rand(-30, 30), vy: rand(-70, -10), m: 0.5, s: rand(1.5, 3), c });
  }
  puff(x, y, n = 6, c = "#ffffff") {
    for (let i = 0; i < n; i++)
      this.add({
        k: "puff",
        x: x + rand(-8, 8),
        y: y + rand(-8, 8),
        vx: rand(-40, 40),
        vy: rand(-40, 10),
        m: rand(0.4, 0.7),
        s: rand(7, 13),
        c,
      });
  }
  smoke(x, y, n = 18) {
    for (let i = 0; i < n; i++) {
      const a = rand(TAU),
        d = rand(0, 50);
      this.add({
        k: "smoke",
        x: x + Math.cos(a) * d,
        y: y + Math.sin(a) * d * 0.7,
        vx: Math.cos(a) * rand(5, 25),
        vy: Math.sin(a) * rand(5, 20) - 6,
        m: rand(3, 4.2),
        s: rand(22, 38),
        c: pick(["#8a86a0", "#a29eb8", "#6e6a84"]),
      });
    }
  }
  sweat(x, y) {
    this.add({
      k: "drop",
      x: x + rand(-8, 8),
      y,
      vx: rand(-30, 30),
      vy: rand(-60, -30),
      m: 0.6,
      s: 3,
      c: "#7ac8ff",
      grav: 260,
    });
  }
  heart(x, y) {
    this.add({ k: "heart", x, y, vx: rand(-10, 10), vy: -40, m: 1.3, s: 7, c: "#ff5a7a" });
  }
  stars(x, y, n = 8) {
    for (let i = 0; i < n; i++) {
      const a = (i / n) * TAU + rand(-0.2, 0.2);
      this.add({
        k: "star",
        x,
        y,
        vx: Math.cos(a) * rand(90, 170),
        vy: Math.sin(a) * rand(90, 170) - 30,
        m: rand(0.4, 0.7),
        s: rand(4, 7),
        c: "#ffd23f",
        rot: rand(TAU),
        vr: rand(-8, 8),
      });
    }
  }
  confetti(x, y, n = 30) {
    for (let i = 0; i < n; i++)
      this.add({
        k: "conf",
        x,
        y,
        vx: rand(-180, 180),
        vy: rand(-320, -120),
        m: rand(1, 1.8),
        s: rand(3, 6),
        c: pick(["#ff4a6a", "#ffd23f", "#2747c9", "#3ad07a", "#ff8a3a", "#b05aff"]),
        rot: rand(TAU),
        vr: rand(-12, 12),
        grav: 420,
      });
  }
  feather(x, y) {
    this.add({
      k: "feather",
      x,
      y,
      vx: rand(-20, 20),
      vy: rand(-20, 0),
      m: 1.4,
      s: 4,
      c: "#c8cede",
      rot: rand(TAU),
      vr: rand(-3, 3),
      grav: 30,
    });
  }
  spray(x, y, c) {
    this.add({ k: "mist", x, y, vx: rand(-15, 15), vy: rand(-25, -5), m: 0.5, s: rand(2, 4), c });
  }
  ring(x, y, r, c = "#ffffff") {
    this.add({ k: "ring", x, y, vx: 0, vy: 0, m: 0.45, s: r, c });
  }
  paper(x, y) {
    for (let i = 0; i < 3; i++)
      this.add({
        k: "paper",
        x,
        y,
        vx: rand(-60, 60),
        vy: rand(-160, -80),
        m: 1.1,
        s: 7,
        c: "#ffffff",
        rot: rand(TAU),
        vr: rand(-6, 6),
        grav: 300,
      });
  }
  coins(x, y, n = 6) {
    for (let i = 0; i < n; i++)
      this.add({
        k: "coin",
        x,
        y,
        vx: rand(-90, 90),
        vy: rand(-220, -120),
        m: 0.9,
        s: 4,
        c: "#ffd23f",
        grav: 520,
        floor: y + rand(4, 14),
      });
  }
  text(x, y, str, col = "#fff", size = 18, m = 1.3) {
    this.texts.push({ x, y, str, col, size, l: 0, m });
  }
  update(dt) {
    for (const p of this.p) {
      p.l += dt;
      p.x += p.vx * dt;
      p.y += p.vy * dt;
      if (p.grav) p.vy += p.grav * dt;
      if (p.floor && p.y > p.floor) {
        p.y = p.floor;
        p.vy *= -0.35;
        p.vx *= 0.6;
      }
      if (p.k === "dust" || p.k === "puff") {
        p.vx *= 0.92;
        p.vy *= 0.92;
      }
      if (p.k === "smoke") {
        p.vx *= 0.98;
        p.vy *= 0.98;
      }
      if (p.k === "feather") {
        p.vx = Math.sin(p.l * 5) * 30;
      }
      if (p.rot !== undefined) p.rot += (p.vr || 0) * dt;
    }
    this.p = this.p.filter((p) => p.l < p.m);
    for (const t of this.texts) {
      t.l += dt;
      t.y -= dt * (40 / (1 + t.l * 2));
    }
    this.texts = this.texts.filter((t) => t.l < t.m);
  }
  draw(g, layer) {
    for (const p of this.p) {
      const smokeLayer = p.k === "smoke";
      if ((layer === "smoke") !== smokeLayer) continue;
      const k = p.l / p.m,
        a = 1 - k;
      g.globalAlpha = clamp(a, 0, 1);
      switch (p.k) {
        case "dust":
        case "puff":
          circ(g, p.x, p.y, p.s * (0.6 + k * 0.8));
          g.fillStyle = p.c;
          g.fill();
          break;
        case "smoke":
          g.globalAlpha = clamp(Math.min(1, (1 - k) * 2.2) * 0.85, 0, 1);
          circ(g, p.x, p.y, p.s * (0.8 + k * 0.5));
          g.fillStyle = p.c;
          g.fill();
          break;
        case "spark":
        case "mist":
          circ(g, p.x, p.y, p.s);
          g.fillStyle = p.c;
          g.fill();
          break;
        case "drop":
          ell(g, p.x, p.y, 2, 3);
          g.fillStyle = p.c;
          g.fill();
          break;
        case "heart": {
          g.save();
          g.translate(p.x, p.y);
          const s = p.s * (1 + Math.sin(p.l * 10) * 0.1);
          g.beginPath();
          g.moveTo(0, s * 0.4);
          g.bezierCurveTo(-s * 1.2, -s * 0.4, -s * 0.4, -s * 1.2, 0, -s * 0.4);
          g.bezierCurveTo(s * 0.4, -s * 1.2, s * 1.2, -s * 0.4, 0, s * 0.4);
          blob(g, p.c, 1.4);
          g.restore();
          break;
        }
        case "star":
          g.save();
          g.translate(p.x, p.y);
          g.rotate(p.rot);
          star(g, 0, 0, p.s, p.s * 0.45);
          blob(g, p.c, 1.2);
          g.restore();
          break;
        case "conf":
          g.save();
          g.translate(p.x, p.y);
          g.rotate(p.rot);
          g.fillStyle = p.c;
          g.fillRect(-p.s / 2, -p.s / 4, p.s, p.s / 2);
          g.restore();
          break;
        case "paper":
          g.save();
          g.translate(p.x, p.y);
          g.rotate(p.rot);
          g.fillStyle = "#fff";
          g.fillRect(-5, -6, 10, 12);
          g.strokeStyle = INK;
          g.lineWidth = 1;
          g.strokeRect(-5, -6, 10, 12);
          g.fillStyle = "#ff4a3a";
          g.fillRect(-3, -3, 6, 1.5);
          g.restore();
          break;
        case "feather":
          g.save();
          g.translate(p.x, p.y);
          g.rotate(p.rot);
          ell(g, 0, 0, 4, 1.5);
          g.fillStyle = p.c;
          g.fill();
          g.restore();
          break;
        case "ring":
          g.globalAlpha = a * 0.9;
          circ(g, p.x, p.y, p.s * easeOutCubic(k));
          g.strokeStyle = p.c;
          g.lineWidth = 6 * a + 1;
          g.stroke();
          break;
        case "coin":
          circ(g, p.x, p.y, p.s);
          blob(g, p.c, 1.2);
          break;
      }
    }
    g.globalAlpha = 1;
  }
  drawTexts(g) {
    for (const t of this.texts) {
      const k = t.l / t.m;
      const sc = k < 0.15 ? easeOutBack(k / 0.15) : 1;
      g.globalAlpha = k > 0.75 ? (1 - k) / 0.25 : 1;
      g.save();
      g.translate(t.x, t.y);
      g.scale(sc, sc);
      g.font = `${t.size}px "Lilita One", sans-serif`;
      g.textAlign = "center";
      g.textBaseline = "middle";
      g.lineWidth = 4;
      g.strokeStyle = INK;
      g.lineJoin = "round";
      g.strokeText(t.str, 0, 0);
      g.fillStyle = t.col;
      g.fillText(t.str, 0, 0);
      g.restore();
    }
    g.globalAlpha = 1;
  }
}
