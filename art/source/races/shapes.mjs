// Writes the bases and drills of the five races and the towers of all six as the files that crates/planet builds in:
//   node art/source/races/shapes.mjs [races] [towers]
import fs from "node:fs";
import { Capital } from "./page/draw.js";

const here = new URL(".", import.meta.url), read = name => JSON.parse(fs.readFileSync(new URL(`page/${name}.json`, here), "utf8"));
const only = process.argv.slice(2), wanted = name => !only.length || only.includes(name);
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
  const flat = (a, b) => a.word === b.word && a.part === b.part && a.open === b.open && dot(a.normal, b.normal) > (Object.values(RAMPS).indexOf(a.word) < 8 ? .98 : .99999);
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
    const own = p => f.points.some(q => q.join() === p.join()), near = groups.filter(g => g[0].word === f.word && g[0].part === f.part && dot(g[0].normal, f.normal) > .9999 && g.some(h => h.points.some(own)));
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

if (wanted("races")) {
  const [capitals, towns] = ["capitals", "towns"].map(read);
  for (const race of RACES) for (const [name, all] of [["base", capitals], ["drill", towns]]) console.log(race, name, shape(all[race]));
  fs.writeFileSync(new URL("../../../crates/planet/shapes/races.txt", here), out.join("\n") + "\n");
}

// ---- the towers

const TOWERS = ["eye-pillars", "flow-swirl", "block-walls", "blade-platform", "held-mirror", "line-moon"];
// The ramps of a tower: each belongs to one material, whatever way a face of it looks.
const TOWER = { ...RAMPS, 3: "snow", 101: "shaft", 113: "hoop", 123: "rock", 5763: "sail", 4115: "inner", 5623: "tail", 441: "hollow", 1757: "facet", 404: "plank", 1557: "blade", 4657: "mesa", 411: "mirror", 104: "husk", 4516: "moon", 1556: "block" };
const MOMENTS = 12, NET = 1.2;

// The same page, four times as large and without its tones: only which triangle each pixel shows.
async function eyes() {
  const src = fs.readFileSync(new URL("towers/page/draw.js", here), "utf8")
    .replace("W = 88, H = 104, CX = 44, CY = 62", "W = 352, H = 416, CX = 176, CY = 248").replace("PPU = 16 / 6", "PPU = 64 / 6").replace("this.light(yaw);", "return;");
  return (await import("data:text/javascript," + encodeURIComponent(src))).Capital;
}

