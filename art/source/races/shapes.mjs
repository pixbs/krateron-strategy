// Writes the bases and drills of the five races as the file that crates/planet builds in:
//   node art/source/races/shapes.mjs
import fs from "node:fs";
import { Capital } from "./page/draw.js";

const here = new URL(".", import.meta.url), read = name => JSON.parse(fs.readFileSync(new URL(`page/${name}.json`, here), "utf8"));
const RACES = ["white-shell", "saucer-monument", "stealth-keep", "desert-fortress", "tether"];
const TONES = ["night", "shade", "glacier", "snow", "dusk", "steel", "pale", "frost"], OWNER = 13;
// The ramps of `materials.rs`: left wall, right wall, top in the shade, top in the light.
const RAMPS = { 0: "ink", 1: "slate", 2: "chill", 3: "snow", 4: "gloom", 5: "steel", 6: "pale", 7: "milk", 101: "shaft", 155: "stair", 444: "cornice", 1177: "hatch", 4466: "flight", 4555: "footing", 4556: "ring", 5666: "brim", 5757: "crag" };
// Walls whose tops are under snow, and that snow.
const WALLS = { "07": "slab", 41: "boulder", 45: "footing", 46: "bastion", 55: "steel", 56: "brim", 57: "crag" }, SNOWY = { 33: "cover", 63: "dusting" };
const GROUND = ["ice", "cliff"], SHINING = ["glow", "fault"], LOW = .1;

const out = [`# The bases and drills of the five races, two shapes for each. Written by art/source/races/shapes.mjs: do not edit.
# The form is that of cities.txt. A material is one of materials.rs.
# snow, cover and dusting lie on the building. Lines and windows in the tone of snow are paint. The line that glows is a point: there the wire begins.`];
const whole = v => Math.round(v * 1000) || 0, colour = c => c < 0 ? "-" : c === OWNER ? "owner" : TONES[c];
const sub = (a, b) => a.map((v, i) => v - b[i]), dot = (a, b) => a.reduce((s, v, i) => s + v * b[i], 0);
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = a => { const l = Math.hypot(...a); return l > 1e-9 ? a.map(v => v / l) : null; };

function stuff({ name, ramp, emit }, [, , up]) {
  if (name === "mast" || name === "slot") return name;
  if (SHINING.includes(name)) return "glow";
  const one = ramp.every(v => v === ramp[0]), snow = SNOWY[ramp.slice(2).join("")];
  const word = snow && (one ? up > .8 && !name.endsWith("mast") : up > .3) ? snow : snow && !one ? WALLS[ramp.slice(0, 2).join("")] : RAMPS[one ? ramp[0] : +ramp.join("")];
  if (!word || emit === OWNER) throw Error(`no material for ${name}, ${ramp}`);
  return word;
}

// The triangles that are seen from anywhere above the ground.
function seen(m) {
  const all = new Set(), big = 4, one = new Capital({ ...m, v: m.v.map(v => v * big), windows: [], lines: [], size: [88 * big, 124 * big, 44 * big, 82 * big] });
  for (const pitch of [12, 35, 60, 88]) for (let yaw = 0; yaw < 360; yaw += 15) { one.draw(yaw, pitch); for (const k of one.tri) all.add(k); }
  return all;
}

// Pieces of one material that share a side become one as long as it stays convex and flat. One tone may bend a little.
function join(pieces) {
  const key = (a, b) => a + "|" + b, sides = new Map();
  const put = f => f.points.forEach((p, i) => sides.set(key(p.join(), f.points[(i + 1) % f.points.length].join()), f));
  const drop = f => f.points.forEach((p, i) => { const k = key(p.join(), f.points[(i + 1) % f.points.length].join()); if (sides.get(k) === f) sides.delete(k); });
  const flat = (a, b) => a.word === b.word && dot(a.normal, b.normal) > (Object.values(RAMPS).indexOf(a.word) < 8 ? .98 : .99999);
  const convex = ({ points, normal }) => points.every((p, i) => {
    const q = points[(i + 1) % points.length], r = points[(i + 2) % points.length];
    return dot(cross(sub(q, p), sub(r, q)), normal) > -.002 * Math.hypot(...sub(q, p));
  });
  // A point in the middle of a side goes.
  const tidy = f => ({ ...f, points: f.points.filter((q, i, all) => { const p = all.at(i - 1), r = all[(i + 1) % all.length], c = cross(sub(q, p), sub(r, q)); return Math.hypot(...c) > Math.hypot(...sub(r, p)) || dot(sub(q, p), sub(r, q)) < 0; }) });
  const live = new Set(pieces); pieces.forEach(put);
  for (let again = true; again;) {
    again = false;
    for (const f of [...live]) for (let i = 0; live.has(f) && i < f.points.length; i++) {
      const a = f.points[i], b = f.points[(i + 1) % f.points.length], g = sides.get(key(b.join(), a.join()));
      if (!g || g === f || !live.has(g) || !flat(f, g)) continue;
      const j = g.points.findIndex(p => p.join() === b.join()), n = f.points.length, m = g.points.length;
      const both = tidy({ ...f, points: [...Array(n).keys()].map(k => f.points[(i + 1 + k) % n]).concat([...Array(m - 2).keys()].map(k => g.points[(j + 2 + k) % m])) });
      if (both.points.length < 3 || !convex(both)) continue;
      drop(f); drop(g); live.delete(f); live.delete(g); live.add(both); put(both); again = true;
    }
  }
  return [...live];
}

