#!/usr/bin/env python3
"""Builds MANIFEST.json and MANIFEST.md: every asset, sprite, sound, data table and
save field of the HTML build, where it lives in the Rust port, and SHA-256 hashes of
the files on both sides. Re-run after changing either build:

    python3 tools/manifest.py

It fails (exit 1) if any item of the HTML build has no Rust counterpart.
"""
import hashlib, json, os, re, sys, datetime

RS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
JS = os.path.join(os.path.dirname(RS), "purrsuit")


def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        h.update(f.read())
    return h.hexdigest()


def files(root, skip=()):
    out = []
    for d, dirs, fs in os.walk(root):
        dirs[:] = sorted(x for x in dirs if x not in skip and not x.startswith("."))
        for f in sorted(fs):
            p = os.path.join(d, f)
            out.append({"path": os.path.relpath(p, os.path.dirname(RS)), "bytes": os.path.getsize(p), "sha256": sha(p)})
    return out


rust_src = {}
for d in ("src", "examples", "tests", "tools"):
    for f in sorted(os.listdir(os.path.join(RS, d))):
        if f.endswith(".rs"):
            rust_src[f"{d}/{f}"] = open(os.path.join(RS, d, f)).read()


def find_rs(symbol, arm_only=False):
    """file:line of a Rust definition (fn, const, static, struct, mod, or match arm)."""
    if arm_only:
        for i, line in enumerate(rust_src["src/audio.rs"].splitlines(), 1):
            if re.search(rf'^\s*"{re.escape(symbol)}"\s*=>', line):
                return f"src/audio.rs:{i}"
        return None
    pats = [
        rf"^\s*(pub )?fn {re.escape(symbol)}\b",
        rf"^\s*(pub )?(const|static) {re.escape(symbol)}\b",
        rf"^\s*(pub )?(struct|enum|mod) {re.escape(symbol)}\b",
        rf'^\s*"{re.escape(symbol)}"\s*(\|[^=]*)?=>',
        rf'^\s*\("{re.escape(symbol)}",',
    ]
    for name, src in rust_src.items():
        for i, line in enumerate(src.splitlines(), 1):
            for p in pats:
                if re.search(p, line):
                    return f"{name}:{i}"
    return None


js = {f: open(os.path.join(JS, "src", f)).read() for f in sorted(os.listdir(os.path.join(JS, "src"))) if f.endswith((".js", ".html"))}


def js_loc(pattern):
    for name, src in js.items():
        for i, line in enumerate(src.splitlines(), 1):
            if re.search(pattern, line):
                return f"purrsuit/src/{name}:{i}"
    return None


items = []


def add(kind, name, js_pattern, rs_symbol, note=""):
    items.append({
        "kind": kind,
        "name": name,
        "html": js_loc(js_pattern),
        "rust": (find_rs(rs_symbol, arm_only=kind == "sound" and name != "meow") if rs_symbol else None),
        "rust_symbol": rs_symbol,
        "note": note,
    })


