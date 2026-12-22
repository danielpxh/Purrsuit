/* ============ ART: every model is drawn in code ============ */
const FH = 58; // facade height in px
function rr(g, x, y, w, h, r) {
  g.beginPath();
  g.roundRect ? g.roundRect(x, y, w, h, r) : g.rect(x, y, w, h);
}
function blob(g, fill, lw = 1.6, stroke = INK) {
  g.fillStyle = fill;
  g.fill();
  if (lw) {
    g.lineWidth = lw;
    g.strokeStyle = stroke;
    g.stroke();
  }
}
function circ(g, x, y, r) {
  g.beginPath();
  g.arc(x, y, r, 0, TAU);
}
function ell(g, x, y, rx, ry, rot = 0) {
  g.beginPath();
  g.ellipse(x, y, Math.max(0.1, rx), Math.max(0.1, ry), rot, 0, TAU);
}
function limb(g, x1, y1, x2, y2, w, col) {
  g.lineCap = "round";
  g.strokeStyle = INK;
  g.lineWidth = w + 3;
  g.beginPath();
  g.moveTo(x1, y1);
  g.lineTo(x2, y2);
  g.stroke();
  g.strokeStyle = col;
  g.lineWidth = w;
  g.beginPath();
  g.moveTo(x1, y1);
  g.lineTo(x2, y2);
  g.stroke();
}
function star(g, x, y, r1, r2, n = 5, rot = -Math.PI / 2) {
  g.beginPath();
  for (let i = 0; i < n * 2; i++) {
    const a = rot + (i * Math.PI) / n,
      r = i % 2 ? r2 : r1;
    g.lineTo(x + Math.cos(a) * r, y + Math.sin(a) * r);
  }
  g.closePath();
}

/* ---------- world cache ---------- */
function renderWorldCache(w) {
  const c = document.createElement("canvas");
  c.width = w.W * T;
  c.height = w.H * T;
  const g = c.getContext("2d");
  const R = mulberry32(4242);
  const grass = w.theme.grass;
  for (let y = 0; y < w.H; y++) for (let x = 0; x < w.W; x++) drawTile(g, w, x, y, R, grass);
  // shadows of buildings (sun from upper-left)
  g.fillStyle = "rgba(25,20,50,0.22)";
  for (const b of w.buildings) {
    const x1 = (b.x + b.w) * T,
      y0 = b.y * T,
      y1 = (b.y + b.h) * T;
    g.beginPath();
    g.moveTo(x1, y0 + 6);
    g.lineTo(x1 + 16, y0 + 22);
    g.lineTo(x1 + 16, y1 + 10);
    g.lineTo(x1 - 4, y1 + 10);
    g.lineTo(x1 - 4, y1);
    g.lineTo(x1, y1);
    g.closePath();
    g.fill();
    g.fillRect(b.x * T + 6, y1, b.w * T - 6, 8);
  }
  for (const p of w.props) if (p.tall) drawPropShadow(g, p);
  for (const b of w.buildings) drawBuilding(g, b, R);
  const sorted = w.props.filter((p) => !p.tall).sort((a, b) => a.y - b.y);
  for (const p of sorted) drawProp(g, p, R);
  return c;
}

function drawTile(g, w, x, y, R, grass) {
  const t = w.tile(x, y),
    px = x * T,
    py = y * T;
  const spk = (col, n, sz = 2) => {
    g.fillStyle = col;
    for (let i = 0; i < n; i++) g.fillRect(px + R() * T, py + R() * T, sz, sz);
  };
  const roadish = (tt) => tt === TL.ROAD || tt === TL.CROSS || tt === TL.ISECT;
  switch (t) {
    case TL.WALL: {
      g.fillStyle = "#3c6a3e";
      g.fillRect(px, py, T, T);
      for (let i = 0; i < 5; i++) {
        circ(g, px + R() * T, py + R() * T, 8 + R() * 8);
        g.fillStyle = R() < 0.5 ? "#4b7d48" : "#335c35";
        g.fill();
      }
      spk("#6ea05f", 6, 3);
      break;
    }
    case TL.SIDE: {
      g.fillStyle = "#ddd6c8";
      g.fillRect(px, py, T, T);
      g.fillStyle = "#cbc3b3";
      g.fillRect(px, py + T / 2 - 1, T, 2);
      g.fillRect(px + T / 2 - 1, py, 2, T);
      g.fillRect(px, py, T, 1);
      g.fillRect(px, py, 1, T);
      spk("#c4bcac", 6);
      if (R() < 0.08) {
        g.strokeStyle = "#bdb5a4";
        g.lineWidth = 1;
        g.beginPath();
        g.moveTo(px + 6, py + 10);
        g.lineTo(px + 16, py + 18);
        g.lineTo(px + 14, py + 26);
        g.stroke();
      }
      for (const [dx, dy] of [
        [1, 0],
        [-1, 0],
        [0, 1],
        [0, -1],
      ]) {
        const nt = w.tile(x + dx, y + dy);
        if (roadish(nt)) {
          g.fillStyle = "#a79f90";
          if (dx === 1) g.fillRect(px + T - 4, py, 4, T);
          if (dx === -1) g.fillRect(px, py, 4, T);
          if (dy === 1) g.fillRect(px, py + T - 4, T, 4);
          if (dy === -1) g.fillRect(px, py, T, 4);
        }
        if (nt === TL.WATER) {
          g.fillStyle = "#8a7a66";
          if (dy === 1) g.fillRect(px, py + T - 5, T, 5);
          if (dx === 1) g.fillRect(px + T - 5, py, 5, T);
          if (dx === -1) g.fillRect(px, py, 5, T);
        }
      }
      break;
    }
    case TL.ROAD:
    case TL.ISECT:
    case TL.CROSS: {
      g.fillStyle = "#555a65";
      g.fillRect(px, py, T, T);
      spk("#5f6470", 14);
      spk("#4b4f59", 10);
      const isV = w.vroads.some((c) => x === c || x === c + 1),
        isH = w.hroads.some((c) => y === c || y === c + 1);
      if (t === TL.ROAD && isV && !isH) {
        if (w.vroads.includes(x) && y % 2 === 0) {
          g.fillStyle = "#f2c94c";
          g.fillRect(px + T - 2, py + 8, 4, 30);
        }
        g.fillStyle = "rgba(235,235,235,0.7)";
        if (w.vroads.includes(x)) g.fillRect(px + 4, py, 2, T);
        else g.fillRect(px + T - 6, py, 2, T);
      }
      if (t === TL.ROAD && isH && !isV) {
        if (w.hroads.includes(y) && x % 2 === 0) {
          g.fillStyle = "#f2c94c";
          g.fillRect(px + 8, py + T - 2, 30, 4);
        }
        g.fillStyle = "rgba(235,235,235,0.7)";
        if (w.hroads.includes(y)) g.fillRect(px, py + 4, T, 2);
        else g.fillRect(px, py + T - 6, T, 2);
      }
      if (t === TL.CROSS) {
        g.fillStyle = "#f4f1e8";
        const o = w.cross[w.idx(x, y)];
        if (o === 1) for (let i = 0; i < 4; i++) g.fillRect(px + 3 + i * 12, py + 5, 7, T - 10);
        else for (let i = 0; i < 4; i++) g.fillRect(px + 5, py + 3 + i * 12, T - 10, 7);
      }
      // manhole
      if (t === TL.ISECT && R() < 0.12) {
        circ(g, px + 24, py + 24, 9);
        g.fillStyle = "#4a4e57";
        g.fill();
        g.strokeStyle = "#3d4049";
        g.lineWidth = 2;
        g.stroke();
      }
      break;
    }
    case TL.GRASS: {
      g.fillStyle = grass;
      g.fillRect(px, py, T, T);
      g.strokeStyle = shade(grass, -0.18);
      g.lineWidth = 1.5;
      for (let i = 0; i < 7; i++) {
        const bx = px + R() * T,
          by = py + R() * T;
        g.beginPath();
        g.moveTo(bx - 2, by);
        g.lineTo(bx, by - 4);
        g.lineTo(bx + 2, by);
        g.stroke();
      }
      if (R() < 0.25) {
        const fc = pick(["#fff4b0", "#ffb3c7", "#ffffff", "#c6b3ff"]);
        for (let i = 0; i < 3; i++) {
          circ(g, px + R() * T, py + R() * T, 2);
          g.fillStyle = fc;
          g.fill();
        }
      }
      break;
    }
    case TL.PATH: {
      g.fillStyle = "#e6d2a3";
      g.fillRect(px, py, T, T);
      spk("#d4bf8d", 18);
      spk("#f2e2bb", 8);
      break;
    }
    case TL.PLAZA: {
      g.fillStyle = "#e7d4b8";
      g.fillRect(px, py, T, T);
      g.fillStyle = (x + y) % 2 ? "#dcc5a3" : "#ead9bf";
      g.fillRect(px + 2, py + 2, T / 2 - 3, T / 2 - 3);
      g.fillRect(px + T / 2 + 1, py + T / 2 + 1, T / 2 - 3, T / 2 - 3);
      g.fillStyle = (x + y) % 2 ? "#ead9bf" : "#dcc5a3";
      g.fillRect(px + T / 2 + 1, py + 2, T / 2 - 3, T / 2 - 3);
      g.fillRect(px + 2, py + T / 2 + 1, T / 2 - 3, T / 2 - 3);
      break;
    }
    case TL.ALLEY: {
      g.fillStyle = "#7e7874";
      g.fillRect(px, py, T, T);
      for (let j = 0; j < 4; j++)
        for (let i = 0; i < 4; i++) {
          rr(g, px + i * 12 + (j % 2) * 6 - 3, py + j * 12 + 1, 10, 10, 3);
          g.fillStyle = R() < 0.5 ? "#8b8580" : "#857f7a";
          g.fill();
        }
      break;
    }
    case TL.PIER: {
      g.fillStyle = "#b5804e";
      g.fillRect(px, py, T, T);
      g.fillStyle = "#946237";
      for (let i = 0; i < 4; i++) g.fillRect(px + i * 12, py, 1.5, T);
      g.fillStyle = "#6b4526";
      for (let i = 0; i < 4; i++) {
        g.fillRect(px + i * 12 + 4, py + 6, 2, 2);
        g.fillRect(px + i * 12 + 4, py + T - 8, 2, 2);
      }
      spk("#c4925f", 5);
      break;
    }
    case TL.LOT: {
      g.fillStyle = "#5d626c";
      g.fillRect(px, py, T, T);
      spk("#676c77", 10);
      const above = w.tile(x, y - 1),
        below = w.tile(x, y + 1);
      const bay =
        w.props.some((p) => p.t === "parked" && p.tx === x && (p.ty === y || p.ty + 1 === y)) ||
        ((above !== TL.LOT || below !== TL.LOT) &&
          (w.tile(x, y - 2) !== TL.LOT || w.tile(x, y + 2) !== TL.LOT));
      if (bay) {
        g.fillStyle = "#e8e8e8";
        g.fillRect(px, py + 2, 2, T - 4);
      }
      break;
    }
    case TL.WATER: {
      g.fillStyle = "#3f8fc8";
      g.fillRect(px, py, T, T);
      g.strokeStyle = "#69b2e2";
      g.lineWidth = 2;
      for (let i = 0; i < 2; i++) {
        const wx = px + R() * 34 + 4,
          wy = py + R() * 38 + 6;
        g.beginPath();
        g.arc(wx, wy, 5, Math.PI * 1.1, Math.PI * 1.9);
        g.stroke();
      }
      for (const [dx, dy] of [
        [1, 0],
        [-1, 0],
        [0, 1],
        [0, -1],
      ]) {
        const nt = w.tile(x + dx, y + dy);
        if (nt !== TL.WATER && nt !== TL.WALL) {
          g.fillStyle = "rgba(255,255,255,0.45)";
          if (dx === 1) g.fillRect(px + T - 4, py, 4, T);
          if (dx === -1) g.fillRect(px, py, 4, T);
          if (dy === 1) g.fillRect(px, py + T - 4, T, 4);
          if (dy === -1) g.fillRect(px, py, T, 4);
        }
      }
      break;
    }
    case TL.BLDG:
      g.fillStyle = "#333";
      g.fillRect(px, py, T, T);
      break;
  }
}