// Tops that touch at one height are one top: they get one number, the largest piece first, for its light counts for all.
function tops(faces) {
  const area = f => Math.hypot(...f.points.slice(2).reduce((s, p, i) => { const c = cross(sub(f.points[i + 1], f.points[0]), sub(p, f.points[0])); return s.map((v, k) => v + c[k]); }, [0, 0, 0]));
  const groups = []; let number = 0;
  for (const f of faces.filter(f => f.normal[2] > .8)) {
    const own = p => f.points.some(q => q.join() === p.join()), near = groups.filter(g => g[0].word === f.word && dot(g[0].normal, f.normal) > .9999 && g.some(h => h.points.some(own)));
    for (const g of near) groups.splice(groups.indexOf(g), 1);
    groups.push([f, ...near.flat()]);
  }
  for (const g of groups) { number++; g.sort((a, b) => area(b) - area(a)).forEach(f => { f.number = number; }); }
  const first = new Map(groups.flatMap(g => g.map((f, i) => [f, i])));
  return faces.sort((a, b) => (a.number ?? 0) - (b.number ?? 0) || (first.get(a) ?? 0) - (first.get(b) ?? 0));
}

// From above the dish of the saucer hides the lights of its drum: so the innermost ring on it is a light too.
const wide = l => Math.max(...l[0].map(p => p[0])) - Math.min(...l[0].map(p => p[0]));
const ring = m => m.lines.filter(l => l[0].length === 73 && l[1] === 1).sort((a, b) => wide(a) - wide(b))[0];

function shape(m) {
  const points = new Map(), rest = [], pieces = [], shows = seen(m);
  const point = p => { const key = p.join(" "); if (!points.has(key)) points.set(key, points.size); return points.get(key); };
  let reach = 0;
  for (let k = 0; k < m.m.length; k++) {
    const mat = m.mats[m.m[k]]; if (GROUND.includes(mat.name) || !shows.has(k)) continue;
    let three = [0, 1, 2].map(i => m.v.slice(m.t[k * 3 + i] * 3).slice(0, 3).map(whole));
    let normal = unit(cross(sub(three[1], three[0]), sub(three[2], three[0]))); if (!normal) continue;
    // What has one tone from every side never counts as an underside.
    if (mat.emit !== null && normal[2] < 0) { three = three.reverse(); normal = normal.map(v => -v); }
    reach = Math.max(reach, ...three.map(p => Math.hypot(p[0], p[1])));
    pieces.push({ word: stuff(mat, normal), points: three, normal });
  }
  for (const f of tops(join(pieces))) rest.push(["f", f.word, f.number ?? 0, ...f.points.map(point)]);
  const wire = m.lines.at(-1)[0], from = wire.findIndex(p => p[2] <= LOW), foot = wire[from].map(whole);
  const lines = m.lines.slice(0, -1).map(l => l === ring(m) ? [l[0], OWNER, ...l.slice(2)] : l); if (from) lines.push([wire.slice(0, from + 1), OWNER, -1, [], .4]);
  for (const [pts, tone, below, walls, hide] of lines) {
    const turn = walls.map(k => (k * 60 - 90) * Math.PI / 180), wall = unit([turn.reduce((s, a) => s + Math.cos(a), 0), turn.reduce((s, a) => s + Math.sin(a), 0)]);
    rest.push(["l", colour(tone), colour(below), whole(hide), "paint", wall ? wall.map(whole).join() : "-", ...pts.map(p => point(p.map(whole)))]);
  }
  rest.push(["l", "owner", "-", 0, "glows", "-", point(foot), point(foot)]);
  for (const [x, y, z, a, b, c] of m.windows) { if (c) throw Error("a window in a roof"); rest.push(["w", whole(a), whole(b), point([x, y, z].map(whole))]); }
  out.push(`shape ${Math.ceil(reach)} ${Math.ceil(reach)}`, "p " + [...points.keys()].join(" "), ...rest.map(r => r.join(" ")));
  return `${m.m.length} triangles, ${rest.filter(r => r[0] === "f").length} faces, reach ${reach / 1000 | 0}`;
}

const [capitals, towns] = ["capitals", "towns"].map(read);
for (const race of RACES) for (const [name, all] of [["base", capitals], ["drill", towns]]) console.log(race, name, shape(all[race]));
fs.writeFileSync(new URL("../../../crates/planet/shapes/races.txt", here), out.join("\n") + "\n");
