// node pictures.mjs [near above far bare squad turn]   writes look/<name>.png, without a word all six. Needs ImageMagick.
// near: the camera of a match, 3 pixels a unit, 60 degrees above the ground, two moments. above: the same from right above. far: the whole planet of size 6. bare: no snow, on three other grounds. squad: three of rank 3 on the tile. turn: eight moments of the loop.
import fs from "node:fs"; import { execFileSync } from "node:child_process"; import { fileURLToPath } from "node:url"; import * as page from "./page/draw.js";
const at = p => fileURLToPath(new URL(p, import.meta.url)), read = p => fs.readFileSync(at(p), "utf8"), all = JSON.parse(read("page/towers.json")), places = JSON.parse(read("places.json")), rad = Math.PI / 180, hex = d => d.colours.map(q => [1, 3, 5].map(i => parseInt(q.slice(i, i + 2), 16)));
const ACROSS = ["eye-pillars", "blade-platform", "held-mirror", "line-moon", "flow-swirl", "block-walls"], DOWN = ["eye-pillars", "flow-swirl", "block-walls", "blade-platform", "held-mirror", "line-moon"];
const PLANS = { near: [[1.125, 60, .1], [1.125, 60, .6]], above: [[1.125, 88, .1], [1.125, 88, .6]], far: [[.47, 60, .1], [.47, 60, .35], [.47, 60, .6]], bare: [[1, 45, .1, "grass"], [1, 45, .1, "rock"], [1, 45, .1, "sand"]], squad: [[1, 35.264, .1], [1.125, 62, .35]] };      // for each row: size, height of the camera in degrees, moment of the loop, ground
const FIG = read("../../../../crates/planet/shapes/squads.txt").trim().split(/\r?\n/).map(l => l.split(" "));
const GROUND = { grass: ["#4c8a4a", "#24553a"], rock: ["#2a2740", "#17142b"], sand: ["#d9a868", "#a06a48"] }, BARE = { "eye-pillars": 2, "blade-platform": 1, "held-mirror": 6, "line-moon": 6, "flow-swirl": 7, "block-walls": 7 };      // the tone of a top without its snow
const TONE = { coat: [0, 1, 1, 1], shell: [1, 2, 2, 3], black: [0, 0, 0, 0], boot: [0, 0, 0, 0], light: [13, 13, 13, 13], white: [2, 3, 3, 3] };
const write = (name, w, h, scale, out) => execFileSync("magick", ["-size", `${w}x${h}`, "-depth", "8", "rgb:-", "-sample", scale, "-strip", at(`look/${name}.png`)], { input: out });
/** A tower k times its size, on another ground without snow, or with a squad on its tile. Gives the heads too. */
function ready(id, k, ground, squad) {
  const d = structuredClone(all[id]), s = v => v * k; d.v = d.v.map(s); d.lines = d.lines.map(l => [l[0].map(p => p.map(s)), ...l.slice(1)]); d.motion.centre = d.motion.centre.map(s);
  for (const g of Object.values(d.motion.groups)) for (const e of g) { if (e[0] === "lift") e[3] = Array.isArray(e[3]) ? e[3].map(s) : s(e[3]); if (e[4]) e[4] = e[4].map(s); }
  if (ground) { const b = BARE[id.replace("-high", "")], n = d.colours.length; d.colours.push(...GROUND[ground]); d.mats = d.mats.map(m => m.name === "ice" ? { ...m, ramp: [0, 0, n + 1, n], name: "plain" } : m.ramp?.[3] === 3 ? { ...m, ramp: [...m.ramp.slice(0, 2), m.ramp[2] === 3 ? b : m.ramp[2], b] } : m); }
  const heads = [];
  if (squad) { const base = d.mats.length, names = Object.keys(TONE); names.forEach(q => d.mats.push({ ...d.mats.find(m => m.loose), name: "f_" + q, ramp: TONE[q], emit: null }));
    let f = Math.max(...d.f) + 1; for (const [r, a, deg] of places[id]) { const C = Math.cos(deg * rad), S = Math.sin(deg * rad), X = r * .866 - a * .5, Y = r * .5 + a * .866;
      for (const [tone, , ranks, ...p] of FIG) { if (!ranks.includes("3")) continue; const q = p.map(w => { const [F, L, U] = w.split(",").map(Number), e = F * .375, l = L * .375, x = e * C - l * S, y = e * S + l * C; return [X + .866 * x + .5 * y, Y + .866 * y - .5 * x, U * .45928].map(s); }), i0 = d.v.length / 3; q.forEach(v => d.v.push(...v));
        for (let i = 1; i + 1 < q.length; i++) { d.t.push(i0, i0 + i, i0 + i + 1); d.m.push(base + names.indexOf(tone)); d.f.push(f); d.g.push(32); d.c.push(0); d.part.push(0); } f++; } heads.push([X, Y, 7 + 1.9].map(s)); } }
  return [d, heads];
}
async function camera(what) {
  const plan = PLANS[what], far = what === "far", W = far ? 36 : 88, H = far ? 42 : 100, CY = Math.round(H * .6), cols = ACROSS.length, rows = plan.length * 2, out = Buffer.alloc(cols * W * rows * H * 3);
  const src = read("page/draw.js").replace(/export const W = 88, H = 104, CX = 44, CY = 62/, `export const W = ${W}, H = ${H}, CX = ${W / 2}, CY = ${CY}`).replace("SPAN = 46", "SPAN = 50").replace("MID = 4.4", "MID = 0"), { Capital } = await import("data:text/javascript," + encodeURIComponent(src));      // the same rules in a picture of another size
  plan.forEach(([k, pitch, t, ground], a) => ACROSS.forEach((id, c) => ["", "-high"].forEach((h, b) => { const [d, heads] = ready(id + h, k, ground, what === "squad"), m = new Capital(d); m.pose(t); const idx = m.draw(30, pitch).slice(), rgb = hex(d), p = pitch * rad;
    for (const [x, y, z] of heads) { const X = (x * .866 + y * .5) * 16 / 6 + W / 2, u = y * .866 - x * .5, Y = CY - (u * Math.sin(p) + z * Math.cos(p)) * 16 / 6, R = 1.9 * k * 16 / 6; for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) if (Math.hypot(i + .5 - X, j + .5 - Y) < R) idx[j * W + i] = 13; }
    for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) out.set(rgb[idx[y * W + x]], (((a * 2 + b) * H + y) * cols * W + c * W + x) * 3); })));
  write(what, cols * W, rows * H, far ? "500%" : "300%", out);
}
function turn() {
  const { Capital, W } = page, ids = DOWN.flatMap(k => [k, k + "-high"]), n = 8, top = 6, h = 92, s = W * n, out = Buffer.alloc(s * h * ids.length * 3);
  ids.forEach((k, r) => { const m = new Capital(all[k]), rgb = hex(all[k]); for (let c = 0; c < n; c++) { m.pose(c * .985 / n + .015); const idx = m.draw(30, 35.264); for (let y = 0; y < h; y++) for (let x = 0; x < W; x++) out.set(rgb[idx[(y + top) * W + x]], ((r * h + y) * s + c * W + x) * 3); } });
  write("turn", s, h * ids.length, "200%", out);
}
for (const what of process.argv.length > 2 ? process.argv.slice(2) : [...Object.keys(PLANS), "turn"]) await (what === "turn" ? turn() : camera(what));