function drawBuilding(g, b, R) {
  const r = mulberry32(b.seed);
  const X = b.x * T,
    Y = b.y * T,
    Wd = b.w * T,
    Hd = b.h * T;
  const fy = Y + Hd - FH; // facade top
  const look = b.kind === "shop" || b.kind === "fish" ? SHOP_LOOKS[b.sign] : null;
  const wall =
    b.kind === "tower"
      ? "#8ea3b8"
      : b.kind === "bank"
        ? "#e9e2cf"
        : b.kind === "jewel"
          ? "#5b3a7a"
          : b.kind === "fish"
            ? "#3f9a9a"
            : look
              ? look.wall
              : b.color;
  // ---- roof
  g.lineJoin = "round";
  if (b.kind === "home") {
    rr(g, X + 1, Y + 1, Wd - 2, Hd - FH - 1, 4);
    blob(g, b.roof, 2);
    const mid = Y + (Hd - FH) / 2;
    g.fillStyle = shade(b.roof, 0.15);
    g.fillRect(X + 3, Y + 3, Wd - 6, mid - Y - 3);
    g.strokeStyle = shade(b.roof, -0.25);
    g.lineWidth = 1;
    for (let yy = Y + 9; yy < Y + Hd - FH - 2; yy += 8) {
      g.beginPath();
      g.moveTo(X + 4, yy);
      g.lineTo(X + Wd - 4, yy);
      g.stroke();
      for (let xx = X + 6 + ((yy / 8) % 2) * 6; xx < X + Wd - 4; xx += 12) {
        g.beginPath();
        g.moveTo(xx, yy);
        g.lineTo(xx, yy - 8);
        g.stroke();
      }
    }
    g.strokeStyle = shade(b.roof, -0.4);
    g.lineWidth = 3;
    g.beginPath();
    g.moveTo(X + 4, mid);
    g.lineTo(X + Wd - 4, mid);
    g.stroke();
    // chimney
    const cx = X + 10 + r() * (Wd - 30);
    rr(g, cx, Y + 10, 12, 14, 2);
    blob(g, "#9a5a48", 1.5);
    g.fillStyle = "#3a2a2a";
    g.fillRect(cx + 2, Y + 12, 8, 4);
  } else {
    const roofCol =
      b.kind === "tower"
        ? "#6c7380"
        : b.kind === "bank"
          ? "#d8cfb8"
          : b.kind === "jewel"
            ? "#463058"
            : look
              ? look.roof
              : "#b9b3aa";
    rr(g, X + 1, Y + 1, Wd - 2, Hd - FH - 1, 3);
    blob(g, shade(wall, -0.2), 2);
    rr(g, X + 6, Y + 6, Wd - 12, Hd - FH - 10, 2);
    g.fillStyle = roofCol;
    g.fill();
    g.fillStyle = shade(roofCol, -0.08);
    for (let i = 0; i < 30; i++) g.fillRect(X + 8 + r() * (Wd - 16), Y + 8 + r() * (Hd - FH - 16), 2, 2);
    if (b.kind === "tower") {
      g.strokeStyle = shade(roofCol, -0.2);
      g.lineWidth = 1;
      for (let xx = X + 18; xx < X + Wd - 8; xx += 18) {
        g.beginPath();
        g.moveTo(xx, Y + 7);
        g.lineTo(xx, Y + Hd - FH - 4);
        g.stroke();
      }
      if (Wd >= 144) {
        circ(g, X + Wd / 2, Y + (Hd - FH) / 2 + 2, 26);
        g.fillStyle = "#555c68";
        g.fill();
        g.strokeStyle = "#f2c94c";
        g.lineWidth = 3;
        g.stroke();
        g.fillStyle = "#f2c94c";
        g.font = '26px "Lilita One", sans-serif';
        g.textAlign = "center";
        g.textBaseline = "middle";
        g.fillText("H", X + Wd / 2, Y + (Hd - FH) / 2 + 4);
      } else {
        rr(g, X + Wd - 40, Y + 14, 26, 26, 4);
        blob(g, "#9aa3b0", 1.5);
        g.fillStyle = "#7a828e";
        g.fillRect(X + Wd - 36, Y + 18, 18, 4);
      }
    } else if (b.kind === "bank") {
      for (let i = 0; i < Math.floor(b.w); i++) {
        rr(g, X + 14 + i * 48, Y + 16, 26, 26, 4);
        blob(g, "#a9d4ea", 1.5);
        g.strokeStyle = "#fff";
        g.lineWidth = 1;
        g.beginPath();
        g.moveTo(X + 18 + i * 48, Y + 20);
        g.lineTo(X + 30 + i * 48, Y + 32);
        g.stroke();
      }
    } else if (b.kind === "jewel") {
      star(g, X + Wd / 2, Y + (Hd - FH) / 2 + 2, 22, 9, 4);
      blob(g, "#a7e8ff", 2);
    } else if (look) {
      // a board on the roof with a big picture of what the shop sells
      const rh = Hd - FH,
        bs = Math.min(Wd - 22, rh - 16, 66),
        bx = X + Wd / 2,
        by = Y + rh / 2 + 1;
      if (Wd >= 2 * T) {
        const ax = X + 12,
          ay = Y + 12;
        rr(g, ax, ay, 24, 18, 3);
        blob(g, "#d9dde2", 1.5);
        circ(g, ax + 12, ay + 9, 6);
        g.fillStyle = "#9aa1aa";
        g.fill();
      }
      rr(g, bx - bs / 2 + 2, by - bs / 2 + 4, bs, bs, 9);
      g.fillStyle = "rgba(0,0,0,0.18)";
      g.fill();
      rr(g, bx - bs / 2, by - bs / 2, bs, bs, 9);
      blob(g, look.signBg, 2);
      rr(g, bx - bs / 2 + 4, by - bs / 2 + 4, bs - 8, bs - 8, 6);
      g.strokeStyle = look.signFg;
      g.lineWidth = 1.5;
      g.stroke();
      g.save();
      g.translate(bx, by);
      const k = (bs - 12) / 36;
      g.scale(k, k);
      drawShopIcon(g, SHOP_GOODS[b.sign] || "generic");
      g.restore();
    } else {
      // AC units and vents
      const n = 1 + Math.floor(r() * Math.min(3, b.w));
      for (let i = 0; i < n; i++) {
        const ax = X + 12 + r() * (Wd - 44),
          ay = Y + 12 + r() * (Hd - FH - 40);
        rr(g, ax, ay, 24, 18, 3);
        blob(g, "#d9dde2", 1.5);
        circ(g, ax + 12, ay + 9, 6);
        g.fillStyle = "#9aa1aa";
        g.fill();
        g.strokeStyle = "#6d747d";
        g.lineWidth = 1;
        g.beginPath();
        g.moveTo(ax + 6, ay + 9);
        g.lineTo(ax + 18, ay + 9);
        g.moveTo(ax + 12, ay + 3);
        g.lineTo(ax + 12, ay + 15);
        g.stroke();
      }
      if (r() < 0.5) {
        circ(g, X + Wd - 16, Y + 16, 5);
        blob(g, "#8b9097", 1.2);
      }
      if (r() < 0.3) {
        // little rooftop garden
        for (let i = 0; i < 3; i++) {
          circ(g, X + 16 + i * 10, Y + Hd - FH - 14, 6);
          blob(g, "#5fa35a", 1);
        }
      }
    }
  }
  // ---- facade
  rr(g, X + 1, fy, Wd - 2, FH, 2);
  blob(g, wall, 2);
  g.fillStyle = shade(wall, 0.15);
  g.fillRect(X + 3, fy + 2, Wd - 6, 4);
  g.fillStyle = shade(wall, -0.18);
  g.fillRect(X + 3, fy + FH - 6, Wd - 6, 5);
  const doorX = (b.door.tx + 0.5) * T;
  const winY = fy + 14;
  const drawWindow = (cx, w2, h2, lit) => {
    rr(g, cx - w2 / 2, winY, w2, h2, 2);
    blob(g, lit ? "#ffe9a6" : "#8fc3e0", 1.5);
    g.fillStyle = "rgba(255,255,255,0.5)";
    g.fillRect(cx - w2 / 2 + 3, winY + 3, 3, h2 - 6);
    g.strokeStyle = INK;
    g.lineWidth = 1;
    g.beginPath();
    g.moveTo(cx, winY);
    g.lineTo(cx, winY + h2);
    g.stroke();
  };
  if (b.kind === "home") {
    for (let k = 0; k < b.w; k++) {
      const cx = X + k * T + T / 2;
      if (Math.abs(cx - doorX) < 2) continue;
      drawWindow(cx, 22, 20, false);
      g.fillStyle = shade(b.roof, 0.1);
      g.fillRect(cx - 17, winY, 5, 20);
      g.fillRect(cx + 12, winY, 5, 20);
      rr(g, cx - 13, winY + 22, 26, 6, 2);
      blob(g, "#8a5a3a", 1);
      for (let i = 0; i < 4; i++) {
        circ(g, cx - 9 + i * 6, winY + 21, 2.5);
        g.fillStyle = pick(["#ff7aa0", "#ffd24a", "#ffffff"]);
        g.fill();
      }
    }
    rr(g, doorX - 10, fy + 18, 20, FH - 20, 3);
    blob(g, "#7a4a2e", 1.6);
    circ(g, doorX + 5, fy + 38, 1.6);
    g.fillStyle = "#f2c94c";
    g.fill();
  } else if (b.kind === "tower") {
    for (let xx = X + 8; xx < X + Wd - 10; xx += 16)
      for (let yy = fy + 8; yy < fy + FH - 22; yy += 14) {
        g.fillStyle = r() < 0.4 ? "#cfe6f5" : "#6f9fc4";
        g.fillRect(xx, yy, 12, 10);
      }
    rr(g, doorX - 14, fy + 30, 28, FH - 32, 2);
    blob(g, "#a8d0ea", 1.5);
    g.strokeStyle = INK;
    g.lineWidth = 1;
    g.beginPath();
    g.moveTo(doorX, fy + 30);
    g.lineTo(doorX, fy + FH - 2);
    g.stroke();
  } else if (b.kind === "bank") {
    for (let xx = X + 10; xx < X + Wd - 8; xx += 22) {
      rr(g, xx, fy + 20, 8, FH - 22, 1);
      blob(g, "#fbf8ef", 1.2);
    }
    rr(g, doorX - 12, fy + 24, 24, FH - 26, 2);
    blob(g, "#6b4a2a", 1.5);
    sign(g, X + Wd / 2, fy + 10, "BANK", "#24346e", "#f2c94c");
  } else {
    // shops: display windows, awning, sign
    const awn =
      b.kind === "jewel"
        ? "#b48ad9"
        : b.kind === "fish"
          ? "#e8f4f8"
          : look
            ? look.awn
            : pick(["#e94e4e", "#3b8fd9", "#f2a93b", "#4fb06d", "#c05fd0", "#ef7f3a"]);
    for (let k = 0; k < b.w; k++) {
      const cx = X + k * T + T / 2;
      if (Math.abs(cx - doorX) < 2) continue;
      rr(g, cx - 19, fy + 22, 38, 26, 2);
      blob(g, b.kind === "jewel" ? "#2b1d3a" : look ? look.win : "#bfe3f2", 1.5);
      // goods in window: shops show what they sell
      if (b.kind === "jewel") {
        for (let i = 0; i < 3; i++) {
          star(g, cx - 10 + i * 10, fy + 36, 4, 1.6, 4);
          g.fillStyle = pick(["#a7e8ff", "#ffd1f0", "#fff3a6"]);
          g.fill();
        }
      } else drawShopGoods(g, SHOP_GOODS[b.sign] || "generic", cx, fy + 35, k);
    }
    rr(g, doorX - 11, fy + 22, 22, FH - 24, 2);
    blob(g, "#9fd2ea", 1.5);
    g.strokeStyle = INK;
    g.lineWidth = 1;
    g.strokeRect(doorX - 7, fy + 27, 14, 12);
    // awning
    drawAwning(g, X, fy, Wd, look ? look.style : "stripe", awn, look ? look.awn2 : "#ffffff");
    const sc =
      b.kind === "jewel"
        ? ["#2b1d3a", "#ffd1f0"]
        : b.kind === "fish"
          ? ["#1f5f7a", "#ffffff"]
          : look
            ? [look.signBg, look.signFg]
            : ["#fffaf0", INK];
    sign(g, X + Wd / 2, fy + 1, b.sign || "SHOP", sc[0], sc[1]);
    if (b.kind === "fish") {
      drawFish(g, X + Wd / 2 + 34, fy + 2, 0.8, "#ff8c5a");
    }
  }
}
const SHOP_GOODS = {
  CAFE: "coffee",
  BAKERY: "bread",
  FLOWERS: "flower",
  TOYS: "toy",
  BOOKS: "book",
  GROCER: "veg",
  DELI: "deli",
  PHARMACY: "pill",
  ARCADE: "arcade",
  HATS: "hat",
  RECORDS: "record",
  YARN: "yarn",
  NOODLES: "bowl",
  BIKES: "wheel",
  PIZZA: "pizza",
  TEA: "teacup",
  FISH: "fishgoods",
  BANK: "coin",
};
// How each kind of shop looks from the street. Kept in step with shop_look() in art.rs.
const SHOP_LOOKS = {};
for (const [name, wall, roof, awn, awn2, style, signBg, signFg, win] of [
  ["CAFE", "#7a5038", "#a89584", "#4a3022", "#ead6b4", "stripe", "#3d2a1e", "#f3d9a8", "#f6d9a4"],
  ["BAKERY", "#f3e2c4", "#c9b8a2", "#f29bb5", "#ffffff", "stripe", "#fff4e0", "#b0662a", "#fff1d6"],
  ["FLOWERS", "#a8d68f", "#a9b39a", "#ff8fb1", "#ffffff", "solid", "#4b8a3a", "#ffffff", "#e9f7e1"],
  ["TOYS", "#f2d17a", "#c2b7a0", "#e94e4e", "#ffffff", "rainbow", "#e94e4e", "#ffffff", "#fff6c9"],
  ["BOOKS", "#3f6b52", "#9da59c", "#2b4a3a", "#f6efd9", "canopy", "#f6efd9", "#2b4a3a", "#f2e2c0"],
  ["GROCER", "#d9b38c", "#b7b09a", "#4fb06d", "#ffffff", "stripe", "#ffffff", "#2f7a3f", "#e6f4da"],
  ["DELI", "#b8443a", "#b3a69c", "#8a2f2a", "#f6e7c1", "stripe", "#f6e7c1", "#8a2f2a", "#fbeed2"],
  ["PHARMACY", "#eef3f4", "#c3c9cc", "#3aa86b", "#ffffff", "canopy", "#3aa86b", "#ffffff", "#eef8ff"],
  ["ARCADE", "#2b2f6e", "#55587a", "#ff4fa3", "#7ae8ff", "canopy", "#1a1a3a", "#7ae8ff", "#241f4a"],
  ["HATS", "#b79ad6", "#b4abbd", "#3a5ac0", "#f2c94c", "solid", "#fffaf0", "#3a5ac0", "#efe6fb"],
  ["RECORDS", "#34343f", "#7d7d86", "#e8483a", "#222222", "stripe", "#e8483a", "#ffffff", "#f2d0c0"],
  ["YARN", "#e9a3b8", "#c7b2b8", "#7ac3d9", "#ffffff", "solid", "#ffffff", "#c0507a", "#fdeef3"],
  ["NOODLES", "#d94a3a", "#a89a92", "#2b2b2b", "#ffd23f", "canopy", "#2b2b2b", "#ffd23f", "#fff1d0"],
  ["BIKES", "#8fc9c0", "#a9b5b3", "#f2a93b", "#2b2b2b", "stripe", "#f2a93b", "#2b2b2b", "#e1f2f0"],
  ["PIZZA", "#ece2cc", "#bdb4a2", "#3b8a3f", "#e8483a", "stripe", "#3b8a3f", "#ffffff", "#fff0d0"],
  ["TEA", "#c7d9a0", "#aab39a", "#6d9a4a", "#ffffff", "solid", "#fffaf0", "#4f7a3a", "#f4f8e4"],
  ["FISH", "#3f9a9a", "#a9b5b5", "#e8f4f8", "#ffffff", "stripe", "#1f5f7a", "#ffffff", "#d8eef5"],
])
  SHOP_LOOKS[name] = { wall, roof, awn, awn2, style, signBg, signFg, win };

