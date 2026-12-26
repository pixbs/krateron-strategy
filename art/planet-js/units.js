// units.js: units on their tiles, from units-<family>.json (art/units/export.py). A unit is a small drawing in whole pixels that always faces the viewer: no pixel of it is ever lost, near or far, from any side.
(() => {
const Planet = globalThis.Planet, {C30, S30, add, sub, mul, dot} = Planet;
const TONE = {"~": "night", b: "shade", g: "glacier", "#": "snow", o: "faction"};
let engine = null, seen = "";
/** The camera of the picture that comes next. */
function camera() {
  const {canvas} = engine.gl, {px} = engine.scale(), size = Math.round(px*devicePixelRatio), {view, insets} = engine;
  const c = Planet.camera(view, Math.ceil(canvas.width/size), Math.ceil(canvas.height/size), {at: [view.lon, view.lat]}, true, insets.map(v => v/px)); return {...c, eye: c.eye.slice(0, 3)};
}
/** Where a point lies in the picture: pixels from the left, from below, and how far from the eye. */
function place(c, p) { const v = sub(p, c.eye), far = -dot(c.toward, v); return [c.focal*dot(c.right, v)/far + c.w/2, c.focal*dot(c.up, v)/far + c.h/2 + c.shift, far]; }
/** Draws a picture with its feet on a spot of a tile, [east, south] of the middle. Its pixels are points on the ground of `front`, the tile that faces the viewer: there the shader leaves them where they are. */
function stamp(mesh, c, front, t, [east, south], picture) {
  const foot = place(c, mesh.on(t).at([(east*C30 + south*S30)*t.size, (east*S30 - south*C30)*t.size, 0])), mid = place(c, front.mid || mul(front.c, Planet.R)), dx = Math.round(foot[0] - mid[0]), dy = Math.round(foot[1] - mid[1]), slope = Math.max(.1, dot(t.c, c.toward));
  picture.rows.forEach((row, j) => [...row].forEach((k, i) => {
    if (k === ".") return; const x = dx + picture.x + i, y = dy + picture.y - j, ray = add(add(mul(c.right, mid[0] + x + .5 - c.w/2), mul(c.up, mid[1] + y + .5 - c.h/2 - c.shift)), mul(c.toward, -c.focal)), s = (Planet.R - dot(front.c, c.eye))/dot(front.c, ray), p = add(c.eye, mul(ray, s));
    mesh.lines.push({a: p, b: p, colour: TONE[k], owner: k === "o" ? t.owner : 0, hide: s*c.focal - foot[2] + 6 + (y > dy ? (y - dy)*.7 : (dy - y)/slope)/c.ppu, tile: front.id, s0: 0, s1: 0, whole: true, net: true});          // hide: as deep in the picture as a thing that stands upright on the spot
  }));
}
/** Planet.poses: tile -> [name, number of the picture]; "ready" without it. */
Planet.units = (world, mesh, kit) => {
  if (!kit) return; if (!engine) { engine = Planet.current; const draw = engine.draw; engine.draw = fixed => { if (!fixed && engine.key() !== seen) Planet.setMarks(Planet.now().marks); draw(fixed); }; }
  seen = engine.key(); const c = camera(), size = kit[c.ppu >= kit.near_from ? "near" : "far"], faces = t => dot(t.c, c.toward), front = world.tiles.reduce((a, t) => faces(t) > faces(a) ? t : a);
  for (const t of world.tiles) if (t.unit && dot(t.c, sub(c.eye, mul(t.c, Planet.R))) > 0) { const [pose, i] = Planet.poses?.[t.id] || ["ready", 0], [east, south] = kit.spots[t.kind]; stamp(mesh, c, front, t, [t.kind === "town" ? east*kit.yard[t.variant] : east, south], size[t.unit - 1][pose][i]); }
};
})();
