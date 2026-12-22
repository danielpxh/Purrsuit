/* ============ WORLD: procedural city ============ */
const TL = {
  WALL: 0,
  SIDE: 1,
  ROAD: 2,
  CROSS: 3,
  GRASS: 4,
  PLAZA: 5,
  ALLEY: 6,
  BLDG: 7,
  WATER: 8,
  PATH: 9,
  PIER: 10,
  LOT: 11,
  ISECT: 12,
};
const NBX = 4,
  NBY = 3,
  BS = 11,
  RW = 2;
const SHOP_NAMES = [
  "BAKERY",
  "BOOKS",
  "GROCER",
  "TOYS",
  "CAFE",
  "FLOWERS",
  "PHARMACY",
  "ARCADE",
  "DELI",
  "HATS",
  "RECORDS",
  "YARN",
  "NOODLES",
  "BIKES",
  "PIZZA",
  "TEA",
];
const THEMES = {
  maple: {
    blocks: ["bldg", "park", "bldg", "bldg", "bldg", "plaza", "park", "bldg", "bldg", "bldg", "lot", "bldg"],
    homes: 0.6,
    tod: "morning",
    grass: "#8cc866",
  },
  market: {
    blocks: [
      "market",
      "bldg",
      "market",
      "bldg",
      "bldg",
      "plaza",
      "bldg",
      "park",
      "bldg",
      "market",
      "bldg",
      "lot",
    ],
    homes: 0.15,
    tod: "noon",
    grass: "#86c45e",
  },
  harbor: {
    blocks: [
      "bldg",
      "fishmarket",
      "bldg",
      "park",
      "bldg",
      "bldg",
      "fishmarket",
      "bldg",
      "pier",
      "pier",
      "pier",
      "pier",
    ],
    fixed: true,
    homes: 0.25,
    tod: "afternoon",
    grass: "#90c060",
  },
  downtown: {
    blocks: ["bldg", "bldg", "lot", "bldg", "plaza", "bldg", "bldg", "park", "bldg", "lot", "bldg", "bldg"],
    homes: 0,
    towers: 0.45,
    tod: "night",
    grass: "#5f9a4c",
  },
  heist: {
    blocks: ["bldg", "lot", "bldg", "park", "bldg", "plaza", "bldg", "bldg", "bldg", "bldg", "lot", "bldg"],
    homes: 0,
    towers: 0.4,
    tod: "night",
    grass: "#5f9a4c",
    jewel: true,
  },
  patrol: {
    blocks: [
      "bldg",
      "park",
      "market",
      "bldg",
      "bldg",
      "plaza",
      "bldg",
      "fishmarket",
      "lot",
      "bldg",
      "bldg",
      "park",
    ],
    homes: 0.3,
    tod: "noon",
    grass: "#88c462",
  },
};
const BLDG_COLORS = [
  "#e8836b",
  "#f0b85a",
  "#7fb7d6",
  "#b79ad6",
  "#e9a3b8",
  "#9fcf8a",
  "#f2d17a",
  "#d98c5f",
  "#8fc9c0",
  "#c4a57f",
];
const ROOF_COLORS = ["#8a4f4a", "#5b6475", "#6d5a8a", "#4f7a6a", "#9a6a3a", "#7a4a5f"];

class World {
  constructor(themeName, seed) {
    this.themeName = themeName;
    this.theme = THEMES[themeName];
    this.r = mulberry32(seed);
    this.W = 2 + NBX * BS + (NBX - 1) * RW;
    this.H = 2 + NBY * BS + (NBY - 1) * RW;
    const n = this.W * this.H;
    this.t = new Uint8Array(n); // tile type
    this.solid = new Uint8Array(n); // 0 free, 1 low (pounce over), 2 high
    this.hide = new Uint8Array(n); // 1 box, 2 bush
    this.cross = new Uint8Array(n); // crosswalk orientation 1 = across vertical road, 2 = across horizontal road
    this.props = [];
    this.tall = [];
    this.circles = [];
    this.buildings = [];
    this.stalls = [];
    this.lamps = [];
    this.windows = [];
    this.vroads = [];
    this.hroads = [];
    this.isects = [];
    this.exits = [];
    this.pigeonSpots = [];
    this.fountains = [];
    this.gen();
  }
  idx(x, y) {
    return y * this.W + x;
  }
  inb(x, y) {
    return x >= 0 && y >= 0 && x < this.W && y < this.H;
  }
  tile(x, y) {
    return this.inb(x, y) ? this.t[y * this.W + x] : TL.WALL;
  }
  set(x, y, v) {
    if (this.inb(x, y)) this.t[y * this.W + x] = v;
  }
  fill(x, y, w, h, v) {
    for (let j = y; j < y + h; j++) for (let i = x; i < x + w; i++) this.set(i, j, v);
  }
  walk(x, y) {
    return this.inb(x, y) && this.solid[y * this.W + x] === 0;
  }
  tileAt(px, py) {
    return this.tile(Math.floor(px / T), Math.floor(py / T));
  }
  isRoadT(t) {
    return t === TL.ROAD || t === TL.ISECT || t === TL.CROSS;
  }

