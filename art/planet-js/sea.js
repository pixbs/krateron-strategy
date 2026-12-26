// sea.js: black water, plates of ice that are pale at the shore and show blue where they sink, crowded to a shelf in some bays, and icebergs.
// From far away the ice follows the tiles: some of them are frozen, all others open water.
(() => {
const Planet = globalThis.Planet, {SEA, C30, S30, mul, sub, dot, lerp, norm, flatten, lift, tileAt, split, clip, ngon, area, hash, noise3, mat} = Planet;
const OPEN = 2.8, FROZEN = .5;                                // from far away: so much dark water between the land and a plate, and how much of a tile has to be frozen to show as ice
const FINE = 5;  // SPIKE: for each step of n; 40 on the large planet
//                                              // cells of the ice: 3.9 units wide, ten pixels in the close view
const TABLE = 1.9;                                            // an iceberg shows four pixels of its side
const CUT = 1.5, GAP = 3, PALE = 9;                           // a plate whose middle is closer to the land than CUT would be cut in half; a shelf keeps further away, so that the coast stays dark; so far from the land it is pale
const SHELVES = 10, REACH = 34, WIDE = 13;                    // bays with a shelf, how far one reaches along the coast and out from it
const BERGS = 12;

mat("deep", "night night night night", {soft: 1, joint: "night night"});
mat("shoal", "night night night shade", {soft: 1, joint: "night night"});            // sunken plates, blue where the sun reaches them
mat("drift", "night night night shade", {joint: "night night", sway: 1});            // the same out at sea: now and then one sinks out of sight
mat("thin", "night shade shade glacier", {soft: 1, joint: "night night"});           // pale ones at the shore
mat("plate", "night night night shade", {joint: "night night"});                                              // the frozen tiles seen from far away
mat("berg", "shade glacier glacier snow");

const at = (outline, z) => { const k = (Planet.R + z)/Planet.R; return outline.map(([x, y]) => [x*k, y*k, z]); };      // an outline of the ground at another height: tiles still meet without a gap
const walk = (list, u, t) => { for (let b; (b = tileAt(list, u, t)) !== t;) t = b; return t; };          // from cell to cell to the one under a direction
const cosine = units => Math.cos(units/Planet.R);                    // directions closer than this have a larger product
const cloud = (u, size, seed) => noise3(mul(u, Planet.R/size), seed);          // 0..1, soft spots of that size in units
/** Whether the open sea is frozen at a place: wide fields of small plates, with winding channels between them and some open water. */
const frozen = u => Math.abs(cloud(u, 46, 31) - .5) > .13 && cloud(u, 52, 32) < .66;

/** For each cell: the tile below it, its distance from the land in units (0 on land), the nearest tile of land and the nearest point of the coast. */
function survey(tiles, cells) {
  const tile = [], best = new Float64Array(cells.length).fill(-1), land = [], from = [], queue = [];
  for (const c of cells) tile.push(walk(tiles, c.c, tile[tile.length - 1] || tiles[0]));
  // every cell learns the nearest point of the coast from its neighbours
  const offer = (i, u, t) => { const d = dot(cells[i].c, u); if (d > best[i]) { best[i] = d; from[i] = u; land[i] = t; queue.push(i); } };
  let c = cells[0];
  for (const t of tiles) if (t.level) t.nb.forEach((k, e) => {
    if (!tiles[k].level) for (let i = 0; i <= 6; i++) { const u = norm(lerp(t.corners[e], t.corners[(e + 1) % t.corners.length], i/6)); c = walk(cells, u, c); offer(c.id, u, tiles[k]); }
  });
  for (let q = 0; q < queue.length; q++) { const i = queue[q]; for (const k of cells[i].nb) offer(k, from[i], land[i]); }
  return {tile, land, from, shore: tile.map((t, i) => t.level ? Math.acos(Math.min(1, best[i]))*Planet.R : 0)};
}

/** Takes the tiles with the best score, none closer to another than `apart` units. */
function pick(tiles, count, apart, score) {
  const out = [], list = tiles.map(t => [score(t), t]).filter(([s]) => s > 0).sort((a, b) => b[0] - a[0]);
  for (const [, t] of list) if (out.length < count && out.every(o => dot(o.c, t.c) < cosine(apart))) out.push(t);
  return out;
}

/** Whether a place lies behind a town or a capital for a viewer in the south. White roofs would dissolve before pale ice, so there it stays blue. */
function backdrop(tiles) {
  const built = tiles.filter(t => t.kind === "town" || t.kind === "capital"), near = {town: cosine(46), capital: cosine(56)};
  return u => built.some(t => dot(u, t.c) > near[t.kind] && dot(u, t.N) > 0);
}

/** What lies on each cell of the sea: 'shoal', 'drift', 'thin' or nothing. */
function freeze(cells, {tile, land, shore}, bays, behind) {
  const near = new Array(cells.length).fill(""), sea = cells.filter(c => shore[c.id] > CUT), patch = (c, size, seed) => cloud(c.c, size, seed);
  const shelf = k => near[k] === "shelf", blue = k => near[k] === "shoal" || near[k] === "drift";
  // a coast hides the water behind it from a viewer in the south, so there a shelf has to start further out
  const south = c => c.nb.reduce((a, b) => cells[b].c[1] < cells[a].c[1] ? b : a), free = c => shore[c.id] > GAP && shore[south(c)] > GAP && !behind(c.c);
  /** Smooths the outline of a group: every cell follows most of its neighbours. */
  const calm = (list, is, kind, times, may = () => true) => {
    while (times--) for (const c of list.filter(c => { let n = 0; for (const k of c.nb) n += is(k); return is(c.id) ? n < 3 : n > 3 && !near[c.id] && may(c); })) near[c.id] = near[c.id] ? "" : kind;
  };
  // shelves: ice from the gap to an edge that comes closer to the land towards both ends of the bay
  const out = new Map(), edge = cosine(REACH); let last = cells[0];      // units beyond the edge
  for (const t of bays) {
    const seen = new Set([(last = walk(cells, t.c, last)).id]);
    for (const i of seen) {
      const v = (dot(t.c, cells[i].c) - edge)/(1 - edge); if (v < 0) continue; for (const k of cells[i].nb) seen.add(k);
      if (shore[i] > CUT) out.set(i, Math.min(out.get(i) ?? 99, shore[i] - WIDE*Math.min(1, v*1.5)*(.75 + .5*patch(cells[i], 16, 3))));
    }
  }
  const bay = [...out.keys()].map(i => cells[i]);
  for (const c of bay) if (out.get(c.id) < 0 && free(c)) near[c.id] = "shelf";
  calm(bay, shelf, "shelf", 3, free);
  // blue: around the shelves, along some stretches of the coast, in a few groups out at sea; the sea stays black before woods, whose floor is blue
  for (const c of sea) {
    const d = shore[c.id]; if (near[c.id]) continue;
    if (c.nb.some(shelf)) near[c.id] = "shoal";
    else if (d < 19 && land[c.id].kind !== "forest") { const v = patch(c, 30, 11); if (v > .55 && d < 3 + (v - .55)*36) near[c.id] = "shoal"; }
    if (!near[c.id] && (d > 12 && patch(c, 28, 5) > .68 || d > 9 && !behind(c.c) && frozen(c.c))) near[c.id] = "drift";
  }
  calm(sea, blue, "drift", 3);
  const coast = sea.filter(c => shore[c.id] < 15 && !out.has(c.id));
  for (const c of coast) if (!near[c.id]) { const v = patch(c, 17, 12); if (v > .5 && shore[c.id] < 4 + (v - .5)*18) near[c.id] = "shoal"; }
  calm(coast, blue, "shoal", 2);
  for (const c of coast) if (near[c.id] === "shoal" && shore[c.id] < 9 && patch(c, 9, 21) > .73) near[c.id] = "thin";
  // outside of it the plates drift apart
  const loose = bay.filter(c => !shelf(c.id) && free(c) && hash(c.id, 7) > .45 + Math.max(0, out.get(c.id))/23); for (const c of loose) for (const i of [c.id, ...c.nb]) if (out.has(i) && !shelf(i)) near[i] ||= "shoal";
  for (const c of bay) if (shelf(c.id)) near[c.id] = shore[c.id] < PALE ? "thin" : "shoal";
  for (let i = 0; i < 2; i++) for (const c of sea.filter(c => near[c.id] === "thin" && c.nb.filter(k => near[k] === "thin").length < 2)) near[c.id] = "shoal";          // no pale plate alone
  for (const c of sea) if (!near[c.id] && c.nb.every(k => near[k])) near[c.id] = "shoal";          // no single hole, or the plates around it would be a flower
  // no crumbs: a group has at least six plates
  const seen = new Set();
  for (const c of sea) if (near[c.id] && !seen.has(c.id)) {
    const group = [c.id]; seen.add(c.id); for (const i of group) for (const k of cells[i].nb) if (near[k] && !seen.has(k)) { seen.add(k); group.push(k); }
    if (group.length < 6) for (const i of group) near[i] = "";
  }
  return near;
}

/** The pieces of a cell on the tiles below it: [[tile, outline], ...]. Most cells lie on one tile and need no cutting. */
function pieces(tiles, t, c) {
  const whole = dot(c.c, t.c) > cosine(t.room - 2.5) || c.corners.every(u => t.nb.every(k => dot(u, tiles[k].c) < dot(u, t.c) + 3e-5));
  return whole ? [[t, c.corners.map(u => flatten(t, u))]] : split(tiles, c.corners, t);
}

/** The ice from far away: one plate for each tile that is mostly frozen close up, so that nothing competes with the net of tiles. Along the land the water stays open; the sea lies
    lower than the land and is drawn a little further down the screen, so on the north side of a coast the strip has to be wider to be seen. cells, tile, near: the ice of the close view and the tile below each cell. */
function plates(mesh, tiles, cells, tile, near) {
  const land = k => !tiles[k].level, share = new Map(), ice = new Set(), count = t => t.nb.reduce((n, k) => n + ice.has(k), 0); for (const c of cells) { const q = share.get(tile[c.id].id) || [0, 0]; q[0]++; if (near[c.id]) q[1]++; share.set(tile[c.id].id, q); }
  const sea = tiles.filter(t => t.level); for (const t of sea) { const [all, frozen] = share.get(t.id); if (frozen > all*FROZEN) ice.add(t.id); }
  for (let i = 0; i < 2; i++) { const next = sea.filter(t => ice.has(t.id) ? count(t) < 2 : count(t) > 4); for (const t of next) if (ice.has(t.id)) ice.delete(t.id); else ice.add(t.id); }          // calm fields instead of a chessboard
  for (const i of ice) {
    const t = tiles[i]; t.ice = true; let p = t.poly; const n = p.length;
    t.nb.forEach((k, e) => { if (!land(k)) return; const a = t.poly[e], b = t.poly[(e + 1) % n], l = Math.hypot(b[0] - a[0], b[1] - a[1]), u = (b[0] - a[0])/l, v = (b[1] - a[1])/l, wide = OPEN + (tiles[k].kind === "forest" ? 1.4 : 0) + 3.4*Math.max(0, v*S30 + u*C30);          // a wood is as dark as the ice
      p = clip(p, [a[0] - v*wide, a[1] + u*wide], [b[0] - v*wide, b[1] + u*wide]); });
    if (p.length > 2) mesh.on(t).face(at(p, SEA + .02), "plate", {id: mesh.id(), only: "far", mid: [0, 0, SEA + .02]});
  }
}

/** Four to seven plates that drift together near the middle of tile t. */
function drifting(cells, {shore}, t) {
  const q = k => hash(t.id, k, 9), group = [walk(cells, lift(t, 8*q(1) - 4, 8*q(2) - 4), cells[0]).id], size = 4 + Math.floor(4*q(3)), close = i => cells[i].nb.filter(k => group.includes(k)).length + 2*hash(i, 10);
  while (group.length < size) { const next = [...new Set(group.flatMap(i => cells[i].nb))].filter(i => !group.includes(i) && shore[i] > CUT).sort((a, b) => close(b) - close(a))[0]; if (next === undefined) break; group.push(next); }
  return group;
}

/** An iceberg: a table with walls in the directions of its tile, and a piece that broke off. */
function iceberg(mesh, t) {
  const q = k => hash(t.id, k, 5), n = t.poly.length, side = i => { const a = t.poly[i % n], b = t.poly[(i + 1) % n], l = Math.hypot(b[0] - a[0], b[1] - a[1]); return [(b[0] - a[0])/l, (b[1] - a[1])/l]; };
  const table = (x, y, r, seed, h) => {
    let p = ngon(4, 9, x, y); for (let i = 0; i < n; i++) { const [u, v] = side(i), d = r*(.85 + .35*q(seed + i)), a = [x + v*d, y - u*d]; p = clip(p, a, [a[0] + u, a[1] + v]); }
    mesh.on(t).extrude(p, SEA, SEA + h, "berg", "berg", {id: mesh.id(), only: "near"});
  };
  const [u, v] = side(Math.floor(q(1)*n)); table(-u*2, -v*2, 3.1, 10, TABLE); table(u*5, v*5, 1.2, 20, .8);
}

/** The water alone, which is there at once; the ice takes longer to lay out. */
Planet.water = (world, mesh) => { for (const t of world.tiles) if (t.level) mesh.on(t).face(at(t.poly, SEA), "deep", {mid: [0, 0, SEA]}); };

Planet.sea = (world, mesh) => {
  const {tiles, capitals} = world, cells = Planet.cells(FINE*world.n), many = world.tiles.length/642, map = survey(tiles, cells), {tile} = map;
  const home = t => Math.max(0, ...capitals.map(i => (dot(tiles[i].c, t.c) - .8)/.2)), dry = t => t.nb.map(k => !tiles[k].level), land = t => dry(t).filter(Boolean).length;
  // shelves lie in deep bays, first of all near the capitals; not in straits, or the ice would join two lands
  const behind = backdrop(tiles), coasts = t => dry(t).filter((d, i, all) => d && !all[(i + 1) % all.length]).length, bays = pick(tiles, Math.round(SHELVES*many), 62, t => t.level && land(t) > 1 && coasts(t) === 1 && !behind(t.c) ? land(t) + 3*home(t) + hash(t.id, 3) : 0);
  const near = freeze(cells, map, bays, behind);
  // the open sea is no void: on every third empty tile there is an iceberg or a few plates
  const full = new Set(cells.filter(c => near[c.id]).map(c => tile[c.id].id)), empty = pick(tiles, 999, 25, t => t.level && t.nb.length === 6 && !full.has(t.id) ? hash(t.id, 6) + .01 : 0);
  const bergs = new Set(pick(empty, Math.ceil(BERGS*many), 50, t => land(t) ? 0 : hash(t.id, 6) + home(t)));
  for (const t of empty) if (bergs.has(t)) iceberg(mesh, t); else for (const i of drifting(cells, map, t)) near[i] = "drift";
  for (const c of cells) if (!near[c.id] && map.shore[c.id] > CUT && c.nb.every(k => near[k])) near[c.id] = "drift";

  plates(mesh, tiles, cells, tile, near);
  for (const c of cells) if (near[c.id]) {
    const id = mesh.id(), z = SEA + .02;
    for (const [t, p] of pieces(tiles, tile[c.id], c)) if (t.level && area(p) >= .05) mesh.on(t).face(at(p, z), near[c.id], {id, show: true, only: "near", mid: [...flatten(t, c.c), z]});
  }
};
})();