// The shop awning: 'stripe' alternates two colours, 'solid' is one colour with a trim,
// 'canopy' is a flat box with no scallops, 'rainbow' cycles colours.
function drawAwning(g, X, fy, Wd, style, awn, awn2) {
  const RAINBOW = ["#e94e4e", "#f2c94c", "#3b8fd9", "#4fb06d"];
  if (style === "canopy") {
    rr(g, X + 4, fy + 11, Wd - 8, 12, 2);
    blob(g, awn, 1.5);
    g.fillStyle = awn2;
    g.fillRect(X + 6, fy + 19, Wd - 12, 2);
    g.fillStyle = "rgba(255,255,255,0.22)";
    g.fillRect(X + 6, fy + 13, Wd - 12, 2);
    return;
  }
  g.save();
  rr(g, X + 4, fy + 12, Wd - 8, 10, 2);
  g.clip();
  for (let xx = X + 4, i = 0; xx < X + Wd; xx += 10, i++) {
    g.fillStyle = style === "solid" ? awn : style === "rainbow" ? RAINBOW[i % 4] : i % 2 ? awn2 : awn;
    g.fillRect(xx, fy + 12, 10, 10);
  }
  g.restore();
  rr(g, X + 4, fy + 12, Wd - 8, 10, 2);
  g.lineWidth = 1.5;
  g.strokeStyle = INK;
  g.stroke();
  for (let xx = X + 9, i = 0; xx < X + Wd - 4; xx += 10, i++) {
    g.beginPath();
    g.arc(xx, fy + 22, 5, 0, Math.PI);
    g.fillStyle = style === "solid" ? awn2 : style === "rainbow" ? RAINBOW[i % 4] : awn;
    g.fill();
    g.stroke();
  }
}

// One big picture of what a shop sells, for the board on its roof. Drawn around (0, 0)
// in a box about 34 px across; the caller translates and scales.
function drawShopIcon(g, kind) {
  const PI = Math.PI;
  g.lineCap = "round";
  switch (kind) {
    case "coffee": // steaming cup with a coffee bean
      g.strokeStyle = "#ffffff";
      g.lineWidth = 2;
      for (let i = 0; i < 2; i++) {
        const x = -7 + i * 7;
        g.beginPath();
        g.moveTo(x, -9);
        g.quadraticCurveTo(x - 3, -12.5, x, -15);
        g.quadraticCurveTo(x + 3, -17.5, x, -20);
        g.stroke();
      }
      g.beginPath();
      g.arc(9, 1, 5, -PI / 2, PI / 2);
      g.strokeStyle = INK;
      g.lineWidth = 4.5;
      g.stroke();
      g.strokeStyle = "#ffffff";
      g.lineWidth = 2;
      g.stroke();
      rr(g, -12, -7, 21, 18, 5);
      blob(g, "#ffffff", 1.6);
      ell(g, -1.5, -6, 9, 2.6);
      blob(g, "#6b4226", 1.2);
      ell(g, 11, 12, 4.2, 5.6, 0.6);
      blob(g, "#8a5530", 1.2);
      g.beginPath();
      g.moveTo(8.5, 8.5);
      g.quadraticCurveTo(11.5, 12, 13.5, 15.5);
      g.strokeStyle = "#2b1a10";
      g.lineWidth = 1.2;
      g.stroke();
      break;
    case "bread":
      ell(g, 0, 2, 15, 9, -0.15);
      blob(g, "#d9954a", 1.6);
      ell(g, -1, 0, 11, 5, -0.15);
      g.fillStyle = "#e8b06a";
      g.fill();
      g.strokeStyle = "#9a5a22";
      g.lineWidth = 1.6;
      for (let i = 0; i < 3; i++) {
        const x = -8 + i * 7;
        g.beginPath();
        g.moveTo(x - 2, 4);
        g.lineTo(x + 3, -3);
        g.stroke();
      }
      break;
    case "flower":
      g.strokeStyle = "#3f7a30";
      g.lineWidth = 2.5;
      g.beginPath();
      g.moveTo(0, 2);
      g.lineTo(0, 16);
      g.stroke();
      ell(g, 5, 11, 5, 2.4, -0.5);
      blob(g, "#5fa35a", 1);
      for (let i = 0; i < 5; i++) {
        const a = (i * TAU) / 5 - PI / 2;
        circ(g, Math.cos(a) * 7, -4 + Math.sin(a) * 7, 5);
        blob(g, "#ff8fb1", 1.2);
      }
      circ(g, 0, -4, 4);
      blob(g, "#ffd24a", 1.2);
      break;
    case "toy": // teddy bear head
      for (const sx of [-1, 1]) {
        circ(g, sx * 9, -8, 5);
        blob(g, "#b97a4a", 1.4);
        circ(g, sx * 9, -8, 2.4);
        g.fillStyle = "#e8c8a0";
        g.fill();
      }
      circ(g, 0, 1, 11.5);
      blob(g, "#c98a5a", 1.6);
      ell(g, 0, 5, 5.5, 4);
      blob(g, "#f0d8b4", 1);
      circ(g, 0, 3, 1.6);
      g.fillStyle = INK;
      g.fill();
      circ(g, -4.5, -2, 1.5);
      g.fill();
      circ(g, 4.5, -2, 1.5);
      g.fill();
      g.beginPath();
      g.moveTo(-6, 12);
      g.lineTo(0, 9);
      g.lineTo(6, 12);
      g.lineTo(6, 15);
      g.lineTo(0, 12);
      g.lineTo(-6, 15);
      g.closePath();
      blob(g, "#e94e4e", 1);
      break;
    case "book": // open book
      for (const sx of [-1, 1]) {
        g.beginPath();
        g.moveTo(0, -8);
        g.quadraticCurveTo(sx * 8, -12, sx * 15, -10);
        g.lineTo(sx * 15, 9);
        g.quadraticCurveTo(sx * 8, 7, 0, 11);
        g.closePath();
        blob(g, "#fffaf0", 1.5);
        g.strokeStyle = "#9a8f7a";
        g.lineWidth = 1;
        for (let i = 0; i < 3; i++) {
          const y = -5 + i * 4.5;
          g.beginPath();
          g.moveTo(sx * 3, y);
          g.lineTo(sx * 12, y - 1);
          g.stroke();
        }
      }
      g.beginPath();
      g.moveTo(-16, 9);
      g.quadraticCurveTo(-8, 8, 0, 13);
      g.quadraticCurveTo(8, 8, 16, 9);
      g.strokeStyle = "#b3384a";
      g.lineWidth = 3;
      g.stroke();
      break;
    case "veg": // apple and carrot
      g.beginPath();
      g.moveTo(6, 14);
      g.lineTo(16, -6);
      g.lineTo(10, -8);
      g.closePath();
      blob(g, "#f28a2e", 1.3);
      ell(g, 15, -10, 2, 4.5, 0.4);
      blob(g, "#5fa35a", 1);
      circ(g, -4, 2, 11);
      blob(g, "#e8482e", 1.6);
      circ(g, -8, -2, 3);
      g.fillStyle = "rgba(255,255,255,0.45)";
      g.fill();
      g.strokeStyle = "#6b4226";
      g.lineWidth = 2;
      g.beginPath();
      g.moveTo(-4, -8);
      g.lineTo(-3, -13);
      g.stroke();
      ell(g, 1, -12, 4.5, 2.2, -0.4);
      blob(g, "#5fa35a", 1);
      break;
    case "deli": // cheese wedge and a salami
      ell(g, 7, 6, 8, 6);
      blob(g, "#c0504a", 1.4);
      g.fillStyle = "#f0c0b0";
      for (const [x, y] of [
        [4, 4],
        [9, 7],
        [6, 9],
      ]) {
        circ(g, x, y, 1.3);
        g.fill();
      }
      g.beginPath();
      g.moveTo(-15, 8);
      g.lineTo(5, 8);
      g.lineTo(5, -2);
      g.lineTo(-15, -10);
      g.closePath();
      blob(g, "#f2c14e", 1.6);
      g.fillStyle = "#d9a53b";
      for (const [x, y, r] of [
        [-9, -2, 2.2],
        [-2, 3, 1.8],
        [-11, 4, 1.4],
        [1, -1.5, 1.3],
      ]) {
        circ(g, x, y, r);
        g.fill();
      }
      break;
    case "pill":
      g.beginPath();
      g.moveTo(-5, -14);
      g.lineTo(5, -14);
      g.lineTo(5, -5);
      g.lineTo(14, -5);
      g.lineTo(14, 5);
      g.lineTo(5, 5);
      g.lineTo(5, 14);
      g.lineTo(-5, 14);
      g.lineTo(-5, 5);
      g.lineTo(-14, 5);
      g.lineTo(-14, -5);
      g.lineTo(-5, -5);
      g.closePath();
      blob(g, "#ffffff", 1.6);
      break;
    case "arcade":
      rr(g, -14, 2, 28, 12, 4);
      blob(g, "#ff4fa3", 1.6);
      g.strokeStyle = INK;
      g.lineWidth = 4;
      g.beginPath();
      g.moveTo(-5, 6);
      g.lineTo(-5, -8);
      g.stroke();
      circ(g, -5, -9, 5.5);
      blob(g, "#e8483a", 1.4);
      circ(g, 5, 7, 2.6);
      blob(g, "#ffd23f", 1);
      circ(g, 10.5, 7, 2.6);
      blob(g, "#7ae8ff", 1);
      break;
    case "hat":
      ell(g, 0, 10, 16, 4.5);
      blob(g, "#2b2b3a", 1.6);
      rr(g, -9, -14, 18, 24, 3);
      blob(g, "#2b2b3a", 1.6);
      g.fillStyle = "#3a5ac0";
      g.fillRect(-8, 3, 16, 4.5);
      g.fillStyle = "rgba(255,255,255,0.25)";
      g.fillRect(-6, -12, 3, 14);
      break;
    case "record":
      circ(g, 0, 0, 15);
      blob(g, "#1e1e24", 1.6);
      g.strokeStyle = "#3d3d48";
      g.lineWidth = 1;
      for (const r of [12, 9.5, 7]) {
        g.beginPath();
        g.arc(0, 0, r, 0, TAU);
        g.stroke();
      }
      circ(g, 0, 0, 5);
      blob(g, "#e8483a", 1);
      circ(g, 0, 0, 1.2);
      g.fillStyle = INK;
      g.fill();
      break;
    case "yarn":
      limb(g, 4, -16, -10, 14, 2, "#d9a53b");
      circ(g, 0, 1, 12);
      blob(g, "#e8706a", 1.6);
      g.strokeStyle = "#b8443a";
      g.lineWidth = 1.3;
      for (const [a0, a1, r] of [
        [0.3, 2.6, 8],
        [3.4, 5.6, 6],
        [4.6, 7.2, 10],
      ]) {
        g.beginPath();
        g.arc(0, 1, r, a0, a1);
        g.stroke();
      }
      limb(g, -6, -16, 10, 14, 2, "#d9a53b");
      g.beginPath();
      g.moveTo(10, 9);
      g.quadraticCurveTo(16, 14, 12, 17);
      g.strokeStyle = "#e8706a";
      g.lineWidth = 1.6;
      g.stroke();
      break;
    case "bowl":
      limb(g, -4, -4, 10, -17, 1.6, "#c08a5a");
      limb(g, 0, -3, 15, -13, 1.6, "#c08a5a");
      ell(g, 0, -1, 15, 4);
      blob(g, "#f7e3a8", 1.4);
      g.strokeStyle = "#e8b84a";
      g.lineWidth = 1.4;
      for (let i = 0; i < 3; i++) {
        const x = -9 + i * 6;
        g.beginPath();
        g.moveTo(x, -3);
        g.quadraticCurveTo(x + 2, 0, x + 4, -2);
        g.stroke();
      }
      g.beginPath();
      g.moveTo(-15, -1);
      g.quadraticCurveTo(-14, 13, 0, 13);
      g.quadraticCurveTo(14, 13, 15, -1);
      g.closePath();
      blob(g, "#e8604a", 1.6);
      g.strokeStyle = "#ffffff";
      g.lineWidth = 1.4;
      g.beginPath();
      g.moveTo(-10, 5);
      g.lineTo(10, 5);
      g.stroke();
      break;
    case "wheel":
      for (const x of [-9, 9]) {
        circ(g, x, 5, 7.5);
        g.strokeStyle = INK;
        g.lineWidth = 2.6;
        g.stroke();
        circ(g, x, 5, 1.5);
        g.fillStyle = INK;
        g.fill();
      }
      g.strokeStyle = "#2f7a8a";
      g.lineWidth = 2.4;
      g.lineJoin = "round";
      g.beginPath();
      g.moveTo(-9, 5);
      g.lineTo(-2, -5);
      g.lineTo(7, -5);
      g.lineTo(9, 5);
      g.moveTo(-2, -5);
      g.lineTo(1, 5);
      g.lineTo(7, -5);
      g.stroke();
      g.strokeStyle = INK;
      g.lineWidth = 2;
      g.beginPath();
      g.moveTo(-4, -9);
      g.lineTo(1, -9);
      g.moveTo(6, -10);
      g.lineTo(9, -10);
      g.stroke();
      break;
    case "pizza":
      circ(g, 0, 0, 15);
      blob(g, "#d9954a", 1.6);
      circ(g, 0, 0, 12);
      g.fillStyle = "#f2c14e";
      g.fill();
      g.fillStyle = "#d9443a";
      for (const [x, y] of [
        [-5, -5],
        [5, -6],
        [6, 4],
        [-6, 5],
        [0, 0],
      ]) {
        circ(g, x, y, 2.4);
        g.fill();
      }
      g.strokeStyle = "#b8742e";
      g.lineWidth = 1;
      g.beginPath();
      g.moveTo(-12, 0);
      g.lineTo(12, 0);
      g.moveTo(0, -12);
      g.lineTo(0, 12);
      g.stroke();
      break;
    case "teacup": // teapot
      g.beginPath();
      g.moveTo(10, 2);
      g.quadraticCurveTo(16, 0, 17, -7);
      g.strokeStyle = INK;
      g.lineWidth = 5;
      g.stroke();
      g.strokeStyle = "#ffffff";
      g.lineWidth = 2.4;
      g.stroke();
      g.beginPath();
      g.arc(-12, 3, 5, PI / 2, PI * 1.5);
      g.strokeStyle = INK;
      g.lineWidth = 4.5;
      g.stroke();
      g.strokeStyle = "#ffffff";
      g.lineWidth = 2;
      g.stroke();
      ell(g, 0, 4, 12, 10);
      blob(g, "#ffffff", 1.6);
      g.fillStyle = "#6d9a4a";
      g.fillRect(-11, 3, 22, 3);
      ell(g, 0, -6, 6, 2.2);
      blob(g, "#f2f2f2", 1.2);
      circ(g, 0, -9, 2);
      blob(g, "#6d9a4a", 1);
      break;
    case "fishgoods":
      drawFish(g, 2, 0, 1.6, "#ff8c5a");
      break;
    default:
      star(g, 0, 0, 14, 6, 5);
      blob(g, "#f2c94c", 1.6);
  }
  g.lineCap = "butt";
}
function drawShopGoods(g, kind, cx, cy, seed) {
  const r = mulberry32(seed * 977 + kind.length * 31);
  switch (kind) {
    case "coffee": // a sack of beans and a steaming cup
      g.beginPath();
      g.moveTo(cx - 15, cy + 9);
      g.lineTo(cx - 13, cy - 3);
      g.quadraticCurveTo(cx - 8, cy - 7, cx - 3, cy - 3);
      g.lineTo(cx - 1, cy + 9);
      g.closePath();
      blob(g, "#c9a46a", 1.2);
      g.fillStyle = "#5a3520";
      for (const [x, y] of [
        [-11, -3],
        [-8, -4.5],
        [-5, -3],
        [-9.5, -1],
        [-6.5, -1],
      ]) {
        ell(g, cx + x, cy + y, 1.6, 2.1, 0.5);
        g.fill();
      }
      g.strokeStyle = "#8a6a3a";
      g.lineWidth = 0.8;
      g.beginPath();
      g.moveTo(cx - 12, cy + 3);
      g.lineTo(cx - 4, cy + 3);
      g.stroke();
      g.strokeStyle = "rgba(255,255,255,0.9)";
      g.lineWidth = 1;
      g.beginPath();
      g.moveTo(cx + 6, cy - 2);
      g.quadraticCurveTo(cx + 4, cy - 5, cx + 6, cy - 8);
      g.moveTo(cx + 10, cy - 2);
      g.quadraticCurveTo(cx + 8, cy - 5, cx + 10, cy - 8);
      g.stroke();
      rr(g, cx + 3, cy - 1, 11, 9, 2.5);
      blob(g, "#ffffff", 1);
      g.fillStyle = "#6b4226";
      g.fillRect(cx + 4.5, cy - 0.5, 8, 2);
      g.beginPath();
      g.arc(cx + 14, cy + 3, 2.4, -1.4, 1.4);
      g.strokeStyle = INK;
      g.lineWidth = 1;
      g.stroke();
      return;
    case "bread": // loaves
      for (let i = 0; i < 2; i++) {
        ell(g, cx - 6 + i * 12, cy + 3, 6, 4);
        blob(g, "#d9954a", 1.2);
        g.strokeStyle = "#a8662a";
        g.lineWidth = 1;
        g.beginPath();
        g.moveTo(cx - 9 + i * 12, cy + 1);
        g.lineTo(cx - 3 + i * 12, cy - 1);
        g.stroke();
      }
      return;
    case "flower":
      for (let i = 0; i < 3; i++) {
        g.fillStyle = "#4b8a3a";
        g.fillRect(cx - 10 + i * 10, cy + 2, 1, 6);
        circ(g, cx - 10 + i * 10, cy, 3.5);
        blob(g, pick(["#ff6f91", "#ffd24a", "#ffffff", "#c38bff"]), 1);
      }
      return;
    case "toy":
      for (let i = 0; i < 3; i++) {
        circ(g, cx - 10 + i * 10, cy + 1, 4);
        blob(g, ["#f26b5b", "#7ac36a", "#5b8fe0"][i], 1.2);
      }
      return;
    case "book":
      for (let i = 0; i < 4; i++) {
        rr(g, cx - 12 + i * 6, cy - 4, 4.5, 11, 1);
        blob(g, ["#b3384a", "#2f6fb3", "#d9a53b", "#3f8a5a"][i], 1);
      }
      return;
    case "veg":
      for (let i = 0; i < 3; i++) {
        circ(g, cx - 10 + i * 10, cy + 1, 4);
        blob(g, ["#e8482e", "#7ac36a", "#f2a93b"][i], 1);
      }
      g.fillStyle = "#4b8a3a";
      g.fillRect(cx - 9, cy - 4, 2, 3);
      return;
    case "deli":
      for (let i = 0; i < 3; i++) {
        rr(g, cx - 12 + i * 9, cy - 3, 7, 9, 1.5);
        blob(g, ["#f2c14e", "#e8706a", "#e8e0c8"][i], 1);
      }
      return;
    case "pill":
      rr(g, cx - 10, cy - 1, 9, 4, 2);
      blob(g, "#ff8fa3", 1);
      rr(g, cx + 1, cy - 1, 9, 4, 2);
      blob(g, "#7fc8ff", 1);
      circ(g, cx - 4, cy + 6, 3);
      blob(g, "#ffffff", 1);
      return;
    case "arcade":
      rr(g, cx - 10, cy - 4, 8, 10, 2);
      blob(g, "#2b2f6e", 1.2);
      circ(g, cx - 6, cy - 1, 1.5);
      g.fillStyle = "#ffd23f";
      g.fill();
      rr(g, cx + 2, cy - 4, 8, 10, 2);
      blob(g, "#8a2b6e", 1.2);
      circ(g, cx + 6, cy - 1, 1.5);
      g.fillStyle = "#7ae8ff";
      g.fill();
      return;
    case "hat":
      ell(g, cx - 6, cy + 2, 7, 3);
      blob(g, "#c0792e", 1.2);
      ell(g, cx + 6, cy + 2, 7, 3);
      blob(g, "#3a5ac0", 1.2);
      return;
    case "record":
      for (let i = 0; i < 3; i++) {
        circ(g, cx - 10 + i * 9, cy + 1, 4.5);
        blob(g, "#222", 1);
        circ(g, cx - 10 + i * 9, cy + 1, 1.4);
        g.fillStyle = "#e8483a";
        g.fill();
      }
      return;
    case "yarn":
      for (let i = 0; i < 3; i++) {
        circ(g, cx - 10 + i * 10, cy + 1, 4.4);
        blob(g, ["#e8706a", "#7ac3d9", "#f2d17a"][i], 1);
        g.strokeStyle = INK;
        g.lineWidth = 0.7;
        g.beginPath();
        g.arc(cx - 10 + i * 10, cy + 1, 2.2, 0, Math.PI * 1.4);
        g.stroke();
      }
      return;
    case "bowl":
      for (let i = 0; i < 2; i++) {
        g.beginPath();
        g.arc(cx - 5 + i * 11, cy + 1, 5, 0, Math.PI);
        g.closePath();
        blob(g, ["#e8604a", "#f2c14e"][i], 1.2);
      }
      return;
    case "wheel":
      for (let i = 0; i < 2; i++) {
        circ(g, cx - 5 + i * 11, cy + 2, 5);
        g.strokeStyle = INK;
        g.lineWidth = 2;
        g.stroke();
      }
      return;
    case "pizza":
      g.beginPath();
      g.moveTo(cx - 9, cy - 4);
      g.lineTo(cx + 9, cy - 4);
      g.lineTo(cx, cy + 8);
      g.closePath();
      blob(g, "#f2c14e", 1.4);
      circ(g, cx - 3, cy - 1, 1.3);
      g.fillStyle = "#e8483a";
      g.fill();
      circ(g, cx + 3, cy, 1.3);
      g.fill();
      return;
    case "teacup":
      rr(g, cx - 7, cy - 2, 12, 9, 3);
      blob(g, "#ffffff", 1.2);
      g.strokeStyle = INK;
      g.lineWidth = 1.4;
      g.beginPath();
      g.arc(cx + 7, cy + 2, 2.5, -1.4, 1.4);
      g.stroke();
      return;
    case "fishgoods":
      drawFish(g, cx - 4, cy + 1, 0.8, "#7fb3d5");
      drawFish(g, cx + 6, cy + 2, 0.7, "#f0a0a0", 0.3);
      return;
    case "coin":
      circ(g, cx, cy + 1, 6);
      blob(g, "#ffd23f", 1.4);
      return;
    default:
      for (let i = 0; i < 3; i++) {
        circ(g, cx - 10 + i * 10, cy + 2, 4);
        g.fillStyle = pick(["#f26b5b", "#f2c94c", "#7ac36a", "#8b6bd9", "#ff9fc0"]);
        g.fill();
      }
  }
}
function sign(g, cx, y, text, bg, fg) {
  g.font = '13px "Lilita One", sans-serif';
  const w = g.measureText(text).width + 14;
  rr(g, cx - w / 2, y - 6, w, 17, 4);
  blob(g, bg, 1.6);
  g.fillStyle = fg;
  g.textAlign = "center";
  g.textBaseline = "middle";
  g.fillText(text, cx, y + 3);
}
function drawFish(g, x, y, s = 1, col = "#7fb3d5", rot = 0) {
  g.save();
  g.translate(x, y);
  g.rotate(rot);
  g.scale(s, s);
  g.beginPath();
  g.moveTo(-10, 0);
  g.quadraticCurveTo(-2, -7, 8, 0);
  g.quadraticCurveTo(-2, 7, -10, 0);
  g.closePath();
  blob(g, col, 1.3);
  g.beginPath();
  g.moveTo(-9, 0);
  g.lineTo(-15, -5);
  g.lineTo(-15, 5);
  g.closePath();
  blob(g, col, 1.3);
  circ(g, 4, -1, 1.2);
  g.fillStyle = INK;
  g.fill();
  g.restore();
}