  gen() {
    const r = this.r,
      th = this.theme;
    this.t.fill(TL.WALL);
    let blocks = th.blocks.slice();
    if (!th.fixed) {
      // shuffle while keeping the count; seed-driven
      shuffle(blocks, r);
    }
    this.blockTypes = blocks;
    for (let j = 0; j < NBY; j++) for (let i = 0; i < NBX; i++) this.genBlock(i, j, blocks[j * NBX + i]);
    // roads
    for (let i = 0; i < NBX - 1; i++) {
      const cx = 1 + (i + 1) * BS + i * RW;
      this.vroads.push(cx);
    }
    for (let j = 0; j < NBY - 1; j++) {
      const cy = 1 + (j + 1) * BS + j * RW;
      this.hroads.push(cy);
    }
    for (const cx of this.vroads)
      for (let y = 0; y < this.H; y++) {
        this.set(cx, y, TL.ROAD);
        this.set(cx + 1, y, TL.ROAD);
      }
    for (const cy of this.hroads)
      for (let x = 0; x < this.W; x++)
        for (const yy of [cy, cy + 1]) {
          this.set(x, yy, this.vroads.some((c) => x === c || x === c + 1) ? TL.ISECT : TL.ROAD);
        }
    for (const cx of this.vroads)
      for (const cy of this.hroads) {
        this.isects.push({ cx, cy, x: (cx + 1) * T, y: (cy + 1) * T });
        for (const [x, y] of [
          [cx, cy - 1],
          [cx + 1, cy - 1],
          [cx, cy + 2],
          [cx + 1, cy + 2],
        ]) {
          this.set(x, y, TL.CROSS);
          this.cross[this.idx(x, y)] = 1;
        }
        for (const [x, y] of [
          [cx - 1, cy],
          [cx - 1, cy + 1],
          [cx + 2, cy],
          [cx + 2, cy + 1],
        ]) {
          this.set(x, y, TL.CROSS);
          this.cross[this.idx(x, y)] = 2;
        }
      }
    // mid-block crosswalks on long road stretches (gives lawful crossings away from intersections)
    for (const cx of this.vroads)
      for (let j = 0; j < NBY; j++) {
        const y = 1 + j * (BS + RW) + 5;
        for (const x of [cx, cx + 1]) {
          this.set(x, y, TL.CROSS);
          this.cross[this.idx(x, y)] = 1;
        }
      }
    for (const cy of this.hroads)
      for (let i = 0; i < NBX; i++) {
        const x = 1 + i * (BS + RW) + 5;
        for (const y of [cy, cy + 1]) {
          this.set(x, y, TL.CROSS);
          this.cross[this.idx(x, y)] = 2;
        }
      }
    // exits
    for (const cx of this.vroads)
      for (const y of [0, this.H - 1]) for (const x of [cx, cx + 1]) this.exits.push({ x, y });
    for (const cy of this.hroads)
      for (const x of [0, this.W - 1]) for (const y of [cy, cy + 1]) this.exits.push({ x, y });
    // harbor: water at bottom border under piers
    if (this.themeName === "harbor")
      for (let x = 0; x < this.W; x++)
        if (this.tile(x, this.H - 1) === TL.WALL) this.set(x, this.H - 1, TL.WATER);
    // base solidity
    for (let i = 0; i < this.t.length; i++) {
      const t = this.t[i];
      if (t === TL.WALL || t === TL.BLDG || t === TL.WATER) this.solid[i] = 2;
    }
    for (const p of this.props) {
      if (p.solid)
        for (let j = 0; j < (p.h || 1); j++)
          for (let i = 0; i < (p.w || 1); i++) {
            const k = this.idx(p.tx + i, p.ty + j);
            this.solid[k] = Math.max(this.solid[k], p.solid);
          }
      if (p.hide) this.hide[this.idx(p.tx, p.ty)] = p.hide;
    }
    this.genStreetFurniture();
    this.assignBuildings();
    this.exitDist = this.bfs(this.exits.map((e) => [e.x, e.y]));
    this.pedTiles = [];
    for (let y = 0; y < this.H; y++)
      for (let x = 0; x < this.W; x++) {
        const t = this.tile(x, y);
        if (
          this.walk(x, y) &&
          !this.hide[this.idx(x, y)] &&
          (t === TL.SIDE ||
            t === TL.PLAZA ||
            t === TL.PATH ||
            t === TL.ALLEY ||
            t === TL.PIER ||
            t === TL.LOT ||
            t === TL.GRASS)
        )
          this.pedTiles.push([x, y]);
      }
    this.sideTiles = this.pedTiles.filter(
      ([x, y]) => this.tile(x, y) === TL.SIDE || this.tile(x, y) === TL.PLAZA,
    );
  }

