// geo.js: vectors, the sphere of hexagons, the materials, and the mesh that every builder fills.
// Units are those of the tile kit: a tile is 11.28 from its middle to a corner, the planet has a radius of 130.
(() => {
const Planet = globalThis.Planet = globalThis.Planet || {};
/** SPIKE: the radius follows the number of tiles, so that a tile keeps its size. All read Planet.R when they run, never when they load. */
Planet.R = 130; Planet.radius = n => 130*Math.sqrt((10*n*n + 2)/642);
const SEA = -3, TILE_R = 11.28, APOTHEM = TILE_R*Math.sqrt(3)/2;
const C30 = Math.sqrt(3)/2, S30 = .5;
const PX = .375, PZ = .375/.8165;                          // one pixel of the main picture: sideways, and as a height

// ---------------------------------------------------------------- vectors: plain arrays [x, y, z]
const add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a, s) => [a[0]*s, a[1]*s, a[2]*s];
const dot = (a, b) => a[0]*b[0] + a[1]*b[1] + a[2]*b[2];
const cross = (a, b) => [a[1]*b[2] - a[2]*b[1], a[2]*b[0] - a[0]*b[2], a[0]*b[1] - a[1]*b[0]];
const len = a => Math.hypot(a[0], a[1], a[2]);
const norm = a => { const l = len(a) || 1; return [a[0]/l, a[1]/l, a[2]/l]; };
const lerp = (a, b, t) => a.map((v, i) => v + (b[i] - v)*t);

// ---------------------------------------------------------------- chance and noise, the same on every computer
function mulberry32(a) {
  return () => {
    a |= 0; a = a + 0x6D2B79F5 | 0;
    let t = Math.imul(a ^ a >>> 15, 1 | a);
    t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t;
    return ((t ^ t >>> 14) >>> 0)/4294967296;
  };
}
/** 0..1 from up to four whole numbers. */
function hash(a, b = 0, c = 0, d = 0) {
  let h = Math.imul(a | 0, 0x27d4eb2d) ^ Math.imul(b | 0, 0x165667b1) ^ Math.imul(c | 0, 0x9e3779b1) ^ Math.imul(d | 0, 0x85ebca6b);
  h = Math.imul(h ^ h >>> 15, 0x2c1b3c6d); h = Math.imul(h ^ h >>> 12, 0x297a2d39);
  return ((h ^ h >>> 15) >>> 0)/4294967296;
}
/** Smooth value noise 0..1 in space. Give it a world position divided by the size of the pattern: noise3(mul(dir, Planet.R/8), seed). */
function noise3(p, seed = 0) {
  const i = p.map(Math.floor), f = p.map((v, k) => { const t = v - i[k]; return t*t*(3 - 2*t); });
  const mix = (a, b, t) => a + (b - a)*t, h = (x, y, z) => hash(i[0] + x, i[1] + y, i[2] + z, seed);
  return mix(mix(mix(h(0, 0, 0), h(1, 0, 0), f[0]), mix(h(0, 1, 0), h(1, 1, 0), f[0]), f[1]),
             mix(mix(h(0, 0, 1), h(1, 0, 1), f[0]), mix(h(0, 1, 1), h(1, 1, 1), f[0]), f[1]), f[2]);
}

// ---------------------------------------------------------------- the sphere of hexagons
/** Longitude and latitude in degrees -> direction. North is +y; longitude 0 looks along +z; east is to the right when north is up. */
const direction = (lon, lat) => { const a = lon*Math.PI/180, b = lat*Math.PI/180; return [Math.cos(b)*Math.sin(a), Math.sin(b), Math.cos(b)*Math.cos(a)]; };
const lonlat = d => [Math.atan2(d[0], d[2])*180/Math.PI, Math.asin(Math.max(-1, Math.min(1, d[1])))*180/Math.PI];

/** Points of a sphere: every face of an icosahedron cut into n x n triangles. */
function geodesic(n) {
  const t = (1 + Math.sqrt(5))/2;
  const v = [[-1,t,0],[1,t,0],[-1,-t,0],[1,-t,0],[0,-1,t],[0,1,t],[0,-1,-t],[0,1,-t],[t,0,-1],[t,0,1],[-t,0,-1],[-t,0,1]].map(norm);
  const f = [[0,11,5],[0,5,1],[0,1,7],[0,7,10],[0,10,11],[1,5,9],[5,11,4],[11,10,2],[10,7,6],[7,1,8],
             [3,9,4],[3,4,2],[3,2,6],[3,6,8],[3,8,9],[4,9,5],[2,4,11],[6,2,10],[8,6,7],[9,8,1]];
  const verts = [], index = new Map(), tris = [], q = x => Math.round(x*1e5) + 1e5, key = p => (q(p[0])*200001 + q(p[1]))*200001 + q(p[2]);          // a point as one whole number
  const push = p => { const k = key(p); let i = index.get(k); if (i === undefined) { i = verts.length; index.set(k, i); verts.push(p); } return i; };
  for (const [ia, ib, ic] of f) {
    const A = v[ia], B = v[ib], C = v[ic], g = [];
    for (let i = 0; i <= n; i++) {
      g[i] = [];
      for (let j = 0; j <= n - i; j++) { const w = n - i - j; g[i][j] = push(norm([0, 1, 2].map(k => (A[k]*w + B[k]*i + C[k]*j)/n))); }
    }
    for (let i = 0; i < n; i++) for (let j = 0; j < n - i; j++) {
      tris.push([g[i][j], g[i+1][j], g[i][j+1]]);
      if (j < n - i - 1) tris.push([g[i+1][j], g[i+1][j+1], g[i][j+1]]);
    }
  }
  return {verts, tris};
}
/** One cell around every point: { id, c: direction of its middle, corners: directions, counter-clockwise from outside, nb: the cell behind the edge from corner k to k+1 }.
    A corner has the same distance from the three cells that meet there, so the flat faces of neighbours join without a gap. Kept, because several builders ask for the same ones. */
const kept = {};
function cells(n) {
  if (kept[n]) return kept[n];
  const {verts, tris} = geodesic(n), fan = verts.map(() => []);                    // around each point: [corner, the point before it, the point after it], three numbers for each triangle
  const mid = tris.map(([a, b, c]) => { const q = norm(cross(sub(verts[b], verts[a]), sub(verts[c], verts[a]))); return dot(q, verts[a]) < 0 ? mul(q, -1) : q; });
  tris.forEach(([a, b, c], i) => { fan[a].push(i, b, c); fan[b].push(i, c, a); fan[c].push(i, a, b); });
  return kept[n] = verts.map((c, id) => {
    const f = fan[id], m = f.length/3, corners = [], nb = []; for (let k = 0, at = 0; k < m; k++) { corners.push(mid[f[at]]); nb.push(f[at + 2]); at = 3*[0, 1, 2, 3, 4, 5].find(j => f[3*j + 1] === f[at + 2]); }
    const e1 = norm(sub(corners[0], mul(c, dot(corners[0], c)))), e2 = cross(c, e1); let first = m; while (first > 1 && Math.atan2(dot(corners[first - 1], e2), dot(corners[first - 1], e1)) < 0) first--;          // from half a turn before the first triangle
    const turned = l => first < m ? [...l.slice(first), ...l.slice(0, first)] : l; return {id, c, corners: turned(corners), nb: turned(nb)};
  });
}
/** The frame of a tile, as the kit has it when seen in its main picture: x = east*cos30 - north*sin30, y = east*sin30 + north*cos30, z = up. */
function frame(c) {
  const flat = Math.hypot(c[0], c[2]), E = flat < 1e-6 ? [1, 0, 0] : [c[2]/flat, 0, -c[0]/flat], N = cross(c, E);
  return {c, E, N, X: sub(mul(E, C30), mul(N, S30)), Y: add(mul(E, S30), mul(N, C30))};
}
/** The 642 tiles. Each one: id, c, corners, nb (as cells), E, N, X, Y (its frame) and poly: its outline [[x, y], ...] in that frame at ground level, counter-clockwise. */
function sphere(n = 8) {
  const tiles = cells(n).map(t => ({...t, ...frame(t.c)}));
  for (const t of tiles) {
    t.poly = t.corners.map(u => flatten(t, u)); t.wide = inset(t.poly, -.01);              // wide: a hair larger, so that no line of sky shows between two pieces of a cut shape
    t.room = Math.min(...t.poly.map((p, k) => { const q = t.poly[(k + 1) % t.poly.length], l = Math.hypot(q[0] - p[0], q[1] - p[1]); return (p[0]*q[1] - p[1]*q[0])/l; }));   // from the middle to the nearest edge
  }
  return tiles;
}
/** Direction -> x, y on the flat ground of tile t (or of any frame). Straight lines stay straight. */
function flatten(t, u) { const k = Planet.R/dot(u, t.c); return [dot(u, t.X)*k, dot(u, t.Y)*k]; }
/** x, y on the ground of tile t -> direction. */
function lift(t, x, y) { return norm(add(mul(t.c, Planet.R), add(mul(t.X, x), mul(t.Y, y)))); }
/** The tile under a direction; `near`: a tile that is right or a neighbour of the right one, which makes it fast. */
function tileAt(tiles, u, near) {
  if (near) { let best = near, d = dot(u, near.c); for (const k of near.nb) { const e = dot(u, tiles[k].c); if (e > d) { d = e; best = tiles[k]; } } return best; }
  let best = tiles[0], d = -2; for (const t of tiles) { const e = u[0]*t.c[0] + u[1]*t.c[1] + u[2]*t.c[2]; if (e > d) { d = e; best = t; } } return best;
}

// ---------------------------------------------------------------- outlines in the plane
/** Regular polygon, counter-clockwise; ngon(6, r) has corners at 0, 60 ... degrees like the tile of the kit. */
const ngon = (n, r, x = 0, y = 0, rot = 0) => Array.from({length: n}, (_, i) => { const a = rot*Math.PI/180 + 2*Math.PI*i/n; return [x + r*Math.cos(a), y + r*Math.sin(a)]; });
/** The part of a convex outline to the left of the line from a to b. */
function clip(poly, a, b) {
  const s = p => (b[0] - a[0])*(p[1] - a[1]) - (b[1] - a[1])*(p[0] - a[0]), out = [];
  for (let i = 0; i < poly.length; i++) {
    const p = poly[i], q = poly[(i + 1) % poly.length], u = s(p), v = s(q);
    if (u >= 0) out.push(p);
    if (u*v < 0) out.push(lerp(p, q, u/(u - v)));
  }
  return out;
}
/** The part of a convex outline inside another convex, counter-clockwise outline. */
function within(poly, edge) { for (let i = 0; i < edge.length && poly.length; i++) poly = clip(poly, edge[i], edge[(i + 1) % edge.length]); return poly; }
const area = p => { let s = 0; for (let i = 0; i < p.length; i++) { const q = p[(i + 1) % p.length]; s += p[i][0]*q[1] - q[0]*p[i][1]; } return s/2; };
/** Moves every side of a convex counter-clockwise outline inwards by d. */
function inset(poly, d) {
  const n = poly.length;
  return poly.map((p, i) => {
    const a = poly[(i + n - 1) % n], b = poly[(i + 1) % n], u = [p[0] - a[0], p[1] - a[1]], v = [b[0] - p[0], b[1] - p[1]], lu = Math.hypot(...u) || 1, lv = Math.hypot(...v) || 1;
    const n1 = [u[1]/lu, -u[0]/lu], n2 = [v[1]/lv, -v[0]/lv], det = n1[0]*n2[1] - n1[1]*n2[0], c1 = n1[0]*p[0] + n1[1]*p[1] - d, c2 = n2[0]*p[0] + n2[1]*p[1] - d;
    return Math.abs(det) < 1e-6 ? [p[0] - n1[0]*d, p[1] - n1[1]*d] : [(c1*n2[1] - n1[1]*c2)/det, (n1[0]*c2 - c1*n2[0])/det];
  });
}
/** Cuts a convex shape given by directions along the borders of the tiles: [[tile, outline in that tile's frame], ...]. For everything flat that runs on over borders. */
function split(tiles, corners, near) {
  const mid = norm(corners.reduce(add)), first = tileAt(tiles, mid, near), on = new Set([first]);
  for (const u of corners) on.add(tileAt(tiles, lerp(u, mid, .02), first));
  const out = [];
  for (const t of on) { const p = within(corners.map(u => flatten(t, u)), t.wide); if (p.length > 2 && area(p) > .01) out.push([t, p]); }
  return out;
}

// ---------------------------------------------------------------- materials, as in the kit
const COLOURS = ["night", "shade", "glacier", "snow", "faction"];
const MATS = {}, LIST = [];
/** ramp: four tones: wall that looks left, wall that looks right, top in shade, top in light. Options:
    soft   cast shadows keep their shape on it (open ground); otherwise a top is wholly in light or wholly in shade
    joint  'light shade': the one-pixel line between two tops of one height with different numbers; drawn where a face has `show`
    rim    'light shade': a one-pixel rim around each top; the material shows inside it: the owner's roofs and the pans of a field
    loose  takes no part in joints and edges: all that leans, hangs or grows
    emit   one tone, unlit ('faction' is the owner's light)
    needle the needles of a wood, which the shaders set upright and on whole pixels; their number tells what lies behind them (woods.js)
    sway   a sea tone: now and then a top sinks and takes the first tone of the ramp */
function mat(name, ramp, o = {}) {
  const c = s => { const i = COLOURS.indexOf(s); if (i < 0) throw Error("no colour " + s); return i; }, pack = (s, d) => (s || d).split(" ").reduce((a, q, i) => a | c(q) << 4*i, 0);
  const m = {name, id: MATS[name]?.id ?? LIST.length + 1, ramp: pack(ramp || [o.emit, o.emit, o.emit, o.emit].join(" ")), joint: pack(o.joint, "glacier shade"), rim: pack(o.rim, "snow snow"),
             flags: (o.soft ? 1 : 0) | (o.rim ? 2 : 0) | (o.loose ? 4 : 0) | (o.emit ? 8 : 0) | (o.sway ? 16 : 0) | (o.needle ? 64 : 0) | (o.ghost ? 128 : 0)};
  if (!MATS[name]) LIST.push(name);
  if (LIST.length > 62) throw Error("too many materials");
  return MATS[name] = m;
}
mat("rock", "night shade glacier snow", {joint: "glacier shade"});            // a basalt column under snow
mat("ice", "night shade shade snow", {soft: 1});                              // the snow plain, where cast shadows are deep
mat("clear", "night shade shade glacier", {soft: 1, joint: "snow shade"});    // plates that the wind blew clear of snow
mat("bare", "night shade shade shade");                                       // basalt without snow
mat("cap", null, {emit: "faction", rim: "snow snow", joint: "glacier shade"});     // the owner's roof inside a rim of snow; seen from higher up it is a white roof with a seal on it
mat("seal", null, {emit: "faction"});                                        // see Planet.city
mat("glow", null, {emit: "faction"}); mat("fault", null, {emit: "faction"}); mat("core", null, {emit: "snow"});
mat("crack", "shade night shade shade", {loose: 1}); mat("mast", "night night night night", {loose: 1});
mat("deck", "night night snow snow", {loose: 1}); mat("leaner", "shade shade snow snow", {loose: 1}); mat("cliff", "night shade glacier snow", {loose: 1});
mat("deep", "night night night night", {soft: 1});

// ---------------------------------------------------------------- the mesh
const STRIDE = 36, SHOW = 1, FRONT = 2, NEAR = 4, FAR = 8, INNER = 16;
/** All solid faces, lines and windows of the planet. Give `on(tile)` first; from then on points are [x, y, z] in the frame of that tile, z = 0 is its ground, z = -3 the sea. */
class Mesh {
  constructor() { this.n = 0; this.room(1 << 16); this.lines = []; this.panes = []; this.tile = null; this.count = 0; this.M = null; }
  room(verts) {
    const old = this.u8, b = new ArrayBuffer(verts*STRIDE);
    this.max = verts; this.u8 = new Uint8Array(b); this.i8 = new Int8Array(b); this.f32 = new Float32Array(b); this.u16 = new Uint16Array(b); this.i16 = new Int16Array(b);
    if (old) this.u8.set(old);
  }
  on(tile) { this.tile = tile; return this; }
  /** SPIKE: starts again. What keep() has not used since the last start is forgotten. */
  clear() { this.n = 0; this.lines = []; this.panes = []; if (this.kept) for (const [k, v] of this.kept) if (v.used !== this.turn) this.kept.delete(k); this.turn = (this.turn || 0) + 1; return this; }
  /** SPIKE: runs make(), or copies what it made the last time under the same key. The key has to name everything that make() looks at. Gives what make() gave. */
  keep(key, make) {
    this.kept ??= new Map(); let k = this.kept.get(key);
    if (k) { const verts = k.bytes.length/STRIDE; while (this.n + verts > this.max) this.room(this.max*2); this.u8.set(k.bytes, this.n*STRIDE); this.n += verts; for (const l of k.lines) this.lines.push(l); for (const p of k.panes) this.panes.push(p); }
    else { const n = this.n, l = this.lines.length, p = this.panes.length, out = make(); k = {bytes: this.u8.slice(n*STRIDE, this.n*STRIDE), lines: this.lines.slice(l), panes: this.panes.slice(p), out}; this.kept.set(key, k); this.misses = (this.misses || 0) + 1; }
    k.used = this.turn; return k.out;
  }
  /** A new number for a top. Tops of one height with different numbers get a joint between them; pieces of one cell on two tiles share one number. */
  id() { this.count = this.count % 65000 + 1; return this.count; }
  /** Local point -> world. */
  at(p) { const t = this.tile, h = Planet.R + (p[2] || 0); return [t.c[0]*h + t.X[0]*p[0] + t.Y[0]*p[1], t.c[1]*h + t.X[1]*p[0] + t.Y[1]*p[1], t.c[2]*h + t.X[2]*p[0] + t.Y[2]*p[1]]; }
  /** One flat, convex face; points counter-clockwise from outside. o.id: number of the top, o.show: joints around it are drawn ('inner': only towards another face
      that shows them, so that they end open in the snow), o.front: only where it lies before the middle of the tile (paving), o.only: 'near' or 'far', o.mid: point whose light
      counts for the whole face (its middle by default). */
  face(pts, material, o = {}) {
    if (pts.length < 3) return;
    const W = pts.map(p => this.at(p)), m = MATS[material]; if (!m) throw Error("no material " + material);
    let nx = 0, ny = 0, nz = 0;
    for (let i = 0; i < W.length; i++) { const a = W[i], b = W[(i + 1) % W.length]; nx += (a[1] - b[1])*(a[2] + b[2]); ny += (a[2] - b[2])*(a[0] + b[0]); nz += (a[0] - b[0])*(a[1] + b[1]); }
    const l = Math.hypot(nx, ny, nz); if (l < 1e-9) return; nx = Math.round(nx/l*127); ny = Math.round(ny/l*127); nz = Math.round(nz/l*127);
    const c = o.mid ? this.at(o.mid) : mul(W.reduce(add), 1/W.length), flags = (o.show ? SHOW : 0) | (o.show === "inner" ? INNER : 0) | (o.front ? FRONT : 0) | (o.only === "near" ? NEAR : o.only === "far" ? FAR : 0), id = o.id || 0;
    if (this.n + (W.length - 2)*3 > this.max) this.room(this.max*2);
    for (let i = 1; i < W.length - 1; i++) for (const k of [0, i, i + 1]) {
      const v = this.n++, f = v*9, b = v*STRIDE, s = v*18, p = W[k];
      this.f32[f] = p[0]; this.f32[f+1] = p[1]; this.f32[f+2] = p[2]; this.f32[f+3] = c[0]; this.f32[f+4] = c[1]; this.f32[f+5] = c[2];
      this.i8[b+24] = nx; this.i8[b+25] = ny; this.i8[b+26] = nz; this.u8[b+28] = m.id; this.u8[b+29] = flags;
      this.u16[s+15] = id; this.u16[s+16] = this.tile.id; this.i16[s+17] = Math.round(Math.max(-60, Math.min(60, pts[k][2] || 0))*512);
    }
  }
  /** Skin over outlines of equal length ([[x, y, z], ...], lowest first), as in the kit. m: material of the sides; top: material of the lid or false; o goes to the lid. */
  loft(rings, m, top = m, o = {}) {
    const n = rings[0].length;
    for (let k = 0; k + 1 < rings.length; k++) for (let i = 0; i < n; i++) {
      const j = (i + 1) % n, q = [rings[k][i], rings[k][j], rings[k+1][j], rings[k+1][i]];
      this.face(q.filter((p, a) => { const b = q[(a + 3) % 4]; return Math.hypot(p[0] - b[0], p[1] - b[1], p[2] - b[2]) > 1e-6; }), m, {only: o.only});
    }
    if (top) this.face(rings[rings.length - 1], top, o);
  }
  /** Raises an outline [[x, y], ...] from z0 to z1. */
  extrude(poly, z0, z1, m, top = m, o) { this.loft([poly.map(p => [p[0], p[1], z0]), poly.map(p => [p[0], p[1], z1])], m, top, o); }
  /** Straight strut between two points, w wide and h high. */
  beam(a, b, w, m, h = w, o) {
    const d = norm(sub(b, a)), ref = Math.abs(d[2]) < .95 ? [0, 0, 1] : [1, 0, 0], u = mul(norm(cross(d, ref)), w/2), v = mul(norm(cross(cross(d, ref), d)), h/2);
    const q = p => [[-1, -1], [-1, 1], [1, 1], [1, -1]].map(([i, j]) => add(p, add(mul(u, i), mul(v, j)))); this.loft([q(a), q(b)], m, m, o); this.face(q(a).reverse(), m, o);
  }
  /** A line exactly one pixel wide at every zoom, drawn last where nothing hides it. colour: a tone or 'faction'. o.below: a second colour one pixel underneath;
      o.only: 'near' or 'far'; o.hide: how far (units) something may stand before it; o.wall: [x, y] or [x, y, z], the way the wall looks on which the line runs ([0, 0, 1]: a line on the ground): seen from behind or almost from the side it is left out; o.flow: true for the owner's lava, which glows: the glow runs along the points; o.least: so many art pixels per unit have to be there, or it is left out; o.pole: a mast, which is blue where something black lies behind it; o.whole: it moves with its tile by whole pixels, but may then miss a line on the next tile by one. */
  line(pts, colour = "faction", o = {}) {
    let s = o.start || 0; const t = this.tile, wall = o.wall ? norm(add(add(mul(t.X, o.wall[0]), mul(t.Y, o.wall[1])), mul(t.c, o.wall[2] || 0))) : null;
    for (let i = 0; i + 1 < pts.length; i++) {
      const a = this.at(pts[i]), b = this.at(pts[i+1]), l = len(sub(a, b));
      this.lines.push({a, b, colour, owner: o.owner, below: o.below, only: o.only, hide: o.hide ?? .4, tile: this.tile.id, s0: s, s1: s + l, flow: !!o.flow, wall, whole: !!o.whole, pole: !!o.pole, least: o.least}); s += l;
    }
  }
  /** A window: one pixel at a point of a wall; normal in the frame of the tile. White on dark walls, dark on blue ones; only near. */
  pane(p, n) { const t = this.tile; this.panes.push({p: this.at(p), n: norm(add(mul(t.X, n[0]), add(mul(t.Y, n[1]), mul(t.c, n[2] || 0)))), tile: t.id}); }
}

Object.assign(Planet, {SEA, TILE_R, APOTHEM, C30, S30, PX, PZ, STRIDE, add, sub, mul, dot, cross, len, norm, lerp, mulberry32, hash, noise3, direction, lonlat, cells, frame, sphere, flatten, lift,
  tileAt, ngon, clip, within, area, inset, split, mat, MATS, COLOURS, Mesh});
})();