# --- sprites: every canvas draw routine in 03_art.js
SPRITES = {
    "renderWorldCache": ("render_world_cache", "static city layer: tiles, building shadows, low props"),
    "drawTile": ("draw_tile", "13 tile types incl. water, pier, crossings"),
    "drawBuilding": ("draw_building", "houses, shops, bank, jewel store, awnings, signs, windows"),
    "drawShopGoods": ("draw_shop_goods", "per-shop window displays"),
    "drawShopIcon": ("draw_shop_icon", "big picture of each shop's goods on its roof board"),
    "drawAwning": ("draw_awning", "shop awnings: stripe, solid, canopy, rainbow"),
    "sign": ("sign", "shop name boards"),
    "drawFish": ("draw_fish", "fish pickup, fish stall goods, fish-treat icon"),
    "drawPropShadow": ("draw_prop_shadow", ""),
    "drawProp": ("draw_prop", "low props: benches, bins, hydrants, crates, boxes, bushes, planters, fountains"),
    "drawTallProp": ("draw_tall_prop", "trees, lamps (lit at night), traffic lights, stalls, signs"),
    "drawCarBody": ("draw_car_body", "car, taxi, van, bus; headlights at night; brake lights"),
    "makeLook": ("make_look", "random citizen looks per role"),
    "drawHat": ("draw_hat", "caps, beanies, rain hat, beret, Magpie hat"),
    "drawHair": ("draw_hair", "8 hair styles"),
    "torsoFill": ("torso_fill", "hoodie, coat, stripes"),
    "drawHuman": ("draw_human", "people: front, back, side; carry items; scooter; booked/cuffed"),
    "drawCat": ("draw_cat", "Officer Whiskers: 4 facings, walk cycle, pounce, sneak, dizzy, zoomies"),
    "drawCatEars": ("draw_cat_ears", ""),
    "drawCatCap": ("draw_cat_cap", "police cap with badge"),
    "drawHiddenCat": ("draw_hidden_cat", "cat hiding in box or bush"),
    "drawPigeon": ("draw_pigeon", "idle, pecking, flying"),
    "drawLitter": ("draw_litter", "wrappers, cans, cups"),
    "drawPortrait": ("draw_human", "briefing portraits: drawn with draw_human from src/ui.rs (Ui::draw_brief)"),
    "setCatLook": ("cat_look", "coat colours"),
}
for js_name, (rs, note) in SPRITES.items():
    add("sprite", js_name, rf"function {js_name}\b", rs, note)
add("sprite", "drawHUD (all HUD widgets)", r"drawHUD\(g\)", "draw_hud", "timer, trust bar, quota paws, boss panel, clock-out pill, score/combo, minimap, ability buttons, toasts, tips, arrows, banner")
add("sprite", "drawQTE", r"drawQTE\(", "draw_qte", "struggle meter")
add("sprite", "drawMinimap / renderMinimap", r"renderMinimap\(\)", "render_minimap", "")
add("sprite", "drawLighting", r"drawLighting\(ox", "render_lighting", "night darkness with light holes plus additive lamp glows")
add("sprite", "drawDecals", r"drawDecals\(g, inView\)", "draw_decals", "graffiti, reports, pickups, marbles")
add("sprite", "drawOverheads", r"drawOverheads\(", "draw_overheads", "awareness rings, ! marks, speech bubbles")
add("sprite", "drawCatFull", r"drawCatFull\(g\)", "draw_cat_full", "trail, cooldown ring, stamina pie, dizzy stars")
add("sprite", "FX particles", r"^class FX", "Fx", "dust, sparks, puffs, smoke, sweat, hearts, stars, confetti, feathers, spray, rings, paper, coins, floating text")
add("sprite", "title badge + cat (UI.animTitle)", r"animTitle\(dt\)", "draw_title", "")
add("sprite", "svgStar / svgFish (menu icons)", r"svgStar", "draw_fish", "menu icons: stars drawn with Canvas::star5, fish with draw_fish")

# --- sounds: every Sound.play() name and the meow voice, plus music moods
play_block = js["01_core.js"][js["01_core.js"].index("play(name, x, y)"):]
play_block = play_block[: play_block.index("\n  },")]
sfx = re.findall(r"case '([a-z]+)'", play_block)
for s in sfx:
    add("sound", s, rf"case '{s}'", s, "synthesised (Web Audio in HTML, software mixer in Rust)")
add("sound", "meow", r"meow\(", "meow", "pitched cat voice, spatialised")
for mood in ("day", "night", "boss", "menu"):
    add("music", mood, rf"{mood}", "Mood", f"sequenced in the audio thread (Mood::{mood.capitalize()})")

# --- fonts
for f in ("LilitaOne-Regular.ttf", "Nunito-Bold.ttf", "Nunito-ExtraBold.ttf"):
    items.append({"kind": "font", "name": f, "html": "purrsuit/src/00_head.html (Google Fonts link)", "rust": f"assets/fonts/{f} (embedded with include_bytes! in src/canvas.rs)", "rust_symbol": None, "note": "SIL Open Font License, see assets/fonts/OFL-*.txt"})