  addProp(p) {
    this.props.push(p);
    if (p.tall) this.tall.push(p);
    return p;
  }

  genBlock(i, j, type) {
    const r = this.r;
    const x0 = 1 + i * (BS + RW),
      y0 = 1 + j * (BS + RW);
    const ix = x0 + 1,
      iy = y0 + 1;
    this.fill(x0, y0, BS, BS, TL.SIDE);
    const P = (t, x, y, o = {}) =>
      this.addProp(Object.assign({ t, tx: x, ty: y, x: (x + 0.5) * T, y: (y + 0.5) * T }, o));
    if (type === "bldg") {
      const row = (ry) => {
        let x = 0;
        while (x < 9) {
          const rem = 9 - x;
          if (x > 0 && rem >= 3 && r() < 0.2) {
            this.fill(ix + x, ry, 1, 4, TL.ALLEY);
            x++;
            continue;
          }
          let w = Math.min(rem, 2 + Math.floor(r() * 3));
          if (rem - w === 1) w = w < 4 ? w + 1 : w - 1;
          this.addBuilding(ix + x, ry, w, 4);
          x += w;
        }
      };
      row(iy);
      this.fill(ix, iy + 4, 9, 1, TL.ALLEY);
      row(iy + 5);
      // alley props
      for (let x = 0; x < 9; x++) {
        const rr = r();
        if (rr < 0.22) P("box", ix + x, iy + 4, { hide: 1, rot: r() * 0.4 - 0.2, size: 0.8 + r() * 0.3 });
        else if (rr < 0.36) P("dumpster", ix + x, iy + 4, { color: pick(["#3f7a52", "#2f5f8a", "#6b5a3a"]) });
        else if (rr < 0.44) P("bin", ix + x, iy + 4, {});
      }
    } else if (type === "park" || type === "plaza" || type === "market" || type === "fishmarket") {
      const isPark = type === "park";
      this.fill(ix, iy, 9, 9, isPark ? TL.GRASS : TL.PLAZA);
      if (isPark) {
        this.fill(ix, iy + 4, 9, 1, TL.PATH);
        this.fill(ix + 4, iy, 1, 9, TL.PATH);
      }
      const cxp = (ix + 4.5) * T,
        cyp = (iy + 4.5) * T;
      const pond = isPark && r() < 0.5;
      if (pond) {
        // pond in a quadrant
        const qx = ix + (r() < 0.5 ? 1 : 6),
          qy = iy + (r() < 0.5 ? 1 : 6);
        this.fill(qx, qy, 2, 2, TL.WATER);
        this.fill(ix + 3, iy + 3, 3, 3, TL.PATH);
        P("flowerbed", ix + 4, iy + 4, { solid: 1 });
      } else {
        if (isPark) this.fill(ix + 3, iy + 3, 3, 3, TL.PATH);
        P("fountain", ix + 4, iy + 4, { solid: 1 });
        this.fountains.push({ x: cxp, y: cyp });
        this.circles.push({ x: cxp, y: cyp, r: 34 });
      }
      this.pigeonSpots.push({ x: cxp + (r() - 0.5) * 3 * T, y: cyp + T * 2 });
      if (isPark) {
        for (let k = 0; k < 40; k++) {
          const x = ix + Math.floor(r() * 9),
            y = iy + Math.floor(r() * 9);
          const t = this.tile(x, y);
          if (t !== TL.GRASS) continue;
          if (this.props.some((p) => p.tx === x && p.ty === y)) continue;
          const rr = r();
          if (rr < 0.4) P("tree", x, y, { tall: true, solid: 2, size: 0.85 + r() * 0.35, hue: r() });
          else if (rr < 0.75) P("bush", x, y, { hide: 2, size: 0.8 + r() * 0.3 });
          else if (rr < 0.85) P("flowers", x, y, {});
        }
        for (const [x, y] of [
          [ix + 2, iy + 3],
          [ix + 6, iy + 5],
          [ix + 3, iy + 6],
        ])
          if (this.tile(x, y) === TL.GRASS && !this.props.some((p) => p.tx === x && p.ty === y))
            P("bench", x, y, { solid: 1 });
      } else {
        // plaza style
        for (const [x, y] of [
          [ix, iy],
          [ix + 8, iy],
          [ix, iy + 8],
          [ix + 8, iy + 8],
        ])
          P("planter", x, y, { hide: 2, size: 1 });
        if (type === "plaza") {
          for (const [x, y] of [
            [ix + 2, iy + 2],
            [ix + 6, iy + 2],
            [ix + 2, iy + 6],
            [ix + 6, iy + 6],
          ])
            P("bench", x, y, { solid: 1 });
          for (const [x, y] of [
            [ix + 4, iy + 1],
            [ix + 4, iy + 7],
            [ix + 1, iy + 4],
            [ix + 7, iy + 4],
          ])
            P("tree", x, y, { tall: true, solid: 2, size: 0.8, hue: r() });
        } else {
          const kind = type === "fishmarket" ? "fishstall" : "stall";
          for (const [x, y] of [
            [ix + 1, iy + 1],
            [ix + 5, iy + 1],
            [ix + 1, iy + 7],
            [ix + 5, iy + 7],
          ]) {
            const st = P(kind, x, y, {
              w: 3,
              h: 1,
              solid: 1,
              color: pick(["#e94e4e", "#3b8fd9", "#f2a93b", "#4fb06d", "#c05fd0"]),
              goods: Math.floor(r() * 4),
            });
            st.x = (x + 1.5) * T;
            st.y = (y + 0.5) * T;
            this.stalls.push(st);
          }
          P("crate", ix + 4, iy + 1, { hide: 1 });
          P("crate", ix + 4, iy + 7, { hide: 1 });
        }
      }
    } else if (type === "lot") {
      this.fill(ix, iy, 9, 9, TL.LOT);
      for (const yy of [iy, iy + 7])
        for (let x = 0; x < 9; x++) {
          if (r() < 0.75) {
            const c = P("parked", ix + x, yy, {
              h: 2,
              solid: 1,
              color: pick(["#d94b4b", "#3e7bd6", "#f2c14e", "#e8e8e8", "#5aa06a", "#8a5ad6", "#333a44"]),
              flip: yy !== iy,
            });
            c.y = (yy + 1) * T;
          }
        }
      P("booth", ix + 4, iy + 4, { solid: 1 });
      P("box", ix + 1, iy + 4, { hide: 1, size: 0.9 });
      P("bush", ix + 7, iy + 4, { hide: 2, size: 0.9 });
    } else if (type === "pier") {
      this.fill(x0, y0, BS, BS, TL.WATER);
      this.fill(x0, y0, BS, 1, TL.SIDE);
      this.fill(x0, y0 + 1, BS, 3, TL.PIER);
      for (const fx of [ix + 1, ix + 4, ix + 7]) this.fill(fx, iy + 3, 1, 6, TL.PIER);
      for (let k = 0; k < 6; k++) {
        const x = ix + Math.floor(r() * 9),
          y = iy + Math.floor(r() * 2);
        if (!this.props.some((p) => p.tx === x && p.ty === y))
          P(r() < 0.6 ? "crate" : "box", x, y, { hide: 1, size: 0.9 });
      }
      for (const fx of [ix + 1, ix + 4, ix + 7]) P("bollard", fx, iy + 8, {});
      this.pigeonSpots.push({ x: (ix + 4.5) * T, y: (iy + 1) * T });
    }
  }

