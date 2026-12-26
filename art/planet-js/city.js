// city.js: the capital and the towns. Near they are models out of the tile kit (kit.json); from far away each is a few striped blocks at the same places. The frame of a tile is the frame of the kit, so its points are used as they are, and every city looks south as in the main picture of the kit.
(() => {
const Planet = globalThis.Planet, {PX, C30, S30, lerp, mat, LIE} = Planet;
const LOW = .1;                                             // a line that stays lower than this lies on the ground and ends at the border of the tile
mat("stump", "shade shade glacier glacier", {loose: 1});    // the broken end of the pillar that fell against the cliff
mat("rim", "night shade snow snow", {joint: "snow snow"}); mat("box", null, {emit: "faction", rim: "faction faction"});       // the owner's roof in a town, and the snow around it, white in the shade, too
mat("reed", "night night shade snow", {loose: 1}); mat("flute", "shade shade shade snow", {loose: 1});              // black and blue columns of the far cities, the same from every side; a roof in the shade is blue, for a pale one would be a hole

const points = a => { const out = []; for (let i = 0; i < a.length; i += 3) out.push([a[i], a[i+1], a[i+2]]); return out; };
const seen = (u, v, z) => [u*C30 - v*S30, u*S30 + v*C30, z];                          // to the right and away from the viewer in the main picture -> frame of the tile ...
const view = ([x, y, z]) => [x*C30 + y*S30, y*C30 - x*S30, z];                        // ... and back
const middle = p => p.reduce((s, q) => [s[0] + q[0]/p.length, s[1] + q[1]/p.length], [0, 0]), clamp = (v, a, b) => Math.max(a, Math.min(b, v));
const fit = (room, reach, least) => clamp((room - .1)/reach, least, 1);               // a tile that is too small for a capital gets it a little smaller

/** Unpacks a model of kit.json. Flag 1 of a face: joints are drawn around it. */
function open(m) {
  const faces = m.faces.map(([material, id, flags, p]) => ({material, id, show: flags & 1, pts: points(p)})), far = f => Math.max(...f.pts.map(p => Math.hypot(p[0], p[1])));
  const lines = m.lines.map(([colour, below, only, hide, flow, p, wall]) => ({colour, below, only, hide, flow, wall, pts: points(p)}));
  lines.sort((a, b) => a.flow - b.flow);                    // the light is drawn last
  return {faces, lines, levels: m.houses && levels(faces, m.houses), panes: m.panes, reach: Math.max(...faces.filter(f => f.id).map(far)), widest: Math.max(...faces.map(far))};      // the roof that is furthest from the middle; the same with all that leans
}
/** The roofs of a town by house and height, the highest of each house first: { house, z, roofs, cap }. houses: the last id of every house; cap: the owner's roof. Fewer than three columns do not count: from far away they would be chimneys. */
function levels(faces, houses) {
  const found = new Map(); for (const f of faces) if (f.id) {
    const house = houses.findIndex(n => f.id <= n), z = f.pts[0][2], key = house + " " + z; if (!found.has(key)) found.set(key, {house, z, roofs: []}); const l = found.get(key); l.roofs.push(f.pts); if (f.material === "cap") l.cap = f.pts;
  }
  return [...found.values()].filter(l => l.roofs.length > 2).sort((a, b) => a.house - b.house || b.z - a.z);
}

/** The borders of a tile as [x, y, c]. `beyond` is above 0 for a point outside of one. */
const borders = ({poly}) => poly.map((a, i) => { const b = poly[(i + 1) % poly.length], x = b[1] - a[1], y = a[0] - b[0]; return [x, y, x*a[0] + y*a[1]]; });
const beyond = ([x, y, c], p) => x*p[0] + y*p[1] - c;
/** The part of a straight line on the ground that lies on the tile, or null. */
function cut(p, q, edges) {
  let from = 0, to = 1;
  for (const e of edges) { const u = beyond(e, p), v = beyond(e, q); if (u > 0 && v > 0) return null; if (u > 0) from = Math.max(from, u/(u - v)); else if (v > 0) to = Math.min(to, u/(u - v)); }
  return from < to ? [lerp(p, q, from), lerp(p, q, to)] : null;
}

// ---------------------------------------------------------------- near
/** Where the points of a model lie on its tile. A capital gets a little smaller on a small tile; a town has the size and the place that world.js says. */
function stand(world, tile, model) {
  const city = tile.kind === "capital", coast = tile.nb.some(n => world.tiles[n].level), k = city ? fit(tile.room, coast ? model.widest : model.reach, .85) : tile.size, [x, y] = city ? [0, 0] : tile.spot;
  return p => [p[0]*k + x, p[1]*k + y, p[2] < LOW ? p[2] : p[2]*k];
}
/** Sets a model down on a tile, and notes where its lights touch the ground: there the net of the realm (net.js) takes over. */
function place(mesh, tile, model, at) {
  const town = tile.kind === "town", edges = borders(tile), ids = new Map(), id = n => { if (n && !ids.has(n)) ids.set(n, mesh.id()); return ids.get(n) || 0; };
  for (const f of model.faces) {
    const own = town && f.material === "cap", pts = f.pts.map(at); mesh.face(pts, own ? "rim" : f.material, {id: id(f.id), show: f.show, only: "near"});
    // the owner's roof as a box of 4 x 2 pixels, level on the screen: the outline of a column would get a nub or a notch wherever it does not meet the pixels as in the kit. On the roofs of a capital it is only there as long as it is seen from higher up
    if (f.material === "cap") { const [u, v] = middle(pts.map(view)), z = pts[0][2] + .03, w = 2*PX, d = w*C30; mesh.face([seen(u - w, v - d, z), seen(u + w, v - d, z), seen(u + w, v + d, z), seen(u - w, v + d, z)], town ? "box" : "seal", {id: id(f.id), only: "near"}); }
  }
  const feet = [], touch = (p, main) => { if (main) feet.unshift(p); else feet.push(p); return [p[0], p[1], LIE]; };
  for (const l of model.lines) {
    const pole = l.colour === "night" && !l.wall, o = {below: l.below, only: "near", hide: pole ? 3 : l.hide, flow: l.flow, wall: l.wall, pole}, pts = l.pts.map(at);
    if (pts[pts.length - 1][2] > LOW) mesh.line(l.flow && pts[0][2] < LOW ? [touch(pts[0]), ...pts.slice(1)] : pts, l.colour, o);
    else if (l.flow) touch(pts[pts.length - 1], true);                                    // a vein in the ice, whose last point lies at the wall: the net brings it
    else for (let i = 1; i < pts.length; i++) { const part = cut(pts[i-1], pts[i], edges); if (part) mesh.line(part, l.colour, o); }
  }
  // the light may run under a bridge
  tile.lamps.near = {feet, solids: model.faces.filter(f => f.material !== "deck").map(f => f.pts.map(at)).map(pts => [pts, Math.max(...pts.map(p => p[2]))]).filter(([, top]) => top > .3)};
  for (const [x, y, z, ...n] of model.panes) mesh.pane(at([x, y, z]), n);
}

// ---------------------------------------------------------------- from far away
const WIDE = 2.1, CUT = .8, TALL = 1.25;                    // a column is wide enough for two pixels; the corners at the back are cut by one; everything is so much taller than near
/** Draws a block of columns with a white roof: a front row, black and blue in turn, and a back row that stands half a column aside, so that no side is one straight edge. b: { x, y, w, d, z, pipes, first, lean, own }: x, y: its front left corner, east and north
    of the middle of the tile; w, d, z: width, depth, height; pipes: how many columns its front has, first: 1 if the left one is blue; lean: -1 if the back row stands further left, 1 further right, 0 for one row; own: the number of the column with the owner's roof.
    all: every block of the city. */
function block(mesh, b, all) {
  const {x, y, w, d, z, pipes, first = 0, lean = 0, own} = b, X = x + w, Y = y + d, m = lean ? y + d/2 : y, u = x + lean*WIDE/2, U = X + lean*WIDE/2, c = lean ? CUT : 0, o = {only: "far"}, roofs = {...o, id: mesh.id()}, wide = w/pipes;
  const wall = (a, b, mat) => mesh.face([seen(...a, -LOW), seen(...b, -LOW), seen(...b, z), seen(...a, z)], mat, o), top = (p, h, mat, o) => mesh.face(p.map(q => seen(...q, h)), mat, o), corners = [[U, m], [U, Y - c], [U - c, Y], [u + c, Y], [u, Y - c], [u, m]];
  for (let i = 0; i < pipes; i++) wall([x + i*wide, y], [x + (i + 1)*wide, y], (i + first)%2 ? "flute" : "reed"); wall([U, m], [U, Y - c], "flute"); wall([u, Y - c], [u, m], "reed"); top(corners, z, "reed", roofs);
  if (lean) { wall([X, y], [X, m], "flute"); wall([x, m], [x, y], "reed"); wall(...lean < 0 ? [[u, m], [x, m], "reed"] : [[X, m], [U, m], "flute"]); top([[x, y], [X, y], [X, m], [x, m]], z, "reed", roofs); }
  if (own !== undefined) { const a = x + own*wide, [n, N] = lean ? [y + .3, m + .3] : [y, Y]; top([[a, n], [a + wide, n], [a + wide, N], [a, N]], z + .05, "glow", {...o, id: mesh.id()}); }
  if (lean && pipes > 2 && own === undefined) mesh.line([seen(Math.max(x, u) + CUT, m, z), seen(Math.min(X, U) - CUT, m, z)], "glacier", {...o, least: 1.35});          // a joint between the two rows of a large roof
  // a blue edge around the white roof, but not where a wall stands behind it
  const edge = (p, q) => { const e = (p[0] + q[0])/2, n = (p[1] + q[1])/2; if (!all.some(a => a !== b && a.z > z - LOW && e > a.x - LOW && e < a.x + a.w + LOW && n > a.y - LOW && n < a.y + a.d + LOW)) mesh.line([seen(...p, z), seen(...q, z)], "shade", {...o, hide: 1}); };
  for (let i = 0; i < 5; i++) edge(corners[i], corners[i + 1]); if (lean < 0) { edge([X, y], [X, m]); edge([X, m], [U, m]); } if (lean > 0) { edge([u, m], [x, m]); edge([x, m], [x, y]); }
}
/** The light of a city on its last piece: over the roof to the foot of the mast and up to its tip. from: where it reaches the roof; to: the foot of the mast; high: the length of the mast without its tip. */
function sweep(mesh, from, to, z, high) {
  mesh.line([seen(...from, z), seen(...to, z)], "faction", {only: "far", hide: 1.6}); mesh.line([seen(...to, z), seen(...to, z + high)], "night", {only: "far", hide: 1.6, pole: true}); mesh.line([seen(...to, z + high), seen(...to, z + high + 1.15)], "faction", {only: "far", hide: 1.6});
}
/** The capital: the cliff with its terrace, the summit, the calm block on the right and the low houses before it. Three roofs have the owner's colour. */
const CAPITAL = [
  {x: -9, y: -3, pipes: 5, first: 1, d: 2.2, z: 15, own: 4}, {x: -9, y: -.8, pipes: 1, first: 1, d: 3, z: 15}, {x: -6.9, y: -.8, pipes: 4, d: 4.4, z: 21, lean: -1},
  {x: 1.5, y: -3, pipes: 3, d: 4.4, z: 10, lean: -1, own: 2}, {x: -.6, y: -5.2, pipes: 3, first: 1, d: 2.2, z: 5, own: 2}].map(b => ({...b, w: b.pipes*WIDE}));
const VEIN = {x: -3.75, wide: 1.3, knee: -1.05};            // the light on the cliff: its middle and its width up to the terrace; so far to the side it goes on to the summit
function distantCapital(mesh, tile) {
  const k = fit(tile.room, Math.max(...CAPITAL.flatMap(b => [Math.hypot(b.x, b.y), Math.hypot(b.x + b.w, b.y), Math.hypot(b.x + b.w, b.y + b.d), Math.hypot(b.x, b.y + b.d)])), .8), all = CAPITAL.map(b => ({...b, x: b.x*k, y: b.y*k, w: b.w*k, d: b.d*k})); all.forEach(b => block(mesh, b, all));
  const [cliff, , summit] = all, x = VEIN.x*k, u = (VEIN.x + VEIN.knee)*k, y = cliff.y - .05, v = summit.y - .05, [l, r] = [x - VEIN.wide/2, x + VEIN.wide/2];
  mesh.face([seen(l, y, 0), seen(r, y, 0), seen(r, y, cliff.z), seen(l, y, cliff.z)], "glow", {only: "far"});
  mesh.line([seen(x, y, LIE), seen(x, y, cliff.z), seen(u, v, cliff.z), seen(u, v, summit.z)], "faction", {only: "far", hide: 1.6, flow: 1}); sweep(mesh, [u, v], [u + 1.8, summit.y + summit.d - .3], summit.z, 3);
  tile.lamps.far = {feet: [seen(x, y, LIE)], solids: all.map(b => [[[b.x, b.y], [b.x + b.w, b.y], [b.x + b.w, b.y + b.d], [b.x, b.y + b.d]].map(p => seen(...p, 0)), b.z])};
}
const COLUMN = 15*PX*PX/.57735;                             // ground of a column of the kit
/** The houses of a town as blocks, one for each level. A block stands where its level stands near and is about as wide, but less deep, so that it shows more front than roof. foot: where the light touches the front of the main house. */
function blocks(tile, model, at, foot) {
  const all = [];
  for (const {house, z, roofs, cap} of model.levels) {
    const p = roofs.flat().map(p => view(at(p))), [x0, x1, y0, y1] = [0, 1].flatMap(i => [Math.min(...p.map(q => q[i])), Math.max(...p.map(q => q[i]))]), mid = middle(p);
    let pipes = Math.max(2, Math.round((x1 - x0)*.85/WIDE)), first = 0, w = pipes*WIDE, d = all.length ? 2.6 : 3, x = mid[0] - w/2, y = mid[1] - roofs.length*COLUMN*tile.size**2/w/2;          // the front lies where the fronts of the columns lie on the average ...
    const on = all.find(b => b.house === house), right = on && x1 - on.x - on.w, left = on && on.x - x0, row = side => middle(roofs.map(r => middle(r.map(q => view(at(q))))).filter(q => side*(q[1] - mid[1]) > 0))[0], lean = on ? 0 : Math.sign(row(1) - row(-1)) || -1;          // row: the middle of the roofs at the back or at the front
    if (!all.length) { x = clamp(x + tile.aside*WIDE, foot[0] - w + WIDE/2, foot[0] - WIDE/2); y = foot[1] + .15; }                         // ... but the wire comes to the foot of the light
    else if (on && on.y - y0 > Math.max(right, left)) { x = clamp(x, on.x - .5, on.x + on.w - w + .5); y = Math.min(y, on.y - 1.5); d = on.y - y; }          // a lower part of a house leans on the higher one, before it ...
    else if (on) { pipes = Math.max(1, Math.round(Math.max(right, left)/WIDE)); w = pipes*WIDE; first = right > left ? on.pipes : 1; x = right > left ? on.x + on.w : on.x - w; y = on.y; }          // ... or beside it
    all.push({house, x, y, w, d, z: z*tile.size*TALL, pipes, first, lean, own: cap && clamp(Math.floor((middle(cap.map(q => view(at(q))))[0] - x)/WIDE), 0, pipes - 1)});
  }
  return all;
}
/** A town: the light climbs the front of the main house and goes on over the roof to the mast. */
function distantTown(mesh, tile, model, at) {
  const main = view(at(model.lines.find(l => l.flow).pts[0])), [foot, end] = model.lines.find(l => l.colour === "night" && !l.wall).pts.map(p => view(at(p))), all = blocks(tile, model, at, main); all.forEach(b => block(mesh, b, all));
  const [b] = all, x = clamp(main[0], b.x + WIDE/2, b.x + b.w - WIDE/2), y = b.y - .05; mesh.line([seen(x, y, LIE), seen(x, y, b.z)], "faction", {only: "far", hide: 1.6, flow: 1}); sweep(mesh, [x, y], [clamp(x + foot[0] - main[0], b.x + CUT, b.x + b.w - CUT), b.y + b.d - .3], b.z, (end[2] - foot[2])*.7);
  tile.lamps.far = tile.lamps.near;                          // so one wire is enough (net.js)
}

let opened = null, models;          // SPIKE: unpacked once
Planet.openModel = open;
Planet.city = (world, mesh, kit) => {
  if (!kit) return;
  if (opened !== kit) { opened = kit; models = Object.fromEntries(Object.entries(kit.models).map(([name, m]) => [name, open(m)])); }
  for (const tile of world.tiles) if (tile.kind === "capital" || tile.kind === "town") {
    const model = models[tile.kind === "capital" ? "capital" : "town" + tile.variant], at = stand(world, tile, model), coast = tile.nb.map(n => world.tiles[n].level).join("");
    tile.lamps = mesh.keep("city " + world.n + " " + tile.id + tile.kind + tile.variant + coast, () => { mesh.on(tile); tile.lamps = {}; place(mesh, tile, model, at); if (tile.kind === "capital") distantCapital(mesh, tile); else distantTown(mesh, tile, model, at); return tile.lamps; });
  }
};
})();
