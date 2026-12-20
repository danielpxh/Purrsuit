// Runs pieces of the HTML build's own source under Node to produce reference data for the Rust tests:
// save codes from encodeSave(), and the seeded city layout (tiles, buildings) of every shift.
// Usage: node tools/js_reference.mjs <path to purrsuit/src> <out dir>
import fs from 'node:fs';
import vm from 'node:vm';
import path from 'node:path';
const [src, out] = process.argv.slice(2);
const read = f => fs.readFileSync(path.join(src, f), 'utf8');
const game = read('06_game.js'), ui = read('07_ui.js');
const grab = (text, start) => { const i = text.indexOf(start); let d = 0, j = text.indexOf('{', i); for (; j < text.length; j++) { if (text[j] === '{') d++; else if (text[j] === '}' && --d === 0) break; } return text.slice(i, j + 1); };
const code = [read('01_core.js'), read('02_world.js'),
  game.slice(game.indexOf('const SHIFTS'), game.indexOf('class Game')),
  grab(ui, 'function encodeSave'), grab(ui, 'function decodeSave'),
  'globalThis.__x = { World, SHIFTS, PATROL, defaultSave, encodeSave, decodeSave, TL };'].join('\n');
const ctx = { Math, JSON, console, btoa, atob, unescape, escape, encodeURIComponent, decodeURIComponent, performance, window: {}, navigator: {}, addEventListener() {} };
vm.createContext(ctx); vm.runInContext(code, ctx);
const X = ctx.__x;
fs.writeFileSync(path.join(out, 'js_default_code.txt'), X.encodeSave(X.defaultSave()) + '\n');
const prog = Object.assign(X.defaultSave(), { unlocked: 3, stars: [3, 2, 0, 0, 0], best: [2450, 3100, 0, 0, 0], fish: 87, patrolBest: 0, look: 'ginger', seenCrimes: { litter: 1, jay: 1, tagger: 1 } });
prog.upg.speed = 2; prog.upg.luck = 1;
fs.writeFileSync(path.join(out, 'js_progress_code.txt'), X.encodeSave(prog) + '\n');
const layouts = {};
for (const [i, s] of [...X.SHIFTS.entries()]) {
  const w = new X.World(s.theme, s.seed);
  layouts[i] = { theme: s.theme, seed: s.seed, W: w.W, H: w.H, tiles: Array.from(w.t).join(','), blocks: w.blockTypes,
    buildings: w.buildings.map(b => [b.x, b.y, b.w, b.h]), pigeonSpots: w.pigeonSpots.length };
}
fs.writeFileSync(path.join(out, 'js_layouts.json'), JSON.stringify(layouts));
console.log('wrote reference data for', Object.keys(layouts).length, 'shifts');