  addBuilding(x, y, w, h) {
    const r = this.r;
    const b = {
      x,
      y,
      w,
      h,
      color: pick(BLDG_COLORS),
      roof: pick(ROOF_COLORS),
      kind: "home",
      seed: Math.floor(r() * 1e9),
      alarm: 0,
    };
    this.fill(x, y, w, h, TL.BLDG);
    b.door = { tx: x + Math.floor(w / 2), ty: y + h };
    this.buildings.push(b);
  }

  assignBuildings() {
    const r = this.r,
      th = this.theme;
    const bs = this.buildings.filter((b) => this.walk(b.door.tx, b.door.ty));
    shuffle(bs, r);
    const names = shuffle(SHOP_NAMES.slice(), r);
    let ni = 0;
    for (const b of bs) {
      const roll = r();
      if (th.towers && roll < th.towers && b.w >= 3) b.kind = "tower";
      else if (roll < (th.homes || 0)) b.kind = "home";
      else {
        b.kind = "shop";
        b.sign = names[ni++ % names.length];
      }
    }
    // guarantee enough shops
    const shops = bs.filter((b) => b.kind === "shop");
    for (const b of bs) {
      if (shops.length >= 6) break;
      if (b.kind !== "shop") {
        b.kind = "shop";
        b.sign = names[ni++ % names.length];
        shops.push(b);
      }
    }
    if (this.themeName === "harbor" || this.themeName === "patrol") {
      const b = shops.find((s) => s.w >= 2);
      if (b) {
        b.kind = "fish";
        b.sign = "FISH";
      }
    }
    if (this.themeName === "downtown" || this.themeName === "heist") {
      const b = bs.find((s) => s.w >= 3 && s.kind !== "jewel");
      if (b) {
        b.kind = "bank";
        b.sign = "BANK";
      }
    }
    if (th.jewel) {
      // jewel store: pick a building near the map center
      const cx = this.W / 2,
        cy = this.H / 2;
      const cand = bs
        .filter((b) => b.kind !== "bank" && b.w >= 3)
        .sort((a, b) => dist2(a.x, a.y, cx, cy) - dist2(b.x, b.y, cx, cy));
      const jb = cand[0] || bs[0];
      jb.kind = "jewel";
      jb.sign = "GEMS";
      this.jewel = jb;
    }
    this.shops = this.buildings.filter(
      (b) =>
        (b.kind === "shop" || b.kind === "fish" || b.kind === "bank" || b.kind === "jewel") &&
        this.walk(b.door.tx, b.door.ty),
    );
    // window rects (for night lighting)
    for (const b of this.buildings) {
      const fy = (b.y + b.h) * T;
      for (let k = 0; k < b.w; k++)
        if (!(b.x + k === b.door.tx))
          this.windows.push({ x: (b.x + k + 0.5) * T, y: fy - 34, lit: this.r() < 0.6 });
    }
  }