function drawPropShadow(g, p) {
  g.fillStyle = "rgba(25,20,50,0.2)";
  if (p.t === "tree") {
    ell(g, p.x + 8, p.y + 2, 22 * p.size, 12 * p.size);
    g.fill();
  } else if (p.t === "lamp" || p.t === "tlight") {
    ell(g, p.x + 6, p.y + 2, 7, 3);
    g.fill();
  }
}

function drawProp(g, p, R) {
  const { x, y } = p;
  g.lineJoin = "round";
  switch (p.t) {
    case "box": {
      const s = p.size || 1;
      g.save();
      g.translate(x, y + 4);
      g.rotate(p.rot || 0);
      g.fillStyle = "rgba(25,20,50,0.25)";
      g.fillRect(-16 * s + 4, -14 * s + 6, 32 * s, 30 * s);
      rr(g, -16 * s, -16 * s, 32 * s, 30 * s, 2);
      blob(g, "#c99558", 1.6);
      g.fillStyle = "#b07f45";
      g.fillRect(-16 * s + 1, -1, 32 * s - 2, 2);
      g.fillStyle = "#e8d6a8";
      g.fillRect(-3, -16 * s + 1, 6, 30 * s - 2);
      g.strokeStyle = "#8a6235";
      g.lineWidth = 1;
      g.strokeRect(-12 * s, -12 * s, 6, 4);
      g.restore();
      break;
    }
    case "crate": {
      g.fillStyle = "rgba(25,20,50,0.25)";
      g.fillRect(x - 14, y - 8, 32, 30);
      rr(g, x - 16, y - 14, 32, 30, 2);
      blob(g, "#a8743f", 1.6);
      g.strokeStyle = "#7a5028";
      g.lineWidth = 2;
      g.beginPath();
      g.moveTo(x - 14, y - 12);
      g.lineTo(x + 14, y + 14);
      g.moveTo(x + 14, y - 12);
      g.lineTo(x - 14, y + 14);
      g.stroke();
      g.strokeStyle = INK;
      g.lineWidth = 1.2;
      g.strokeRect(x - 13, y - 11, 26, 24);
      break;
    }
    case "dumpster": {
      g.fillStyle = "rgba(25,20,50,0.25)";
      g.fillRect(x - 18, y - 6, 42, 22);
      rr(g, x - 21, y - 16, 42, 26, 3);
      blob(g, p.color, 1.8);
      rr(g, x - 21, y - 16, 42, 9, 3);
      blob(g, shade(p.color, -0.2), 1.5);
      g.fillStyle = shade(p.color, 0.2);
      g.fillRect(x - 17, y - 4, 34, 2);
      break;
    }
    case "bin": {
      ell(g, x + 3, y + 5, 10, 5);
      g.fillStyle = "rgba(25,20,50,0.25)";
      g.fill();
      circ(g, x, y, 9);
      blob(g, "#7d8a96", 1.6);
      circ(g, x, y, 6);
      blob(g, "#97a4b0", 1);
      circ(g, x, y, 2);
      g.fillStyle = INK;
      g.fill();
      break;
    }
    case "hydrant": {
      ell(g, x + 3, y + 5, 8, 4);
      g.fillStyle = "rgba(25,20,50,0.25)";
      g.fill();
      circ(g, x, y, 7);
      blob(g, "#e04a3a", 1.6);
      circ(g, x, y, 3.5);
      blob(g, "#ff7a5a", 1);
      g.fillStyle = "#b8352a";
      g.fillRect(x - 10, y - 2, 4, 4);
      g.fillRect(x + 6, y - 2, 4, 4);
      break;
    }
    case "mailbox": {
      g.fillStyle = "rgba(25,20,50,0.25)";
      g.fillRect(x - 6, y - 4, 16, 14);
      rr(g, x - 8, y - 9, 16, 16, 4);
      blob(g, "#3b6fd1", 1.6);
      g.fillStyle = "#e8eefc";
      g.fillRect(x - 5, y - 4, 10, 2);
      break;
    }
    case "bench": {
      g.fillStyle = "rgba(25,20,50,0.25)";
      g.fillRect(x - 18, y - 2, 42, 14);
      rr(g, x - 21, y - 9, 42, 16, 3);
      blob(g, "#9c6a3c", 1.6);
      g.fillStyle = "#7d5230";
      for (let i = 0; i < 3; i++) g.fillRect(x - 19, y - 6 + i * 5, 38, 1.5);
      g.fillStyle = INK;
      g.fillRect(x - 18, y + 7, 3, 4);
      g.fillRect(x + 15, y + 7, 3, 4);
      break;
    }
    case "fountain": {
      ell(g, x + 4, y + 8, 44, 26);
      g.fillStyle = "rgba(25,20,50,0.2)";
      g.fill();
      circ(g, x, y, 40);
      blob(g, "#d6cdbd", 2);
      circ(g, x, y, 32);
      blob(g, "#66bde8", 1.5);
      g.strokeStyle = "rgba(255,255,255,0.6)";
      g.lineWidth = 2;
      for (let i = 0; i < 4; i++) {
        g.beginPath();
        g.arc(x, y, 12 + i * 5, 0.3 + i, 1.3 + i);
        g.stroke();
      }
      circ(g, x, y, 9);
      blob(g, "#d6cdbd", 1.6);
      circ(g, x, y, 5);
      blob(g, "#9fdcf7", 1);
      break;
    }
    case "flowerbed": {
      circ(g, x, y, 26);
      blob(g, "#7a5a3a", 2);
      for (let i = 0; i < 18; i++) {
        const a = R() * TAU,
          d = R() * 20;
        circ(g, x + Math.cos(a) * d, y + Math.sin(a) * d, 3.5);
        g.fillStyle = pick(["#ff6f91", "#ffd24a", "#ffffff", "#c38bff", "#ff9a4a"]);
        g.fill();
      }
      break;
    }
    case "flowers": {
      for (let i = 0; i < 7; i++) {
        const fx = x + (R() - 0.5) * 34,
          fy = y + (R() - 0.5) * 34;
        g.fillStyle = "#4b8a3a";
        g.fillRect(fx - 0.5, fy, 1, 5);
        circ(g, fx, fy, 3);
        g.fillStyle = pick(["#ff6f91", "#ffd24a", "#ffffff", "#c38bff"]);
        g.fill();
      }
      break;
    }
    case "bush":
    case "planter": {
      const s = p.size || 1;
      if (p.t === "planter") {
        rr(g, x - 20, y - 16, 40, 34, 4);
        blob(g, "#b9ab95", 1.8);
      }
      ell(g, x + 4, y + 10, 20 * s, 8 * s);
      g.fillStyle = "rgba(25,20,50,0.25)";
      g.fill();
      const cols = ["#3f8a45", "#4f9e50", "#5fb35a"];
      const pts = [
        [-9, 2, 11],
        [9, 2, 11],
        [0, -6, 12],
        [-4, 6, 10],
        [6, 7, 10],
      ];
      g.lineWidth = 1.6;
      g.strokeStyle = INK;
      for (const [dx, dy, r0] of pts) {
        circ(g, x + dx * s, y + dy * s, r0 * s);
        g.stroke();
      }
      for (const [dx, dy, r0] of pts) {
        circ(g, x + dx * s, y + dy * s, r0 * s);
        g.fillStyle = cols[0];
        g.fill();
      }
      for (const [dx, dy, r0] of pts) {
        circ(g, x + dx * s - 2, y + dy * s - 3, r0 * s * 0.6);
        g.fillStyle = cols[2];
        g.fill();
      }
      if (R() < 0.5)
        for (let i = 0; i < 3; i++) {
          circ(g, x + (R() - 0.5) * 24 * s, y + (R() - 0.5) * 18 * s, 2);
          g.fillStyle = "#ff8fb0";
          g.fill();
        }
      break;
    }
    case "stall":
    case "fishstall": {
      const X = p.tx * T + 4,
        Y = p.ty * T + 2,
        W = p.w * T - 8;
      g.fillStyle = "rgba(25,20,50,0.25)";
      g.fillRect(X + 6, Y + 10, W, 40);
      rr(g, X, Y + 16, W, 28, 3);
      blob(g, "#a8743f", 1.8);
      rr(g, X + 4, Y + 18, W - 8, 18, 2);
      blob(g, p.t === "fishstall" ? "#e4f6fb" : "#c99558", 1.2);
      for (let i = 0; i < 9; i++) {
        const gx = X + 12 + i * ((W - 24) / 8),
          gy = Y + 27;
        if (p.t === "fishstall") drawFish(g, gx, gy, 0.55, pick(["#7fb3d5", "#f0a0a0", "#c0c8d0"]), 1.2);
        else {
          circ(g, gx, gy, 4.5);
          g.fillStyle = ["#f26b5b", "#f2c94c", "#7ac36a", "#ff9a4a"][(i + p.goods) % 4];
          g.fill();
          g.strokeStyle = INK;
          g.lineWidth = 1;
          g.stroke();
        }
      }
      // awning on top
      g.save();
      rr(g, X - 2, Y - 2, W + 4, 16, 3);
      g.clip();
      for (let xx = X - 2, i = 0; xx < X + W + 4; xx += 12, i++) {
        g.fillStyle = i % 2 ? "#fff" : p.color;
        g.fillRect(xx, Y - 2, 12, 16);
      }
      g.restore();
      rr(g, X - 2, Y - 2, W + 4, 16, 3);
      g.lineWidth = 1.6;
      g.strokeStyle = INK;
      g.stroke();
      break;
    }
    case "parked":
      drawCarBody(g, x, y, (Math.PI / 2) * (p.flip ? -1 : 1), p.color, "sedan", false);
      break;
    case "booth": {
      rr(g, x - 16, y - 18, 32, 34, 3);
      blob(g, "#f2c94c", 1.8);
      rr(g, x - 11, y - 12, 22, 12, 2);
      blob(g, "#9fd2ea", 1.2);
      break;
    }
    case "bollard": {
      circ(g, x, y + 10, 7);
      blob(g, "#3a3a44", 1.6);
      circ(g, x - 2, y + 8, 2);
      g.fillStyle = "#6a6a74";
      g.fill();
      break;
    }
  }
}