function tower(m, Eye) {
  const eye = new Eye(m), shows = m.m.map(() => [0, 0]); let reach = 0;
  const solid = k => !GROUND.includes(m.mats[m.m[k]].name), far = (p, more = 0) => { reach = Math.max(reach, (Math.hypot(p[0], p[1]) + more) * 1000); };
  const net = m.lines.find(l => l[1] === OWNER && l[4] === NET), at = (v, i) => [...v.slice(i * 3, i * 3 + 3)];
  for (let moment = 0; moment < MOMENTS; moment++) {
    eye.pose(moment / MOMENTS);
    for (const pitch of [12, 35, 60, 88]) for (let yaw = moment * 5 % 15; yaw < 360; yaw += 15) {
      const [y, p] = [yaw, pitch].map(v => v * Math.PI / 180), viewer = [Math.sin(y) * Math.cos(p), -Math.cos(y) * Math.cos(p), Math.sin(p)];
      eye.draw(yaw, pitch);
      for (const k of eye.tri) if (k >= 0) shows[k][+(dot(at(eye.normal, k), viewer) < -.01)]++;
    }
    m.t.forEach((p, i) => { if (solid(i / 3 | 0)) far(at(eye.v, p)); });
    // Beside a ring in the ground a wire and a squad need room, too.
    for (const l of eye.lines) if (l[4] !== NET) l[0].forEach(p => far(p, p[2] < LOW ? 1.6 : 0));
  }
  eye.pose(0);
  // Each point knows its group, so a cable can hang between two.
  const points = new Map(), rest = [], pieces = [];
  const point = (p, part) => { const key = p.join(" "), own = points.get(part) ?? points.set(part, new Map()).get(part); if (!own.has(key)) own.set(key, own.size); return [part, own.get(key)]; };
  for (let k = 0; k < m.m.length; k++) {
    const [front, behind] = shows[k]; if (!solid(k) || !(front + behind)) continue;
    const { ramp, name } = m.mats[m.m[k]], word = TOWER[ramp[0] === ramp[1] && ramp[1] === ramp[2] && ramp[2] === ramp[3] ? ramp[0] : +ramp.join("")] ?? (ramp[0] === OWNER && "glow");
    if (!word) throw Error(`no material for ${name}, ${ramp}`);
    let three = [0, 1, 2].map(i => at(eye.v, m.t[k * 3 + i]).map(whole)), normal = unit(cross(sub(three[1], three[0]), sub(three[2], three[0]))); if (!normal) continue;
    // The second wall of the shell is a mirror of the first, inside out.
    const wrong = behind > front, turned = word === "glow" && (wrong ? normal[2] > 0 : normal[2] < 0);
    if (wrong !== turned) { three = three.reverse(); normal = normal.map(v => -v); }
    pieces.push({ word, points: three, normal, part: m.part[k], open: Math.min(front, behind) > 0 || turned });
  }
  // A bend so slight shows no gap.
  const level = f => f.points.every(p => Math.abs(dot(sub(p, f.points[0]), f.normal)) < 120);
  for (const f of tops(join(pieces))) rest.push([f.open || !level(f) ? "f" : "s", f.word, f.number ?? 0, ...f.points.map(p => point(p, f.part))]);
  eye.lines.forEach(([pts, light, dark, , hide, face, part, turns], i) => {
    if (m.lines[i] === net) return;
    // Of a steep cable the page shows the dark line only.
    const cable = light === 3 && dark === 0, [tone, below] = cable ? [dark, -1] : [light, dark];
    rest.push(["l", colour(tone), colour(below), whole(hide), turns ? "turns" : "paint", face ? face.map(whole).join() : "-", ...pts.map((p, j) => point(p.map(whole), Array.isArray(part) ? part[j] : part ?? 0))]);
  });
  const foot = point(net[0][0].map(whole), 0); rest.push(["l", "owner", "-", 0, "glows", "-", foot, foot]);
  const firsts = new Map(), all = []; let count = 0;
  for (const part of [...points.keys()].sort((a, b) => a - b)) { const own = [...points.get(part).keys()]; firsts.set(part, count); all.push(...own); if (part) rest.unshift(["g", part, count, own.length], ...moves(m.motion, part)); count += own.length; }
  towers.push(`shape ${Math.ceil(reach)} ${Math.ceil(reach)}`, "p " + all.join(" "), ...rest.map(r => r.map(v => Array.isArray(v) ? firsts.get(v[0]) + v[1] : v).join(" ")));
  return `${m.m.length} triangles, ${rest.filter(r => "fs".includes(r[0])).length} faces, ${rest.filter(r => r[0] === "s").length} shut, reach ${reach / 1000}`;
}

// Each turn with a point of its axis, which the page counts from the centre.
function moves({ centre, groups }, part) {
  const three = v => v.map(whole).join();
  return groups[part].map(([axis, rounds, start, by = 0, through = [0, 0, 0]]) => axis === "lift"
    ? ["m", part, "lift", rounds, start, three(Array.isArray(by) ? by : [0, 0, by])]
    : ["m", part, "turn", rounds, start, three(axis), three(through.map((v, i) => v + centre[i])), by]).filter(m => m[2] !== "lift" || m[5] !== "0,0,0");
}

const towers = [`# The tower and the high tower of each race, basalt first. Written by art/source/races/shapes.mjs: do not edit.
# The form is that of races.txt. g is a group of points that move together: its number, the first point, how many.
# s is a face that is never seen from behind. A line that turns is night where its wall looks right and shade where it looks left.
# m is a move of a group, the inmost first; all lie here at the first moment of the loop. The angle a is the share of the loop x rounds x 360 + start, in degrees.
# m group turn rounds start axis point swing: by a about an axis through a point, with a swing to and fro by swing x sin a. m group lift rounds start way: by way x (1 - cos a) / 2.`];
if (wanted("towers")) {
  const all = JSON.parse(fs.readFileSync(new URL("towers/page/towers.json", here))), Eye = await eyes();
  for (const id of TOWERS.flatMap(id => [id, `${id}-high`])) console.log(id, tower(all[id], Eye));
  fs.writeFileSync(new URL("../../../crates/planet/shapes/towers.txt", here), towers.join("\n") + "\n");
}