  genStreetFurniture() {
    const r = this.r;
    for (let y = 0; y < this.H; y++)
      for (let x = 0; x < this.W; x++) {
        if (this.tile(x, y) !== TL.SIDE) continue;
        // adjacent to road?
        let rd = null;
        for (const [dx, dy] of [
          [1, 0],
          [-1, 0],
          [0, 1],
          [0, -1],
        ]) {
          const t = this.tile(x + dx, y + dy);
          if (t === TL.ROAD || t === TL.CROSS) {
            rd = [dx, dy];
            break;
          }
        }
        if (!rd) continue;
        const along = rd[0] !== 0 ? y : x;
        const px = (x + 0.5) * T + rd[0] * 17,
          py = (y + 0.5) * T + rd[1] * 17;
        if (along % 5 === 2 && this.tile(x + rd[0], y + rd[1]) === TL.ROAD) {
          const l = this.addProp({ t: "lamp", tx: x, ty: y, x: px, y: py, tall: true, side: rd });
          this.lamps.push(l);
        } else if (r() < 0.12 && this.tile(x + rd[0], y + rd[1]) === TL.ROAD) {
          const k = pick(["bin", "hydrant", "mailbox", "bin", "tree"]);
          if (k === "tree") {
            this.addProp({
              t: "tree",
              tx: x,
              ty: y,
              x: px,
              y: py,
              tall: true,
              size: 0.62,
              hue: r(),
              small: true,
            });
            this.circles.push({ x: px, y: py, r: 6 });
          } else {
            this.addProp({ t: k, tx: x, ty: y, x: px, y: py });
            this.circles.push({ x: px, y: py, r: 7 });
          }
        }
      }
    // traffic lights at intersection corners
    for (const is of this.isects) {
      const { cx, cy } = is;
      for (const [x, y, ax] of [
        [cx - 1, cy - 1, "h"],
        [cx + 2, cy + 2, "h"],
        [cx + 2, cy - 1, "v"],
        [cx - 1, cy + 2, "v"],
      ]) {
        const px = (x + 0.5) * T + (x < cx ? 14 : -14),
          py = (y + 0.5) * T + (y < cy ? 14 : -14);
        this.addProp({ t: "tlight", tx: x, ty: y, x: px, y: py, tall: true, axis: ax, is });
      }
    }
  }