function drawTallProp(g, p, game) {
  const { x, y } = p;
  if (p.t === "tree") {
    const s = p.size;
    g.fillStyle = "#7a5232";
    g.strokeStyle = INK;
    g.lineWidth = 1.5;
    rr(g, x - 4 * s, y - 18 * s, 8 * s, 18 * s, 2);
    g.fill();
    g.stroke();
    const hue = p.hue,
      base =
        hue < 0.33
          ? ["#3d8a46", "#56a85a", "#7cc46e"]
          : hue < 0.66
            ? ["#4a9443", "#66b552", "#8fd06a"]
            : ["#2f7a52", "#469868", "#6ab884"];
    const autumn = game && game.world && game.world.themeName === "harbor" && hue > 0.8;
    const cols = autumn ? ["#c46a2e", "#e08a3a", "#f2b45a"] : base;
    const cy = y - 34 * s;
    const pts = [
      [-12, 4, 14],
      [12, 4, 14],
      [0, -8, 16],
      [-7, 12, 12],
      [8, 12, 12],
      [0, 2, 16],
    ];
    g.lineWidth = 2;
    g.strokeStyle = INK;
    for (const [dx, dy, r0] of pts) {
      circ(g, x + dx * s, cy + dy * s, r0 * s);
      g.stroke();
    }
    for (const [dx, dy, r0] of pts) {
      circ(g, x + dx * s, cy + dy * s, r0 * s);
      g.fillStyle = cols[0];
      g.fill();
    }
    for (const [dx, dy, r0] of pts) {
      circ(g, x + dx * s - 3 * s, cy + dy * s - 4 * s, r0 * s * 0.65);
      g.fillStyle = cols[1];
      g.fill();
    }
    for (const [dx, dy, r0] of pts.slice(0, 3)) {
      circ(g, x + dx * s - 5 * s, cy + dy * s - 6 * s, r0 * s * 0.3);
      g.fillStyle = cols[2];
      g.fill();
    }
  } else if (p.t === "lamp") {
    g.strokeStyle = INK;
    g.lineWidth = 4.5;
    g.lineCap = "round";
    g.beginPath();
    g.moveTo(x, y);
    g.lineTo(x, y - 54);
    g.stroke();
    g.strokeStyle = "#4a5160";
    g.lineWidth = 2.5;
    g.beginPath();
    g.moveTo(x, y);
    g.lineTo(x, y - 54);
    g.stroke();
    ell(g, x, y - 56, 8, 4);
    blob(g, "#4a5160", 1.5);
    ell(g, x, y - 53, 5, 2.5);
    g.fillStyle = game && game.night ? "#fff3b0" : "#f4f1e0";
    g.fill();
    circ(g, x, y, 3.5);
    blob(g, "#4a5160", 1.2);
  } else if (p.t === "tlight") {
    g.strokeStyle = INK;
    g.lineWidth = 4;
    g.lineCap = "round";
    g.beginPath();
    g.moveTo(x, y);
    g.lineTo(x, y - 40);
    g.stroke();
    g.strokeStyle = "#3a3f4a";
    g.lineWidth = 2;
    g.beginPath();
    g.moveTo(x, y);
    g.lineTo(x, y - 40);
    g.stroke();
    rr(g, x - 5, y - 60, 10, 24, 3);
    blob(g, "#2b2f38", 1.5);
    const st = game ? game.lightState(p.axis) : "g";
    const L = [
      ["r", "#ff4a3a"],
      ["y", "#ffc93a"],
      ["g", "#4ae07a"],
    ];
    L.forEach(([k, c], i) => {
      circ(g, x, y - 55 + i * 7, 2.6);
      g.fillStyle = st === k ? c : "#4a4f5a";
      g.fill();
    });
  }
}

/* ---------- cars ---------- */
function drawCarBody(g, x, y, ang, color, type, lights, braking) {
  g.save();
  g.translate(x, y);
  g.rotate(ang);
  const L = type === "van" ? 72 : type === "bus" ? 92 : 62,
    Wd = type === "bus" ? 36 : 32;
  g.fillStyle = "rgba(25,20,50,0.28)";
  rr(g, -L / 2 + 4, -Wd / 2 + 6, L, Wd, 9);
  g.fill();
  rr(g, -L / 2, -Wd / 2, L, Wd, 9);
  blob(g, color, 2);
  g.fillStyle = shade(color, 0.25);
  rr(g, -L / 2 + 4, -Wd / 2 + 3, L - 8, 5, 3);
  g.fill();
  if (type === "van" || type === "bus") {
    rr(g, -L / 2 + 8, -Wd / 2 + 4, L - 22, Wd - 8, 4);
    blob(g, shade(color, 0.12), 1.2);
    rr(g, L / 2 - 14, -Wd / 2 + 4, 9, Wd - 8, 3);
    blob(g, "#2d3e57", 1.2);
    if (type === "bus") {
      g.fillStyle = "#2d3e57";
      for (let i = 0; i < 5; i++) g.fillRect(-L / 2 + 12 + i * 13, -Wd / 2 + 1, 9, 3);
    }
  } else {
    rr(g, -L / 2 + 14, -Wd / 2 + 4, L - 26, Wd - 8, 6);
    blob(g, shade(color, -0.1), 1.2);
    rr(g, L / 2 - 23, -Wd / 2 + 5, 10, Wd - 10, 3);
    blob(g, "#2d3e57", 1.2);
    rr(g, -L / 2 + 13, -Wd / 2 + 6, 7, Wd - 12, 2);
    blob(g, "#2d3e57", 1.2);
    g.fillStyle = "rgba(255,255,255,0.35)";
    g.fillRect(L / 2 - 21, -Wd / 2 + 7, 2, Wd - 14);
    if (type === "taxi") {
      rr(g, -6, -5, 12, 10, 2);
      blob(g, "#fff3a0", 1.2);
    }
  }
  // lights
  g.fillStyle = lights ? "#fffbe0" : "#f5ecc0";
  rr(g, L / 2 - 4, -Wd / 2 + 3, 4, 7, 2);
  g.fill();
  rr(g, L / 2 - 4, Wd / 2 - 10, 4, 7, 2);
  g.fill();
  g.fillStyle = braking ? "#ff3a2a" : "#b8352a";
  g.fillRect(-L / 2, -Wd / 2 + 3, 3, 6);
  g.fillRect(-L / 2, Wd / 2 - 9, 3, 6);
  // mirrors
  g.fillStyle = color;
  g.fillRect(L / 2 - 22, -Wd / 2 - 3, 4, 3);
  g.fillRect(L / 2 - 22, Wd / 2, 4, 3);
  g.restore();
}

/* ---------- people ---------- */
const SKINS = ["#f5d3b5", "#e8b98f", "#c98d63", "#9a6440", "#6b4229", "#f0c8a0", "#d9a07a"];
const HAIRS = ["#2b1d14", "#4a2f1d", "#8a5a2b", "#d9b26a", "#b5482a", "#1c1c24", "#9a9a9a", "#e6e0d0"];
const SHIRTS = [
  "#e85d5d",
  "#5d8de8",
  "#f2c14e",
  "#6cc46c",
  "#b07ad9",
  "#f28c3a",
  "#4ac0c0",
  "#ef6fa6",
  "#ffffff",
  "#7a8a9a",
  "#3a5a8a",
  "#c9a27a",
];
const PANTS = ["#3a4a6a", "#2b2b35", "#6a5a4a", "#4a6a8a", "#8a6a4a", "#3a3a3a", "#5a3a5a"];

function makeLook(role, r = Math.random) {
  const P = (a) => a[Math.floor(r() * a.length)];
  const L = {
    skin: P(SKINS),
    hair: P(HAIRS),
    hs: P(["short", "short", "long", "bun", "curly", "bald", "pony", "spiky"]),
    shirt: P(SHIRTS),
    pants: P(PANTS),
    shoes: P(["#2b2b35", "#f4f4f4", "#7a4a2e", "#c03a3a"]),
    hat: r() < 0.22 ? P(["cap", "beanie", "fedora"]) : null,
    hatCol: P(["#c03a3a", "#3a5ac0", "#2b2b35", "#f2c14e", "#4a8a4a"]),
    s: 0.92 + r() * 0.16,
    skirt: r() < 0.18,
    bag: r() < 0.25 ? P(SHIRTS) : null,
    glasses: r() < 0.15,
  };
  switch (role) {
    case "tagger":
      L.hood = true;
      L.shirt = P(["#3a3a4a", "#5a2a6a", "#2a4a3a", "#6a3a2a"]);
      L.hat = null;
      L.spray = P(["#ff4ad0", "#4affd0", "#ffe14a", "#ff7a2a"]);
      L.skirt = false;
      break;
    case "scooter":
      L.helmet = P(["#ff5a3a", "#3affa0", "#ffd23a", "#5a8aff"]);
      L.hat = null;
      L.skirt = false;
      break;
    case "pickpocket":
      L.hat = "flat";
      L.hatCol = P(["#5a4a3a", "#3a3a3a", "#6a5a3a"]);
      L.shirt = P(["#6a7a5a", "#5a5a6a", "#7a6a5a"]);
      L.skirt = false;
      L.coat = true;
      break;
    case "fish":
      L.hat = "rain";
      L.hatCol = "#f2c94c";
      L.shirt = P(["#f2c94c", "#e8e8e8"]);
      L.skirt = false;
      break;
    case "shoplifter":
      L.stripes = true;
      L.shirt = "#f4f4f4";
      L.stripeCol = "#2b2b35";
      L.mask = true;
      L.hat = "beanie";
      L.hatCol = "#2b2b35";
      L.skirt = false;
      break;
    case "magpie":
      L.stripes = true;
      L.shirt = "#1c1c24";
      L.stripeCol = "#f4f4f4";
      L.mask = true;
      L.hat = null;
      L.hs = "pony";
      L.hair = "#e6e0d0";
      L.cape = true;
      L.pants = "#1c1c24";
      L.skirt = false;
      L.s = 1.08;
      break;
    case "litter":
      L.snack = P(["#f24a4a", "#f2c94c", "#4ab0f2"]);
      break;
  }
  return L;
}