# --- data tables
TABLES = {
    "SHIFTS": "SHIFTS", "PATROL": "PATROL", "UPGRADES": "UPGRADES", "CRIMES": "CRIMES", "THEMES": "theme",
    "SHOP_NAMES": "SHOP_NAMES", "SHOP_GOODS": "shop_goods", "SHOP_LOOKS": "shop_look", "BLDG_COLORS": "BLDG_COLORS", "ROOF_COLORS": "ROOF_COLORS",
    "SKINS": "SKINS", "HAIRS": "HAIRS", "SHIRTS": "SHIRTS", "PANTS": "PANTS", "CAT_LOOKS": "CAT_LOOKS", "CAT": "cat_look",
    "BUBBLE_SAYS": "says", "THEME_COLS": "theme_cols", "TL": "tl", "T": "T", "FH": "FH", "NBX": "NBX", "INK": "INK",
    "SAVE_KEY": "SAVE_KEY",
}
for j, r in TABLES.items():
    add("data", j, rf"^const {j}\b", r, "")
add("data", "mulberry32 (seeded city generator)", r"function mulberry32", "Mulberry32", "tests/parity.rs checks all 5 shift cities tile-for-tile")
add("data", "world generator (World class)", r"class World", "World", "")

# --- save format
SAVE_FIELDS = ["unlocked", "stars", "best", "fish", "upg", "patrolBest", "sound", "music", "shake", "seenCrimes", "look"]
for k in SAVE_FIELDS:
    items.append({"kind": "save-field", "name": k, "html": js_loc(r"function defaultSave"), "rust": find_rs("Save"), "rust_symbol": "Save", "note": "same JSON key, same order; unknown keys are kept"})
add("save", "encodeSave (PURR1: code)", r"function encodeSave", "encode_save", "byte-identical to the HTML build (tests in src/save.rs)")
add("save", "decodeSave", r"function decodeSave", "decode_save", "accepts codes from the HTML build")
add("save", "localStorage purrsuit-save-v1", r"SAVE_KEY", "save_path", "desktop: <SDL pref path>/purrsuit-save-v1.json, same JSON")

missing = [i for i in items if i["rust"] is None]
for i in items:
    i["status"] = "ported" if i["rust"] else "MISSING"

manifest = {
    "generated": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "summary": {
        "html_binary_assets": "none: the HTML build has no image or audio files; every sprite is canvas code and every sound is synthesised",
        "items": len(items),
        "ported": len(items) - len(missing),
        "missing": [m["name"] for m in missing],
    },
    "items": items,
    "files": {
        "html_build": files(JS),
        "rust_port": files(RS, skip=("target",)),
    },
}
json.dump(manifest, open(os.path.join(RS, "MANIFEST.json"), "w"), indent=1)

# markdown view
md = ["# Purrsuit asset and data manifest", "",
      f"Generated {manifest['generated']} by `tools/manifest.py`. {len(items) - len(missing)} of {len(items)} items have a Rust counterpart.", "",
      "The HTML build ships no image or sound files: every sprite is drawn with canvas code and every sound is synthesised. "
      "So the inventory below lists code-defined assets (draw routines, sound recipes, music, data tables, fonts and the save format) "
      "with where each lives in both builds. File hashes for both builds are at the end and in MANIFEST.json.", ""]
for kind in ("sprite", "sound", "music", "font", "data", "save", "save-field"):
    rows = [i for i in items if i["kind"] == kind]
    md += [f"## {kind.capitalize()}s ({len(rows)})", "", "| Item | HTML build | Rust port | Notes |", "|---|---|---|---|"]
    for i in rows:
        md.append(f"| {i['name']} | {i['html'] or '-'} | {i['rust'] or '**MISSING**'} | {i['note']} |")
    md.append("")
for side in ("html_build", "rust_port"):
    md += [f"## File hashes: {side.replace('_', ' ')}", "", "| File | Bytes | SHA-256 |", "|---|---:|---|"]
    for f in manifest["files"][side]:
        md.append(f"| {f['path']} | {f['bytes']} | `{f['sha256']}` |")
    md.append("")
open(os.path.join(RS, "MANIFEST.md"), "w").write("\n".join(md))
print(f"{len(items)} items, {len(missing)} missing; {len(manifest['files']['html_build'])} + {len(manifest['files']['rust_port'])} files hashed")
if missing:
    print("missing:", ", ".join(m["name"] for m in missing))
    sys.exit(1)