  bfs(sources, maxD = 32000) {
    const W = this.W,
      H = this.H,
      d = new Int16Array(W * H).fill(32000);
    const q = new Int32Array(W * H);
    let qh = 0,
      qt = 0;
    for (const [x, y] of sources) {
      if (!this.inb(x, y)) continue;
      const k = y * W + x;
      if (d[k] === 0) continue;
      d[k] = 0;
      q[qt++] = k;
    }
    while (qh < qt) {
      const k = q[qh++],
        x = k % W,
        y = (k / W) | 0,
        nd = d[k] + 1;
      if (nd > maxD) continue;
      if (x > 0) {
        const n = k - 1;
        if (this.solid[n] === 0 && d[n] > nd) {
          d[n] = nd;
          q[qt++] = n;
        }
      }
      if (x < W - 1) {
        const n = k + 1;
        if (this.solid[n] === 0 && d[n] > nd) {
          d[n] = nd;
          q[qt++] = n;
        }
      }
      if (y > 0) {
        const n = k - W;
        if (this.solid[n] === 0 && d[n] > nd) {
          d[n] = nd;
          q[qt++] = n;
        }
      }
      if (y < H - 1) {
        const n = k + W;
        if (this.solid[n] === 0 && d[n] > nd) {
          d[n] = nd;
          q[qt++] = n;
        }
      }
    }
    return d;
  }

  cost(profile, x, y) {
    const k = this.idx(x, y),
      t = this.t[k];
    let c;
    switch (t) {
      case TL.SIDE:
      case TL.PLAZA:
      case TL.PATH:
      case TL.PIER:
        c = 1;
        break;
      case TL.CROSS:
        c = 1;
        break;
      case TL.ALLEY:
        c = profile === "flee" ? 1 : 1.5;
        break;
      case TL.LOT:
        c = 1.4;
        break;
      case TL.GRASS:
        c = profile === "scooter" ? 6 : 1.8;
        break;
      case TL.ROAD:
        c = profile === "lawful" ? 60 : profile === "scooter" ? 40 : profile === "jay" ? 0.6 : 1.1;
        break;
      case TL.ISECT:
        c = profile === "lawful" ? 60 : profile === "scooter" ? 40 : 2;
        break;
      default:
        c = 2;
    }
    if (this.hide[k]) c += profile === "flee" ? 0.5 : 3;
    return c;
  }