function drawHat(g, L, view, hy) {
  if (L.helmet) {
    g.beginPath();
    g.arc(0, hy - 1, 10, Math.PI, 0);
    g.closePath();
    blob(g, L.helmet, 1.6);
    g.fillStyle = "rgba(255,255,255,0.4)";
    g.fillRect(-5, hy - 8, 4, 3);
    return;
  }
  if (L.hood) {
    g.beginPath();
    g.arc(0, hy, 10.5, Math.PI * 0.95, Math.PI * 2.05);
    g.closePath();
    blob(g, shade(L.shirt, -0.1), 1.6);
    return;
  }
  switch (L.hat) {
    case "cap":
      g.beginPath();
      g.arc(0, hy - 2, 9, Math.PI, 0);
      g.closePath();
      blob(g, L.hatCol, 1.5);
      if (view === "front") {
        ell(g, 0, hy - 1, 8, 2.5);
        blob(g, shade(L.hatCol, -0.2), 1.2);
      } else if (view === "side") {
        ell(g, 8, hy - 2, 6, 2);
        blob(g, shade(L.hatCol, -0.2), 1.2);
      }
      break;
    case "beanie":
      g.beginPath();
      g.arc(0, hy - 1, 9.5, Math.PI, 0);
      g.closePath();
      blob(g, L.hatCol, 1.5);
      g.fillStyle = shade(L.hatCol, -0.25);
      g.fillRect(-9.5, hy - 3, 19, 3);
      circ(g, 0, hy - 11, 2.5);
      blob(g, shade(L.hatCol, 0.3), 1);
      break;
    case "fedora":
      ell(g, 0, hy - 3, 13, 4);
      blob(g, L.hatCol, 1.5);
      rr(g, -7, hy - 12, 14, 9, 3);
      blob(g, L.hatCol, 1.5);
      g.fillStyle = "#c03a3a";
      g.fillRect(-7, hy - 6, 14, 2);
      break;
    case "flat":
      ell(g, view === "side" ? 3 : 0, hy - 4, 10, 4.5);
      blob(g, L.hatCol, 1.5);
      break;
    case "rain":
      ell(g, 0, hy - 3, 13, 5);
      blob(g, L.hatCol, 1.5);
      g.beginPath();
      g.arc(0, hy - 4, 8, Math.PI, 0);
      blob(g, L.hatCol, 1.5);
      break;
  }
}

function drawHair(g, L, view, hy, layer) {
  const c = L.hair;
  if (L.hood || L.helmet) return;
  if (layer === "back") {
    if (L.hs === "long") {
      rr(g, -10, hy - 4, 20, view === "back" ? 18 : 15, 6);
      blob(g, c, 1.5);
    }
    if (L.hs === "pony" && view !== "front") {
      ell(g, view === "side" ? -9 : 0, hy + 4, 3.5, 7);
      blob(g, c, 1.3);
    }
    return;
  }
  if (L.hs === "bald") {
    if (view !== "back") {
      ell(g, -3, hy - 6, 2.5, 1.5);
      g.fillStyle = "rgba(255,255,255,0.4)";
      g.fill();
    }
    return;
  }
  if (view === "back") {
    circ(g, 0, hy, 8.8);
    blob(g, c, 1.5);
  } else if (view === "side") {
    g.beginPath();
    g.arc(0, hy, 9, Math.PI * 0.85, Math.PI * 1.9);
    g.lineTo(-2, hy - 2);
    g.closePath();
    blob(g, c, 1.4);
  } else {
    g.beginPath();
    g.arc(0, hy, 9, Math.PI, 0);
    g.quadraticCurveTo(4, hy - 4, 0, hy - 3);
    g.quadraticCurveTo(-5, hy - 5, -9, hy);
    g.closePath();
    blob(g, c, 1.4);
  }
  if (L.hs === "bun") {
    circ(g, 0, hy - 10, 4.5);
    blob(g, c, 1.4);
  }
  if (L.hs === "curly")
    for (let i = 0; i < 5; i++) {
      circ(g, -8 + i * 4, hy - 7 + Math.abs(i - 2), 3.5);
      blob(g, c, 1);
    }
  if (L.hs === "spiky") {
    g.beginPath();
    for (let i = 0; i < 5; i++) {
      g.lineTo(-8 + i * 4, hy - 7);
      g.lineTo(-6 + i * 4, hy - 13);
    }
    g.lineTo(9, hy - 6);
    g.closePath();
    blob(g, c, 1.2);
  }
  if (L.hs === "pony" && view === "front") {
    ell(g, 9, hy + 3, 3, 6);
    blob(g, c, 1.2);
  }
}

function torsoFill(g, L, x, y, w, h) {
  rr(g, x, y, w, h, 5);
  blob(g, L.shirt, 1.6);
  if (L.stripes) {
    g.save();
    rr(g, x, y, w, h, 5);
    g.clip();
    g.fillStyle = L.stripeCol;
    for (let yy = y + 3; yy < y + h; yy += 5) g.fillRect(x, yy, w, 2.2);
    g.restore();
    rr(g, x, y, w, h, 5);
    g.lineWidth = 1.6;
    g.strokeStyle = INK;
    g.stroke();
  }
  if (L.coat) {
    g.fillStyle = shade(L.shirt, -0.2);
    g.fillRect(x + w / 2 - 1, y + 2, 2, h - 3);
  }
}

function drawHuman(g, h, scaleOverride) {
  const L = h.look,
    s = scaleOverride || L.s;
  const view = h.face === "down" ? "front" : h.face === "up" ? "back" : "side";
  const flip = h.face === "left" ? -1 : 1;
  const moving = h.spd > 6 && h.mode !== "booked";
  const ph = h.phase || 0;
  const sw = moving ? Math.sin(ph) : 0;
  const bob = moving ? -Math.abs(Math.cos(ph)) * 1.6 : 0;
  const sit = h.mode === "booked";
  const tired = h.mode === "tired";
  const riding = L.helmet && h.role === "scooter" && !sit;
  g.save();
  g.translate(h.x, h.y);
  // shadow
  ell(g, 0, 0, 11 * s, 4 * s);
  g.fillStyle = "rgba(25,20,50,0.28)";
  g.fill();
  g.scale(s * flip, s * (sit ? 0.78 : 1));
  if (h.hop) g.translate(0, -h.hop);
  if (tired) g.rotate(view === "side" ? 0.25 : 0);
  if (riding) g.translate(0, -5);
  const hy = -40 + bob;
  const legCol = L.pants,
    sk = L.skin;
  // cape (magpie)
  if (L.cape && view !== "front") {
    g.beginPath();
    g.moveTo(-9, hy + 10);
    g.quadraticCurveTo(-16 - sw * 3, hy + 30, -12 - sw * 4, hy + 40);
    g.lineTo(10, hy + 40);
    g.quadraticCurveTo(12, hy + 26, 9, hy + 10);
    g.closePath();
    blob(g, "#5a2a8a", 1.5);
  }
  // sack behind
  if (h.carry === "sack" && view !== "back") {
    circ(g, view === "side" ? -10 : 10, hy + 14, 9);
    blob(g, "#a8844f", 1.6);
    g.fillStyle = INK;
    g.font = "bold 9px sans-serif";
    g.textAlign = "center";
    g.textBaseline = "middle";
    g.fillText("$", view === "side" ? -10 : 10, hy + 15);
  }
  // scooter
  if (riding) {
    if (view === "side") {
      g.fillStyle = INK;
      rr(g, -14, 2, 28, 4, 2);
      g.fill();
      circ(g, -11, 7, 3.5);
      blob(g, "#555", 1);
      circ(g, 11, 7, 3.5);
      blob(g, "#555", 1);
      limb(g, 11, 4, 9, -26, 2, "#9aa");
      limb(g, 6, -26, 12, -26, 2, "#9aa");
    } else {
      rr(g, -3, -6, 6, 16, 2);
      blob(g, "#555", 1.2);
      if (view === "front") {
        limb(g, 0, 6, 0, -26, 2, "#9aa");
        limb(g, -7, -26, 7, -26, 2, "#9aa");
      }
    }
  }
  drawHair(g, L, view, hy, "back");
  // legs
  if (view === "side") {
    const legLen = 16,
      hipY = -16 + bob;
    const a1 = riding ? 0.1 : sw * 0.55,
      a2 = riding ? -0.1 : -sw * 0.55;
    const drawLeg = (a, col) => {
      g.save();
      g.translate(0, hipY);
      g.rotate(a);
      if (L.skirt) {
        rr(g, -2.5, 0, 5, legLen, 2);
        blob(g, sk, 1.3);
      } else {
        rr(g, -3, 0, 6, legLen, 2.5);
        blob(g, col, 1.3);
      }
      ell(g, 2, legLen, 4.5, 2.6);
      blob(g, L.shoes, 1.2);
      g.restore();
    };
    drawLeg(a2, shade(legCol, -0.2));
    drawLeg(a1, legCol);
    if (L.skirt) {
      g.beginPath();
      g.moveTo(-7, hipY - 3);
      g.lineTo(8, hipY - 3);
      g.lineTo(10, hipY + 6);
      g.lineTo(-9, hipY + 6);
      g.closePath();
      blob(g, L.pants, 1.4);
    }
  } else {
    const liftL = riding ? 0 : Math.max(0, sw) * 3,
      liftR = riding ? 0 : Math.max(0, -sw) * 3;
    const lc = L.skirt ? sk : legCol;
    rr(g, -6, -16 + bob, 5, 16 - liftL, 2);
    blob(g, lc, 1.3);
    rr(g, 1, -16 + bob, 5, 16 - liftR, 2);
    blob(g, lc, 1.3);
    ell(g, -3.5, -liftL, 3.6, 2.4);
    blob(g, L.shoes, 1.2);
    ell(g, 3.5, -liftR, 3.6, 2.4);
    blob(g, L.shoes, 1.2);
    if (L.skirt) {
      g.beginPath();
      g.moveTo(-8, -18 + bob);
      g.lineTo(8, -18 + bob);
      g.lineTo(10, -9 + bob);
      g.lineTo(-10, -9 + bob);
      g.closePath();
      blob(g, L.pants, 1.4);
    }
  }
  // arms + torso
  const armCol = L.shirt;
  const holdUp = h.mode === "spray";
  const handsUp = h.mode === "booked" || h.mode === "robbed";
  if (view === "side") {
    const sa = riding ? 0.9 : -sw * 0.6;
    g.save();
    g.translate(0, -28 + bob);
    g.rotate(riding ? -1.1 : sa);
    limb(g, 0, 0, 0, 12, 4, shade(armCol, -0.15));
    g.restore();
    torsoFill(g, L, -6.5, -32 + bob, 13, 18);
    if (L.bag) {
      rr(g, -10, -26 + bob, 7, 9, 2);
      blob(g, L.bag, 1.2);
    }
    g.save();
    g.translate(0, -28 + bob);
    g.rotate(holdUp ? -1.6 : riding ? -1.1 : -sa);
    limb(g, 0, 0, 0, 12, 4, armCol);
    circ(g, 0, 13, 2.4);
    blob(g, sk, 1);
    if (L.spray && (h.mode === "spray" || h.role === "tagger")) {
      rr(g, -2.5, 12, 5, 9, 1.5);
      blob(g, L.spray, 1);
    }
    if (h.carry === "fish") drawFish(g, 0, 16, 0.6, "#7fb3d5", Math.PI / 2);
    if (h.carry === "wallet") {
      rr(g, -3, 12, 6, 5, 1);
      blob(g, "#7a4a2e", 1);
    }
    if (L.snack && h.hasSnack) {
      rr(g, -3, 12, 6, 7, 1);
      blob(g, L.snack, 1);
    }
    g.restore();
  } else {
    const swA = riding ? 0 : sw * 3;
    torsoFill(g, L, -8.5, -32 + bob, 17, 18);
    if (L.bag && view === "back") {
      rr(g, -6, -30 + bob, 12, 13, 3);
      blob(g, L.bag, 1.3);
    }
    if (handsUp) {
      limb(g, -8, -29 + bob, -11, -40 + bob, 4, armCol);
      limb(g, 8, -29 + bob, 11, -40 + bob, 4, armCol);
      circ(g, -11, -41 + bob, 2.4);
      blob(g, sk, 1);
      circ(g, 11, -41 + bob, 2.4);
      blob(g, sk, 1);
    } else {
      limb(g, -8, -29 + bob, -10.5, -17 + bob + swA, 4, armCol);
      limb(g, 8, -29 + bob, holdUp ? 10 : 10.5, (holdUp ? -40 : -17 - swA) + bob, 4, armCol);
      circ(g, -10.5, -16 + bob + swA, 2.4);
      blob(g, sk, 1);
      circ(g, holdUp ? 10 : 10.5, (holdUp ? -41 : -16 - swA) + bob, 2.4);
      blob(g, sk, 1);
      if (L.spray && h.role === "tagger") {
        rr(g, holdUp ? 7.5 : 8, (holdUp ? -50 : -15 - swA) + bob, 5, 9, 1.5);
        blob(g, L.spray, 1);
      }
      if (h.carry === "fish") drawFish(g, 12, -12 + bob, 0.6, "#7fb3d5", Math.PI / 2);
      if (h.carry === "wallet") {
        rr(g, 8, -16 + bob, 6, 5, 1);
        blob(g, "#7a4a2e", 1);
      }
      if (L.snack && h.hasSnack) {
        rr(g, -14, -18 + bob + swA, 6, 7, 1);
        blob(g, L.snack, 1);
      }
    }
    if (L.bag && view === "front") {
      g.strokeStyle = INK;
      g.lineWidth = 1.2;
      g.beginPath();
      g.moveTo(-7, -31 + bob);
      g.lineTo(6, -20 + bob);
      g.stroke();
    }
  }
  if (L.cape && view === "front") {
    g.fillStyle = "#5a2a8a";
    g.fillRect(-9, -32 + bob, 3, 4);
    g.fillRect(6, -32 + bob, 3, 4);
  }
  if (h.carry === "sack" && view === "back") {
    circ(g, 6, hy + 14, 9);
    blob(g, "#a8844f", 1.6);
  }
  // head
  circ(g, view === "side" ? 1 : 0, hy, 8.5);
  blob(g, sk, 1.6);
  if (view === "side") {
    circ(g, 9, hy + 1, 2);
    blob(g, sk, 0);
    g.strokeStyle = INK;
    g.lineWidth = 1.2;
    g.beginPath();
    g.arc(9, hy + 1, 2, -1.2, 1.4);
    g.stroke();
  }
  drawHair(g, L, view, hy, "front");
  // face
  const angry = h.angry,
    shocked = h.shocked;
  if (view === "front") {
    const look = h.glance ? h.glance * 2 : 0;
    g.fillStyle = INK;
    if (sit) {
      g.fillRect(-4.5, hy, 3, 1.3);
      g.fillRect(1.5, hy, 3, 1.3);
    } else {
      ell(g, -3.2 + look, hy, 1.3, shocked ? 2 : 1.6);
      g.fill();
      ell(g, 3.2 + look, hy, 1.3, shocked ? 2 : 1.6);
      g.fill();
    }
    if (angry) {
      g.strokeStyle = INK;
      g.lineWidth = 1.4;
      g.beginPath();
      g.moveTo(-5.5, hy - 4);
      g.lineTo(-1.5, hy - 2.5);
      g.moveTo(5.5, hy - 4);
      g.lineTo(1.5, hy - 2.5);
      g.stroke();
    }
    g.strokeStyle = INK;
    g.lineWidth = 1.2;
    g.beginPath();
    if (shocked) {
      circ(g, 0, hy + 4.5, 1.8);
      g.stroke();
    } else if (sit || tired) {
      g.arc(0, hy + 6, 2.5, Math.PI * 1.15, Math.PI * 1.85);
      g.stroke();
    } else if (h.happy) {
      g.arc(0, hy + 3, 2.5, 0.2, Math.PI - 0.2);
      g.stroke();
    } else {
      g.moveTo(-1.5, hy + 4);
      g.lineTo(1.5, hy + 4);
      g.stroke();
    }
    if (L.glasses) {
      g.strokeStyle = INK;
      g.lineWidth = 1.1;
      circ(g, -3.2, hy, 2.6);
      g.stroke();
      circ(g, 3.2, hy, 2.6);
      g.stroke();
    }
    if (L.mask) {
      rr(g, -8.5, hy - 3, 17, 5, 2);
      g.fillStyle = "#1c1c24";
      g.fill();
      circ(g, -3.2, hy - 0.5, 1.6);
      g.fillStyle = "#fff";
      g.fill();
      circ(g, 3.2, hy - 0.5, 1.6);
      g.fill();
      g.fillStyle = INK;
      circ(g, -3.2 + (h.glance || 0), hy - 0.5, 0.8);
      g.fill();
      circ(g, 3.2 + (h.glance || 0), hy - 0.5, 0.8);
      g.fill();
    }
  } else if (view === "side") {
    g.fillStyle = INK;
    ell(g, 5, hy - 0.5, 1.2, sit ? 0.5 : 1.6);
    g.fill();
    if (angry) {
      g.strokeStyle = INK;
      g.lineWidth = 1.3;
      g.beginPath();
      g.moveTo(2.5, hy - 4.5);
      g.lineTo(7, hy - 3);
      g.stroke();
    }
    if (L.mask) {
      rr(g, -1, hy - 3, 11, 4.5, 2);
      g.fillStyle = "#1c1c24";
      g.fill();
      circ(g, 5.5, hy - 1, 1.5);
      g.fillStyle = "#fff";
      g.fill();
    }
    if (L.glasses) {
      g.strokeStyle = INK;
      g.lineWidth = 1.1;
      circ(g, 5, hy - 0.5, 2.6);
      g.stroke();
    }
  }
  drawHat(g, L, view, hy);
  g.restore();
}

