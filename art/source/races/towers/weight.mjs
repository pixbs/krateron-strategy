// node weight.mjs [eye-pillars ...]   without a name all six. How heavy a tower looks: over eight moments and six sides, its pixels, and its pixels weighed by how far their tone lies from the empty tile behind them (0 the same, 1 black on snow).
// low: the lightest of the 48 views, so that a tower which vanishes from one side is found out. tall: height in pixels.
import { readFileSync } from "node:fs"; import { fileURLToPath } from "node:url"; import { Capital, W, H } from "./page/draw.js";
const all = JSON.parse(readFileSync(fileURLToPath(new URL("page/towers.json", import.meta.url)))), light = h => { const f = i => { const c = parseInt(h.slice(i, i + 2), 16) / 255; return c <= .04045 ? c / 12.92 : ((c + .055) / 1.055) ** 2.4; }; return Math.cbrt(.2126 * f(1) + .7152 * f(3) + .0722 * f(5)); };
const ids = process.argv.length > 2 ? process.argv.slice(2) : Object.keys(all).filter(k => !k.endsWith("-high"));
for (const id of ids) for (const k of [id, id + "-high"]) {
  const d = all[k], m = new Capital(d), L = d.colours.map(light), keep = []; for (let i = 0; i < d.t.length; i += 3) if (Math.max(...[0, 1, 2].map(j => d.v[d.t[i + j] * 3 + 2])) <= .02 && !(d.part?.[i / 3])) keep.push(i / 3);
  const bare = new Capital({ ...d, t: keep.flatMap(i => d.t.slice(i * 3, i * 3 + 3)), m: keep.map(i => d.m[i]), f: keep.map(i => d.f[i]), g: keep.map(i => d.g[i]), c: keep.map(i => d.c[i]), part: undefined, motion: undefined, lines: [], windows: [], red: [] });
  let px = 0, sum = 0, low = 1e9, tall = 0; const n = 48;
  for (let y = 0; y < 6; y++) { const back = bare.draw(30 + 60 * y, 35.264).slice(); for (let c = 0; c < 8; c++) { m.pose(c / 8); const idx = m.draw(30 + 60 * y, 35.264); let w = 0, a = H, b = 0;
    for (let i = 0; i < W * H; i++) { const q = m.tri[i], solid = q >= 0 && Math.max(m.v[d.t[q * 3] * 3 + 2], m.v[d.t[q * 3 + 1] * 3 + 2], m.v[d.t[q * 3 + 2] * 3 + 2]) > .9; if (!solid) continue; px++; const e = Math.max(Math.abs(L[idx[i]] - L[back[i]]), idx[i] >= 12 ? .5 : 0); w += e; a = Math.min(a, i / W | 0); b = Math.max(b, i / W | 0); }
    sum += w; low = Math.min(low, w); tall += b - a + 1; } }
  console.log(k.padEnd(16), "pixels", (px / n).toFixed(0).padStart(4), "  weight", (sum / n).toFixed(0).padStart(4), "  low", low.toFixed(0).padStart(4), "  tall", (tall / n).toFixed(0));
}
