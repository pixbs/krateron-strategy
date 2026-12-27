// Writes the shapes of kit.json as the file that crates/planet builds in:
//   node art/planet-js/cities.mjs
import fs from "node:fs";
import "./geo.js";
import "./city.js";

const here = new URL(".", import.meta.url), kit = JSON.parse(fs.readFileSync(new URL("kit.json", here), "utf8"));
const out = [`# The base and the eleven layouts of a drill. Written by art/planet-js/cities.mjs: do not edit.
# Lengths are thousandths of a unit, in the frame of the tile. Points are counted from 0 in each shape.
# shape: how far its roofs reach from the middle, how far all of it
# p: points, x y z each
# f: a face: material, number of its top or 0, points
# r: the roofs of one height of a house, the highest of each house first: house, face of the owner's roof or -, faces
# l: a line: colour, colour one pixel underneath or -, how far something may stand before it, glows or -, x,y of its wall or -, points
# w: windows: x y of the wall, then a point for each`];
const whole = v => { const n = Math.round(v*1000); if (Math.abs(n - v*1000) > 1e-6) throw Error("finer than a thousandth: " + v); return n; };
const colour = c => !c ? "-" : c === "faction" ? "owner" : c;
for (const [name, m] of Object.entries(kit.models)) {
  const {faces, lines, levels = [], reach, widest} = globalThis.Planet.openModel(m), points = new Map(), rest = [];
  const point = p => { const key = p.map(whole).join(" "); if (!points.has(key)) points.set(key, points.size); return points.get(key); };
  for (const f of faces) { if (f.show !== +(f.id > 0)) throw Error("joints without a number"); rest.push(["f", f.material, f.id, ...f.pts.map(point)]); }
  for (const {house, roofs, cap} of levels) { const place = r => faces.findIndex(f => f.pts === r); rest.push(["r", house, cap ? place(cap) : "-", ...roofs.map(place)]); }
  for (const l of lines) rest.push(["l", colour(l.colour), colour(l.below), whole(l.hide), l.flow ? "glows" : "-", l.wall ? l.wall.map(whole).join() : "-", ...l.pts.map(point)]);
  let last; for (const [x, y, z, ...n] of m.panes) { if (n[2]) throw Error("a window in a roof"); const wall = n.slice(0, 2).map(whole).join(" "); if (wall !== last) rest.push(["w", last = wall]); rest.at(-1).push(point([x, y, z])); }
  out.push(`shape ${reach*1000} ${widest*1000}`, "p " + [...points.keys()].join(" "), ...rest.map(r => r.join(" ")));
}
fs.writeFileSync(new URL("../../crates/planet/shapes/cities.txt", here), out.join("\n") + "\n");