/* ---------- the cat (Officer Whiskers) ---------- */
const CAT = {
  fur: "#554a40",
  furD: "#2e2722",
  stripe: "#1f1915",
  furL: "#6e6156",
  cream: "#b8a793",
  cap: "#2747c9",
  capD: "#1a2f8a",
  badge: "#ffd23f",
  eye: "#5ad17a",
  nose: "#ff8fa3",
};
// coat looks the player can pick; the tabby (photo colours) is the default
const CAT_LOOKS = {
  tabby: { name: "Tabby", cost: 0, fur: "#554a40", furD: "#2e2722", stripe: "#1f1915", cream: "#b8a793" },
  ginger: { name: "Ginger", cost: 40, fur: "#f2973a", furD: "#cf7426", stripe: "#7a3812", cream: "#fff1dc" },
  silver: { name: "Silver", cost: 60, fur: "#9aa3ad", furD: "#6a727d", stripe: "#3a3f47", cream: "#e8ebef" },
  smoke: { name: "Smoke", cost: 80, fur: "#6d6a70", furD: "#45434a", stripe: "#24232a", cream: "#c9c6cc" },
};
function setCatLook(name) {
  Object.assign(CAT, CAT_LOOKS[name] || CAT_LOOKS.tabby);
}
setCatLook("tabby");
function drawCatEars(g, view, flat) {
  const lift = flat ? 4 : 0;
  if (view === "side") {
    g.beginPath();
    g.moveTo(6, -24 + lift);
    g.lineTo(5 + (flat ? -4 : 0), -34 + lift * 1.5);
    g.lineTo(12, -27 + lift);
    g.closePath();
    blob(g, CAT.fur, 1.5);
    g.beginPath();
    g.moveTo(7, -26 + lift);
    g.lineTo(6.5 + (flat ? -3 : 0), -31 + lift * 1.5);
    g.lineTo(10, -27 + lift);
    g.closePath();
    g.fillStyle = CAT.nose;
    g.fill();
  } else {
    for (const sx of [-1, 1]) {
      g.beginPath();
      g.moveTo(sx * 9, -26 + lift);
      g.lineTo(sx * (8.5 + (flat ? 5 : 0)), -37 + lift * 1.8);
      g.lineTo(sx * 2.5, -31 + lift * 0.5);
      g.closePath();
      blob(g, CAT.fur, 1.5);
      if (view === "front") {
        g.beginPath();
        g.moveTo(sx * 7.5, -28 + lift);
        g.lineTo(sx * (8 + (flat ? 4 : 0)), -34 + lift * 1.8);
        g.lineTo(sx * 4, -31 + lift * 0.5);
        g.closePath();
        g.fillStyle = CAT.nose;
        g.fill();
      }
    }
  }
}
function drawCatCap(g, view) {
  if (view === "side") {
    ell(g, 11, -27.5, 8.5, 4.2);
    blob(g, CAT.cap, 1.6);
    g.fillStyle = CAT.capD;
    g.fillRect(3.5, -27, 15, 2.5);
    ell(g, 19, -25, 5, 1.8);
    blob(g, "#14161f", 1.2);
    circ(g, 15, -28.5, 1.9);
    blob(g, CAT.badge, 1);
  } else {
    ell(g, 0, -31.5, 10.5, 4.8);
    blob(g, CAT.cap, 1.6);
    g.fillStyle = CAT.capD;
    g.fillRect(-9, -30.5, 18, 2.6);
    if (view === "front") {
      ell(g, 0, -27.8, 8.5, 2.2);
      blob(g, "#14161f", 1.2);
      star(g, 0, -32.5, 3, 1.3);
      blob(g, CAT.badge, 0.9);
    }
  }
}
function drawCat(g, c, time) {
  const view = c.face === "down" ? "front" : c.face === "up" ? "back" : "side";
  const flip = c.face === "left" ? -1 : 1;
  const ph = c.phase,
    moving = c.spd > 8 && c.state === "move";
  const st = c.state;
  const z = c.z || 0;
  g.save();
  g.translate(c.x, c.y);
  g.scale(1.3, 1.3);
  // shadow
  const sh = 1 - Math.min(0.5, z / 60);
  ell(g, 0, 0, 13 * sh, 5 * sh);
  g.fillStyle = "rgba(25,20,50,0.3)";
  g.fill();
  if (c.zoom > 0) {
    ell(g, 0, -12, 20, 16);
    g.fillStyle = `hsla(${(time * 400) % 360},90%,65%,0.25)`;
    g.fill();
  }
  g.translate(0, -z);
  let sx = c.sx,
    sy = c.sy;
  if (c.sneak && st === "move") sy *= 0.84;
  if (view === "side") g.scale(flip * sx, sy);
  else g.scale(sx, sy);
  if (st === "windup") g.translate(Math.sin(time * 60) * 1.4, 0);
  if (c.spin) g.rotate(c.spin);
  const leg = (x, y, a, col, len = 8) => {
    g.save();
    g.translate(x, y);
    g.rotate(a);
    rr(g, -2.4, 0, 4.8, len, 2.2);
    blob(g, col, 1.3);
    g.fillStyle = CAT.stripe;
    g.fillRect(-2, 1.8, 4, 1.4);
    g.fillRect(-2, 4.6, 4, 1.4);
    ell(g, 0.5, len, 3, 2);
    blob(g, CAT.cream, 1.1);
    g.restore();
  };
  const tabby = (cx, cy, rx, ry, draw) => {
    g.save();
    ell(g, cx, cy, rx - 0.8, ry - 0.8);
    g.clip();
    g.strokeStyle = CAT.stripe;
    g.lineCap = "round";
    draw();
    g.restore();
  };
  const tailRings = (path, w) => {
    g.strokeStyle = CAT.stripe;
    g.lineWidth = w;
    g.lineCap = "butt";
    g.setLineDash([2.4, 3.6]);
    path();
    g.stroke();
    g.setLineDash([]);
    g.lineCap = "round";
  };
  const tailSw = Math.sin(time * (c.alert ? 9 : 3) + c.seed) * (moving ? 3 : 6);
  const flatEars = c.sneak || st === "windup";
  if (view === "side") {
    // tail
    const tx = -11,
      ty = -11;
    const tailPath = () => {
      g.beginPath();
      g.moveTo(tx, ty);
      g.bezierCurveTo(
        tx - 10,
        ty - 2,
        tx - 12 + tailSw * 0.4,
        ty - 14,
        tx - 6 + tailSw,
        ty - 22 - (st === "pounce" ? -12 : 0),
      );
    };
    g.lineCap = "round";
    tailPath();
    g.strokeStyle = INK;
    g.lineWidth = 7.5;
    g.stroke();
    tailPath();
    g.strokeStyle = CAT.fur;
    g.lineWidth = 4.8;
    g.stroke();
    tailRings(tailPath, 4.8);
    const stride = moving ? Math.sin(ph) * (c.sprinting ? 0.75 : 0.5) : 0;
    const air = st === "pounce";
    const leap = st === "windup" ? 0 : 0;
    leg(-8, -7, air ? 1.1 : -stride + leap, CAT.furD);
    leg(8, -7, air ? -1.1 : stride, CAT.furD);
    // body
    ell(g, 0, -11, 13, 7.6);
    blob(g, CAT.fur, 1.7);
    ell(g, 1, -7.5, 8, 3.2);
    g.fillStyle = CAT.cream;
    g.fill();
    tabby(0, -11, 13, 7.6, () => {
      g.lineWidth = 3;
      g.beginPath();
      g.moveTo(-12, -17.5);
      g.quadraticCurveTo(0, -19.5, 10, -17.5);
      g.stroke();
      g.lineWidth = 2.4;
      for (const ox of [-10, -5.5, -1, 3.5]) {
        g.beginPath();
        g.moveTo(ox - 1, -19);
        g.quadraticCurveTo(ox + 2.2, -14, ox + 0.5, -9.5);
        g.stroke();
      }
    });
    leg(-6, -7, air ? 1.2 : stride, CAT.fur);
    leg(9.5, -7, air ? -1.2 : -stride, CAT.fur);
    // collar
    rr(g, 5.5, -18, 4, 9, 2);
    blob(g, CAT.cap, 1.2);
    star(g, 9, -10.5, 2.8, 1.2);
    blob(g, CAT.badge, 0.8);
    // head
    drawCatEars(g, "side", flatEars);
    circ(g, 11, -19, 9.4);
    blob(g, CAT.fur, 1.7);
    g.strokeStyle = CAT.stripe;
    g.lineWidth = 1.6;
    g.lineCap = "round";
    for (const [x1, y1, x2, y2] of [
      [6.5, -21, 9.5, -20],
      [6, -18, 9, -17.5],
      [5.5, -15, 8.5, -15],
    ]) {
      g.beginPath();
      g.moveTo(x1, y1);
      g.lineTo(x2, y2);
      g.stroke();
    }
    ell(g, 16, -16.5, 4.4, 3.2);
    g.fillStyle = CAT.cream;
    g.fill();
    g.beginPath();
    g.moveTo(19.6, -18.8);
    g.lineTo(18, -17);
    g.lineTo(17, -19);
    g.closePath();
    g.fillStyle = CAT.nose;
    g.fill();
    // eye
    const blink = Math.sin(time * 1.3 + c.seed) > 0.985;
    if (blink || c.happyT > 0) {
      g.strokeStyle = INK;
      g.lineWidth = 1.4;
      g.beginPath();
      g.arc(13.5, -20, 2.2, Math.PI * 1.1, Math.PI * 1.9);
      g.stroke();
    } else {
      ell(g, 13.5, -20.5, 3.1, 3.7);
      blob(g, "#fff", 1.1);
      ell(g, 14.2, -20.5, 2.3, 3);
      g.fillStyle = c.dizzy > 0 ? "#ffd23f" : CAT.eye;
      g.fill();
      ell(g, 14.5, -20.5, 1, 2.5);
      g.fillStyle = INK;
      g.fill();
      circ(g, 13.6, -21.8, 0.9);
      g.fillStyle = "#fff";
      g.fill();
    }
    g.strokeStyle = INK;
    g.lineWidth = 0.9;
    g.beginPath();
    for (const a of [-0.25, 0, 0.25]) {
      g.moveTo(17, -16.5);
      g.lineTo(17 + Math.cos(a) * 9, -16.5 + Math.sin(a) * 4);
    }
    g.stroke();
    drawCatCap(g, "side");
  } else {
    const back = view === "back";
    const stride = moving ? Math.sin(ph) : 0;
    // tail
    const tailPath = () => {
      g.beginPath();
      if (back) {
        g.moveTo(0, -8);
        g.bezierCurveTo(0 + tailSw, -18, 6 + tailSw, -26, 2 + tailSw * 1.2, -32);
      } else {
        g.moveTo(7, -6);
        g.bezierCurveTo(14, -6, 16 + tailSw * 0.5, -14, 13 + tailSw, -22);
      }
    };
    g.lineCap = "round";
    if (!back) {
      tailPath();
      g.strokeStyle = INK;
      g.lineWidth = 7.5;
      g.stroke();
      tailPath();
      g.strokeStyle = CAT.fur;
      g.lineWidth = 4.8;
      g.stroke();
      tailRings(tailPath, 4.8);
    }
    // back legs (visible as feet)
    ell(g, -6, -2 - Math.max(0, stride) * 2, 3.4, 2.4);
    blob(g, CAT.cream, 1.2);
    ell(g, 6, -2 - Math.max(0, -stride) * 2, 3.4, 2.4);
    blob(g, CAT.cream, 1.2);
    // body
    ell(g, 0, -11, 9.5, st === "pounce" ? 11 : 9.2);
    blob(g, CAT.fur, 1.7);
    const bry = st === "pounce" ? 11 : 9.2;
    if (back)
      tabby(0, -11, 9.5, bry, () => {
        g.lineWidth = 2.8;
        g.beginPath();
        g.moveTo(0, -20);
        g.lineTo(0, -3);
        g.stroke();
        g.lineWidth = 2.3;
        for (const oy of [-17, -12.5, -8, -3.5]) {
          g.beginPath();
          g.moveTo(-10, oy + 1.5);
          g.quadraticCurveTo(-4, oy - 1, 0, oy + 1);
          g.quadraticCurveTo(4, oy - 1, 10, oy + 1.5);
          g.stroke();
        }
      });
    else {
      tabby(0, -11, 9.5, bry, () => {
        g.lineWidth = 2.2;
        for (const oy of [-15, -10.5, -6])
          for (const sx2 of [-1, 1]) {
            g.beginPath();
            g.moveTo(sx2 * 10, oy);
            g.quadraticCurveTo(sx2 * 7, oy - 1.5, sx2 * 5.5, oy + 1);
            g.stroke();
          }
      });
      ell(g, 0, -9, 5.5, 6);
      g.fillStyle = CAT.cream;
      g.fill();
    }
    if (back) {
      tailPath();
      g.strokeStyle = INK;
      g.lineWidth = 7.5;
      g.stroke();
      tailPath();
      g.strokeStyle = CAT.fur;
      g.lineWidth = 4.8;
      g.stroke();
      tailRings(tailPath, 4.8);
    }
    // front paws
    if (!back) {
      ell(g, -3.8, -1.5 - Math.max(0, -stride) * 2.5, 3, 2.4);
      blob(g, CAT.cream, 1.2);
      ell(g, 3.8, -1.5 - Math.max(0, stride) * 2.5, 3, 2.4);
      blob(g, CAT.cream, 1.2);
    }
    // collar
    if (!back) {
      rr(g, -6, -19, 12, 3.4, 1.5);
      blob(g, CAT.cap, 1.1);
      star(g, 0, -15.5, 3, 1.3);
      blob(g, CAT.badge, 0.8);
    }
    drawCatEars(g, view, flatEars);
    circ(g, 0, -23, 11.2);
    blob(g, CAT.fur, 1.7);
    if (back) {
      tabby(0, -23, 9.6, 9.6, () => {
        g.lineWidth = 2.2;
        for (const ox of [-4.5, 0, 4.5]) {
          g.beginPath();
          g.moveTo(ox, -28);
          g.lineTo(ox * 0.9, -19);
          g.stroke();
        }
        for (const sx2 of [-1, 1]) {
          g.beginPath();
          g.moveTo(sx2 * 9.5, -23);
          g.lineTo(sx2 * 7, -22);
          g.moveTo(sx2 * 9.5, -19.5);
          g.lineTo(sx2 * 7, -19);
          g.stroke();
        }
      });
    } else {
      // tabby face: forehead bars, cheek stripes
      g.strokeStyle = CAT.stripe;
      g.lineCap = "round";
      g.lineWidth = 1.5;
      g.beginPath();
      g.moveTo(-1.6, -27.6);
      g.lineTo(-0.9, -25.6);
      g.moveTo(1.6, -27.6);
      g.lineTo(0.9, -25.6);
      g.stroke();
      g.lineWidth = 1.7;
      for (const sx2 of [-1, 1]) {
        g.beginPath();
        g.moveTo(sx2 * 9.2, -24);
        g.lineTo(sx2 * 7.2, -23.2);
        g.moveTo(sx2 * 9.4, -21.2);
        g.lineTo(sx2 * 7, -20.8);
        g.stroke();
      }
      ell(g, 0, -19.5, 5.8, 3.8);
      g.fillStyle = CAT.cream;
      g.fill();
      const blink = Math.sin(time * 1.3 + c.seed) > 0.985;
      for (const sx2 of [-1, 1]) {
        const ex = sx2 * 4.4,
          ey = -24;
        if (blink || c.happyT > 0) {
          g.strokeStyle = INK;
          g.lineWidth = 1.4;
          g.beginPath();
          g.arc(ex, ey + 1, 2.4, Math.PI * 1.1, Math.PI * 1.9);
          g.stroke();
        } else {
          ell(g, ex, ey, 3.3, 3.9);
          blob(g, "#fff", 1.1);
          ell(g, ex + 0.3, ey, 2.5, 3.2);
          g.fillStyle = c.dizzy > 0 ? "#ffd23f" : CAT.eye;
          g.fill();
          ell(g, ex + 0.3, ey, 1, 2.7);
          g.fillStyle = INK;
          g.fill();
          circ(g, ex - 0.7, ey - 1.4, 0.95);
          g.fillStyle = "#fff";
          g.fill();
        }
      }
      g.beginPath();
      g.moveTo(-1.5, -21);
      g.lineTo(1.5, -21);
      g.lineTo(0, -19.4);
      g.closePath();
      g.fillStyle = CAT.nose;
      g.fill();
      g.strokeStyle = INK;
      g.lineWidth = 1;
      g.beginPath();
      g.moveTo(0, -19.4);
      g.quadraticCurveTo(-1.5, -17.5, -3, -18.4);
      g.moveTo(0, -19.4);
      g.quadraticCurveTo(1.5, -17.5, 3, -18.4);
      g.stroke();
      g.lineWidth = 0.9;
      g.beginPath();
      for (const sx2 of [-1, 1])
        for (const a of [-0.2, 0.05, 0.3]) {
          g.moveTo(sx2 * 4.5, -19.5);
          g.lineTo(sx2 * (4.5 + Math.cos(a) * 10), -19.5 + Math.sin(a) * 4);
        }
      g.stroke();
    }
    drawCatCap(g, view);
  }
  g.restore();
}

