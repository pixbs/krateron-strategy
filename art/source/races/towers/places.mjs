// node places.mjs [eye-pillars ...]   without a name all six. Where a squad of three stands on a tower tile, by the rules of crates/planet/tests/units.rs: no figure in or under anything at any moment of the loop, every head seen from right above and from 62 degrees.
// Prints for tower and high tower: right, away, degrees, as in units.rs. Writes places.json.
import fs from "node:fs"; import { fileURLToPath } from "node:url"; import { Capital } from "./page/draw.js";
const at = p => fileURLToPath(new URL(p, import.meta.url)), all = JSON.parse(fs.readFileSync(at("page/towers.json"))), PX = .375, PZ = .45928, STEP = .2, N = 121, POSES = 24, AP = 9.77, rad = Math.PI / 180;
const pts = [...new Set(fs.readFileSync(at("../../../../crates/planet/shapes/squads.txt"), "utf8").trim().split(/\r?\n/).filter(l => l.split(" ")[2].includes("3")).flatMap(l => l.split(" ").slice(3).map(w => w.split(",").slice(0, 3).join())))].map(w => w.split(",").map(Number)).map(([f, l, u]) => [f * PX, l * PX, u * PZ]).filter(p => p[2] >= .3);
const seen = (r, a) => [r * Math.cos(30 * rad) - a * .5, r * .5 + a * Math.cos(30 * rad)], ahead = (f, l) => [Math.cos(30 * rad) * f + .5 * l, Math.cos(30 * rad) * l - .5 * f];
function swept(id) {
  const d = all[id], m = new Capital(d), H = new Float32Array(N * N);
  for (let c = 0; c < POSES; c++) { m.pose(c / POSES); const v = m.v; for (let i = 0; i < d.t.length; i += 3) { if (c && !d.part[i / 3]) continue; const q = [0, 1, 2].map(j => d.t[i + j] * 3), z = Math.max(...q.map(k => v[k + 2])); if (z < .3) continue;
    const X = q.map(k => v[k] / STEP + N / 2), Y = q.map(k => v[k + 1] / STEP + N / 2), Z = q.map(k => v[k + 2]), n = Math.ceil(Math.max(Math.hypot(X[1] - X[0], Y[1] - Y[0]), Math.hypot(X[2] - X[0], Y[2] - Y[0]), Math.hypot(X[2] - X[1], Y[2] - Y[1]), .5) * 1.5);
    for (let a = 0; a <= n; a++) for (let b = 0; a + b <= n; b++) { const s = a / n, t = b / n, x = X[0] + s * (X[1] - X[0]) + t * (X[2] - X[0]) | 0, y = Y[0] + s * (Y[1] - Y[0]) + t * (Y[2] - Y[0]) | 0, h = Z[0] + s * (Z[1] - Z[0]) + t * (Z[2] - Z[0]); if (x >= 0 && y >= 0 && x < N && y < N && h > H[y * N + x]) H[y * N + x] = h; } } }
  return (x, y) => { const i = x / STEP + N / 2 | 0, j = y / STEP + N / 2 | 0; return i < 0 || j < 0 || i >= N || j >= N ? 0 : H[j * N + i]; };
}
const inside = p => Math.min(...[0, 1, 2, 3, 4, 5].map(k => AP - p[0] * Math.cos((30 + 60 * k) * rad) - p[1] * Math.sin((30 + 60 * k) * rad)));
function places(id) {
  const H = swept(id), good = [];
  for (let r = -10; r <= 10; r += .5) for (let a = -10; a <= 10; a += .5) { const c = seen(r, a); if (inside(c) < 1.7) continue;
    let hidden = 0; for (const pitch of [90, 62]) for (let s = 1; s < 80; s++) { const far = s * .25, south = far * Math.cos(pitch * rad); if (H(c[0] + south * .5, c[1] - south * .866) > 8.1 + far * Math.sin(pitch * rad)) hidden = 1; } if (hidden) continue;
    let best = null; for (const deg of [0, 16, -16, 30, -30, 46, -46, -60]) { const C = Math.cos(deg * rad), S = Math.sin(deg * rad); let bad = 0; for (const [f, l, u] of pts) { const e = ahead(f * C - l * S, f * S + l * C); if (H(c[0] + e[0], c[1] + e[1]) > u + .05) bad++; } if (!best || bad < best[1]) best = [deg, bad]; } if (best[1] / pts.length < .002) good.push([r, a, best[0]]); }
  let top = null; const far = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]);
  for (let i = 0; i < good.length; i++) for (let j = i + 1; j < good.length; j++) { const d = far(good[i], good[j]); if (d < 3.6) continue; for (let k = j + 1; k < good.length; k++) { const e = Math.min(d, far(good[i], good[k]), far(good[j], good[k])); if (e < 3.6) continue; const s = Math.min(e, 5.5) * 1.2 - (good[i][1] + good[j][1] + good[k][1]) * .3 - Math.abs(good[i][0] + good[j][0] + good[k][0]) * .1; if (!top || s > top[0]) top = [s, good[i], good[j], good[k]]; } }
  return { free: good.length, three: top?.slice(1) ?? null };
}
{ const ids = process.argv.length > 2 ? process.argv.slice(2) : Object.keys(all).filter(k => !k.endsWith("-high")); const f = at("places.json"), out = fs.existsSync(f) ? JSON.parse(fs.readFileSync(f)) : {}; for (const id of ids.flatMap(k => [k, k + "-high"])) { const p = places(id); out[id] = p.three; console.log(id.padEnd(20), "free", String(p.free).padStart(4), JSON.stringify(p.three)); } fs.writeFileSync(f, JSON.stringify(out)); }