  astar(sx, sy, gx, gy, profile = "lawful", maxIter = 6000) {
    if (!this.walk(gx, gy) || !this.inb(sx, sy)) return null;
    const W = this.W,
      n = W * this.H;
    const g = new Float32Array(n).fill(1e9),
      from = new Int32Array(n).fill(-1),
      closed = new Uint8Array(n);
    const heap = []; // [f, k]
    const push = (f, k) => {
      heap.push([f, k]);
      let i = heap.length - 1;
      while (i > 0) {
        const p = (i - 1) >> 1;
        if (heap[p][0] <= heap[i][0]) break;
        [heap[p], heap[i]] = [heap[i], heap[p]];
        i = p;
      }
    };
    const pop = () => {
      const top = heap[0],
        last = heap.pop();
      if (heap.length) {
        heap[0] = last;
        let i = 0;
        for (;;) {
          const l = 2 * i + 1,
            rr = l + 1;
          let m = i;
          if (l < heap.length && heap[l][0] < heap[m][0]) m = l;
          if (rr < heap.length && heap[rr][0] < heap[m][0]) m = rr;
          if (m === i) break;
          [heap[m], heap[i]] = [heap[i], heap[m]];
          i = m;
        }
      }
      return top;
    };
    const hfn = (x, y) => {
      const dx = Math.abs(x - gx),
        dy = Math.abs(y - gy);
      return dx + dy + (1.414 - 2) * Math.min(dx, dy);
    };
    const s = sy * W + sx,
      goal = gy * W + gx;
    g[s] = 0;
    push(hfn(sx, sy), s);
    let it = 0;
    while (heap.length && it++ < maxIter) {
      const [, k] = pop();
      if (k === goal) break;
      if (closed[k]) continue;
      closed[k] = 1;
      const x = k % W,
        y = (k / W) | 0;
      for (let dy = -1; dy <= 1; dy++)
        for (let dx = -1; dx <= 1; dx++) {
          if (!dx && !dy) continue;
          const nx = x + dx,
            ny = y + dy;
          if (!this.walk(nx, ny)) continue;
          if (dx && dy && (!this.walk(x + dx, y) || !this.walk(x, y + dy))) continue;
          const nk = ny * W + nx;
          if (closed[nk]) continue;
          const ng = g[k] + this.cost(profile, nx, ny) * (dx && dy ? 1.414 : 1);
          if (ng < g[nk]) {
            g[nk] = ng;
            from[nk] = k;
            push(ng + hfn(nx, ny), nk);
          }
        }
    }
    if (from[goal] === -1 && goal !== s) return null;
    const path = [];
    let k = goal;
    while (k !== -1 && k !== s) {
      path.push([k % W, (k / W) | 0]);
      k = from[k];
    }
    path.reverse();
    return path;
  }

  los(ax, ay, bx, by) {
    const d = Math.hypot(bx - ax, by - ay),
      n = Math.ceil(d / 14);
    for (let i = 1; i < n; i++) {
      const t = this.tileAt(ax + ((bx - ax) * i) / n, ay + ((by - ay) * i) / n);
      if (t === TL.BLDG || t === TL.WALL) return false;
    }
    return true;
  }

  randomPedTile(nearX, nearY, minD, maxD, filter) {
    for (let k = 0; k < 80; k++) {
      const [x, y] = pick(this.pedTiles);
      if (nearX !== undefined) {
        const d = Math.hypot((x + 0.5) * T - nearX, (y + 0.5) * T - nearY);
        if (d < minD || d > maxD) continue;
      }
      if (filter && !filter(x, y)) continue;
      return [x, y];
    }
    return pick(this.pedTiles);
  }

  // push a circle out of solid tiles; ignoreLow lets pounces fly over benches etc.
  collide(e, ignoreLow) {
    const r = e.r;
    const x0 = Math.floor((e.x - r) / T),
      x1 = Math.floor((e.x + r) / T),
      y0 = Math.floor((e.y - r) / T),
      y1 = Math.floor((e.y + r) / T);
    let hit = false;
    for (let ty = y0; ty <= y1; ty++)
      for (let tx = x0; tx <= x1; tx++) {
        const s = this.inb(tx, ty) ? this.solid[ty * this.W + tx] : 2;
        if (!s || (ignoreLow && s === 1)) continue;
        const cx = clamp(e.x, tx * T, tx * T + T),
          cy = clamp(e.y, ty * T, ty * T + T);
        let dx = e.x - cx,
          dy = e.y - cy;
        const d2 = dx * dx + dy * dy;
        if (d2 < r * r) {
          hit = true;
          if (d2 < 0.0001) {
            // center inside: push out along shortest axis
            const l = e.x - tx * T,
              rr = tx * T + T - e.x,
              u = e.y - ty * T,
              b = ty * T + T - e.y;
            const m = Math.min(l, rr, u, b);
            if (m === l) e.x = tx * T - r;
            else if (m === rr) e.x = tx * T + T + r;
            else if (m === u) e.y = ty * T - r;
            else e.y = ty * T + T + r;
          } else {
            const d = Math.sqrt(d2),
              p = (r - d) / d;
            e.x += dx * p;
            e.y += dy * p;
          }
        }
      }
    if (!ignoreLow)
      for (const c of this.circles) {
        const dx = e.x - c.x,
          dy = e.y - c.y,
          rr = r + c.r,
          d2 = dx * dx + dy * dy;
        if (d2 < rr * rr && d2 > 0.0001) {
          const d = Math.sqrt(d2),
            p = (rr - d) / d;
          e.x += dx * p;
          e.y += dy * p;
          hit = true;
        }
      }
    return hit;
  }
}