function drawHiddenCat(g, c, time, kind) {
  // only eyes peeking from a box or bush
  const blink = Math.sin(time * 1.7) > 0.95;
  g.save();
  g.translate(c.x, c.y - (kind === 1 ? 14 : 8));
  for (const sx of [-1, 1]) {
    if (blink) {
      g.strokeStyle = "#ffd23f";
      g.lineWidth = 1.5;
      g.beginPath();
      g.moveTo(sx * 5 - 2.5, 0);
      g.lineTo(sx * 5 + 2.5, 0);
      g.stroke();
    } else {
      ell(g, sx * 5, 0, 2.6, 3);
      g.fillStyle = "#d6ff7a";
      g.fill();
      ell(g, sx * 5, 0, 0.8, 2.4);
      g.fillStyle = INK;
      g.fill();
    }
  }
  // ear tips + cap peeking
  if (kind === 1) {
    g.beginPath();
    g.moveTo(-9, -6);
    g.lineTo(-7, -13);
    g.lineTo(-3, -7);
    g.closePath();
    blob(g, CAT.fur, 1.2);
    g.beginPath();
    g.moveTo(9, -6);
    g.lineTo(7, -13);
    g.lineTo(3, -7);
    g.closePath();
    blob(g, CAT.fur, 1.2);
    ell(g, 0, -7, 7, 3);
    blob(g, CAT.cap, 1.2);
  }
  g.restore();
}

function drawPigeon(g, p, time) {
  g.save();
  g.translate(p.x, p.y);
  if (p.z > 0) {
    ell(g, 0, 0, 5, 2);
    g.fillStyle = "rgba(25,20,50,0.2)";
    g.fill();
  }
  g.translate(0, -p.z - 4);
  g.scale(p.vx < 0 ? -1 : 1, 1);
  const flap = p.z > 0 ? Math.sin(time * 40 + p.seed) * 6 : 0;
  if (p.z > 0) {
    g.beginPath();
    g.moveTo(-2, -1);
    g.lineTo(-6, -6 - flap);
    g.lineTo(3, -2);
    g.closePath();
    blob(g, "#8a92a8", 1);
  }
  ell(g, 0, 0, 5.5, 3.6);
  blob(g, "#9aa2b8", 1.2);
  const peck = p.z === 0 && Math.sin(time * 6 + p.seed) > 0.6 ? 2 : 0;
  circ(g, 4.5, -2.5 + peck, 2.6);
  blob(g, "#7a8298", 1.1);
  g.fillStyle = "#6fd1a0";
  g.fillRect(2.5, -0.5 + peck * 0.5, 3, 1.4);
  g.fillStyle = "#f2a03a";
  g.fillRect(6.8, -2.5 + peck, 2, 1);
  if (p.z > 0) {
    g.beginPath();
    g.moveTo(-2, -1);
    g.lineTo(-4, -7 + flap);
    g.lineTo(3, -2);
    g.closePath();
    blob(g, "#a8b0c4", 1);
  }
  g.restore();
}

function drawLitter(g, l) {
  g.save();
  g.translate(l.x, l.y);
  g.rotate(l.rot);
  if (l.kind === 0) {
    rr(g, -5, -3.5, 10, 7, 1.5);
    blob(g, l.col, 1.2);
    g.fillStyle = "#fff";
    g.fillRect(-2, -1, 4, 2);
  } else if (l.kind === 1) {
    g.beginPath();
    g.moveTo(-5, -4);
    g.lineTo(5, -3);
    g.lineTo(4, 4);
    g.lineTo(-4, 3);
    g.closePath();
    blob(g, "#f4f4f4", 1.2);
  } else {
    rr(g, -3, -6, 6, 12, 2);
    blob(g, l.col, 1.2);
  }
  g.restore();
}

function drawPortrait(canvas, look, role) {
  const g = canvas.getContext("2d");
  const W = canvas.width,
    H = canvas.height;
  g.clearRect(0, 0, W, H);
  const h = {
    x: W / 2,
    y: H - 8,
    look,
    face: "down",
    spd: 0,
    phase: 0,
    mode: "walk",
    role,
    angry: role !== "civ",
    carry:
      role === "shoplifter" ? "sack" : role === "fish" ? "fish" : role === "pickpocket" ? "wallet" : null,
    hasSnack: role === "litter",
  };
  drawHuman(g, h, (H - 12) / 48);
}

/* ---------- pre-drawn sprite cache ----------
   People, cars, trees, lamps and traffic lights are dozens of vector paths each. Each
   distinct pose is drawn once into a small canvas at the resolution the screen needs and
   copied on later frames, which keeps phones at 60 fps. The art routines are unchanged;
   the cache calls them. Keys hold everything that changes the picture, with the walk phase
   rounded to 12 steps. Matches src/sprites.rs in the desktop build. */
const Sprites = {
  scale: 1,
  map: new Map(),
  bytes: 0,
  frame: 0,
  enabled: true,
  hits: 0,
  misses: 0,
  BUDGET: 32 * 1024 * 1024,
  begin(scale) {
    const s = clamp(Math.ceil(scale * 4) / 4, 0.5, 4);
    if (s !== this.scale) {
      this.clear();
      this.scale = s;
    }
    this.frame++;
    if (this.bytes > this.BUDGET) this.evict();
  },
  clear() {
    this.map.clear();
    this.bytes = 0;
  },
  evict() {
    // drop the least recently used half
    const ages = [...this.map.values()].map((e) => e.used).sort((a, b) => a - b),
      cut = ages[ages.length >> 1];
    for (const [k, e] of this.map)
      if (e.used <= cut) {
        this.map.delete(k);
        this.bytes -= e.c.width * e.c.height * 4;
      }
  },
  // draw sprite `key` with its anchor at (ax, ay); (x0, y0, w, h) is its box in world units
  // around the anchor and draw(g) paints it with the anchor at the origin
  blit(g, key, x0, y0, w, h, ax, ay, draw) {
    if (!this.enabled) {
      g.save();
      g.translate(ax, ay);
      draw(g);
      g.restore();
      return;
    }
    const s = this.scale;
    let e = this.map.get(key);
    if (e) this.hits++;
    else {
      this.misses++;
      const px0 = Math.floor(x0 * s),
        py0 = Math.floor(y0 * s);
      const c = document.createElement("canvas");
      c.width = Math.max(1, Math.ceil((x0 + w) * s) - px0);
      c.height = Math.max(1, Math.ceil((y0 + h) * s) - py0);
      const cg = c.getContext("2d");
      cg.setTransform(s, 0, 0, s, -px0, -py0);
      draw(cg);
      e = { c, x0: px0 / s, y0: py0 / s, used: 0 };
      this.map.set(key, e);
      this.bytes += c.width * c.height * 4;
    }
    e.used = this.frame;
    g.drawImage(e.c, ax + e.x0, ay + e.y0, e.c.width / s, e.c.height / s);
  },
};
function humanSpriteKey(h) {
  const moving = h.spd > 6 && h.mode !== "booked";
  const step = moving ? Math.round((((((h.phase || 0) % TAU) + TAU) % TAU) / TAU) * 12) % 12 : -1;
  return `h${h.id}|${h.role}|${h.face}|${step}|${h.mode}|${h.carry || ""}|${h.hasSnack ? 1 : 0}|${h.angry ? 1 : 0}|${h.shocked > 0 ? 1 : 0}|${h.happy ? 1 : 0}|${Math.round((h.glance || 0) * 4)}|${Math.round((h.hop || 0) * 2)}`;
}
function drawHumanCached(g, h) {
  const lift = Math.max(0, h.hop || 0) * 1.1;
  Sprites.blit(g, humanSpriteKey(h), -34, -86 - lift, 68, 100 + lift, h.x, h.y, (c) => {
    c.translate(-h.x, -h.y);
    drawHuman(c, h);
  });
}
function drawCarCached(g, car, night) {
  g.save();
  g.translate(car.x, car.y);
  g.rotate(car.ang);
  Sprites.blit(
    g,
    `car|${car.color}|${car.type}|${night ? 1 : 0}|${car.braking ? 1 : 0}`,
    -52,
    -26,
    104,
    56,
    0,
    0,
    (c) => drawCarBody(c, 0, 0, 0, car.color, car.type, night, car.braking),
  );
  g.restore();
}
function drawTallPropCached(g, p, game) {
  let key, b;
  if (p.t === "tree") {
    const s = p.size;
    key = `tree|${s}|${p.hue}|${game && game.world ? game.world.themeName : ""}`;
    b = [-30 * s - 4, -60 * s - 6, 60 * s + 8, 60 * s + 10];
  } else if (p.t === "lamp") {
    key = `lamp|${game && game.night ? 1 : 0}`;
    b = [-12, -64, 24, 70];
  } else {
    key = `tall|${p.t}|${game ? game.lightState(p.axis) : "g"}`;
    b = [-10, -64, 20, 70];
  }
  Sprites.blit(g, key, b[0], b[1], b[2], b[3], p.x, p.y, (c) => {
    c.translate(-p.x, -p.y);
    drawTallProp(c, p, game);
  });
}
