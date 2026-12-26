// land.js: the ground of all land: a snow plain, basalt cliffs where it ends at the sea, and on bare land plates of clear ice and crevasses.
(() => {
const Planet = globalThis.Planet, {SEA, C30, S30, sub, mul, dot, norm, lerp, mulberry32, hash, noise3, flatten, lift, tileAt, inset, split, mat} = Planet;
mat("land_crust", "night shade shade snow", {soft: 1, joint: "glacier shade"});     // a plate that is still under snow; joints run out into it
mat("land_dark", "night night night night", {loose: 1}); mat("land_lit", "shade shade shade shade", {loose: 1});        // basalt in the shade and in the light, wherever it looks

const span = (a, b) => Math.hypot(b[0] - a[0], b[1] - a[1]), pick = (rnd, ...list) => list[Math.floor(rnd()*list.length)];
/** A point of a tile's ground at another height, straight towards the middle of the planet or away from it: there the walls of two tiles meet at every height. */
const at = (p, z) => [p[0]*(1 + z/Planet.R), p[1]*(1 + z/Planet.R), z];

// ---------------------------------------------------------------- the shore
const FOOT = SEA - .4, DEEP = 1.2, GAP = .8;              // the pipes end under water; no groove cuts further into the land than DEEP; so much black water lies between a cliff and the ice

/** The plan of a shore, [[along, inwards], ...]: basalt pipes of uneven width with grooves between them, and a pipe at each end, which closes the corners.
    right: 0 for a shore that faces the viewer, who always looks north, 1 for one that looks to the right, -1 to the left. A front in the light gets narrow dark grooves, one in
    the shade wide ones with a side towards the light, and where the front may be either, both sides of a groove show: so black and blue alternate on every shore. */
function organ(length, right, size, rnd) {
  const lit = right > .3, facing = Math.abs(right) <= .3, steep = Math.abs(right) > .75, tip = facing ? .6 : lit ? (steep ? .85 : .5) : steep ? .15 : .35;
  const n = Math.max(2, Math.round((length - 1)/size/(steep ? 3.6 : 2.7))), pipes = [], grooves = [], out = [[0, 0]]; let u = 0;
  for (let i = 0; i <= n; i++) pipes.push((lit ? pick(rnd, 1.3, 1.7, 1.7, 2.1) : pick(rnd, .9, 1.3, 1.3, 1.7))*(i % n ? 1 : .8));
  for (let i = 0; i < n; i++) grooves.push(facing ? pick(rnd, 1.5, 1.7, 2.1) : lit ? pick(rnd, .9, 1.1, 1.3) : pick(rnd, 1.3, 1.3, 1.7));
  const fit = length/[...pipes, ...grooves].reduce((a, b) => a + b);
  pipes.forEach((w, i) => { out.push([u += w*fit, 0]); if (i < n) { const g = grooves[i]*fit; out.push([u + g*tip, Math.min(1.1, g*.85)], [u += g, 0]); } });
  return out;
}
/** The cliff below edge k of a tile, with water in its grooves and before its foot. The pipes end at different heights; what is below them lies in the dark. */
function cliff(mesh, t, k) {
  const l = (k + 1) % t.poly.length, a = t.poly[k], b = t.poly[l], length = span(a, b), d = [(b[0] - a[0])/length, (b[1] - a[1])/length];
  const inner = inset(t.poly, DEEP), outer = inset(t.poly, -GAP), rim = inset(t.poly, -.1), rnd = mulberry32(t.id*16 + k*2 + 1);
  const way = organ(length, d[1]*C30 - d[0]*S30, 1, rnd).map(([u, v]) => [a[0] + d[0]*u - d[1]*v, a[1] + d[1]*u + d[0]*v]), wall = (p, q, high, m) => mesh.face([at(p, FOOT), at(q, FOOT), at(q, high), at(p, high)], m, {only: "near"});
  const before = p => [p[0] + d[1]*.03, p[1] - d[0]*.03];
  for (let i = 0; i + 1 < way.length; i++) {               // every wall goes all the way down, or cracks would open between pipes of different length; the dark lies a hair before it
    wall(way[i], way[i+1], -.003, "cliff"); const end = pick(rnd, 0, 0, .45, .9); if (end) wall(before(way[i]), before(way[i+1]), SEA + end, "land_dark");
  }
  mesh.face([rim[k], rim[l], inner[l], inner[k]].map(p => at(p, SEA)), "deep", {only: "near"});             // not higher than the sea: what floats is drawn over the foot of a wall
  mesh.face([outer[k], outer[l], b, a].map(p => at(p, SEA + .05)), "deep");
  const edge = p => at([p[0] + d[1]*.15, p[1] - d[0]*.15], SEA + .1); mesh.line([edge(a), edge(b)], "glacier", {only: "near", wall: [d[1], -d[0]], hide: 1.4});          // a pale water line, or black walls would run on into black water
}
/** The cliffs from far away: upright pipes two to three units wide, black and blue in turn all along a coast. The blue ones are wider, for the black ones melt into the sea, and widest where the
    coast looks to the right. */
function coasts(mesh, tiles) {
  const next = new Map();                                 // corner -> the shore that starts there; land lies to its left, so where it ends the next one starts
  for (const t of tiles) if (!t.level) t.nb.forEach((n, k) => { if (tiles[n].level) next.set(t.corners[k], {t, k}); });
  for (const first of next.keys()) {
    const coast = []; for (let u = first, s; (s = next.get(u)); u = s.t.corners[(s.k + 1) % s.t.corners.length]) {
      next.delete(u); const a = s.t.poly[s.k], b = s.t.poly[(s.k + 1) % s.t.poly.length], long = span(a, b), d = [(b[0] - a[0])/long, (b[1] - a[1])/long], east = d[0]*C30 + d[1]*S30;
      coast.push({...s, a, b, right: d[1]*C30 - d[0]*S30, n: Math.max(1, Math.round(long*Math.max(.5, Math.abs(east))/2.5)), long});
    }
    if (coast.reduce((n, s) => n + s.n, 0) % 2) coast.reduce((x, s) => s.long/s.n > x.long/x.n ? s : x).n++;                          // an even number closes the ring
    let dark = true;
    for (const {t, k, a, b, right, n} of coast) {
      const rnd = mulberry32(t.id*16 + k*2), pipes = []; for (let i = 0; i < n; i++, dark = !dark) pipes.push([(1 + (dark ? -1 : 1)*(.22 + .25*right))*(.85 + rnd()*.3), dark ? "land_dark" : "land_lit"]);
      const all = pipes.reduce((x, p) => x + p[0], 0); let u = 0; mesh.on(t);
      for (const [w, m] of pipes) { const p = lerp(a, b, u); u += w/all; const q = u > .9999 ? b : lerp(a, b, u); mesh.face([at(p, FOOT), at(q, FOOT), at(q, -.003), at(p, -.003)], m, {only: "far"}); }
    }
  }
}

// ---------------------------------------------------------------- bare land
const PLATE = 3.9, ROOM = 2.6;                            // plates are as wide as those of the sea; none shows closer to a town, a wood or the shore than ROOM
const FIELDS = 1/4, CRACKS = 1/25;                        // parts of the bare tiles: with clear ice, with a crevasse. Most of the land stays empty
const APART = 52;                                         // two crevasses are never closer
const SMALL = 6, LARGE = 14;                              // plates in a field of clear ice. The sky has the same colour: a larger one would look like a hole in the planet
const BESIDE = [[1, 0], [0, 1], [-1, 1], [-1, 0], [0, -1], [1, -1]];

/** How bare the wind keeps the ground in a direction, 0..1. */
const wind = u => noise3(mul(u, Planet.R/15), 5)*.8 + noise3(mul(u, Planet.R/4), 9)*.2;

/** A honeycomb around a point of tile t, its walls parallel to those of the tile. net(i, j) is a plate; beside it lie those that BESIDE tells. */
function honeycomb(t, x = 0, y = 0) {
  const turn = Math.atan2(t.poly[0][1] + t.poly[1][1], t.poly[0][0] + t.poly[1][0]), way = (a, r) => [r*Math.cos(turn + a*Math.PI/180), r*Math.sin(turn + a*Math.PI/180)];
  const a = way(0, PLATE), b = way(60, PLATE), rim = [30, 90, 150, 210, 270, 330].map(k => way(k, PLATE/Math.sqrt(3))), known = new Map();
  return (i, j) => {
    const key = i + "," + j; if (known.has(key)) return known.get(key);
    const m = [x + a[0]*i + b[0]*j, y + a[1]*i + b[1]*j], p = {i, j, u: lift(t, ...m), corners: rim.map(c => lift(t, m[0] + c[0], m[1] + c[1]))}; known.set(key, p); return p;
  };
}

Planet.land = (world, mesh) => {
  const {tiles} = world, open = t => t.kind === "land" && !t.gates.length, bare = tiles.filter(open), used = [];       // open: land without the light of an owner; used: directions where something lies already
  for (const t of tiles) if (!t.level) {
    mesh.on(t).face(inset(t.poly, -.02).map(p => at(p, 0)), "ice", {mid: [0, 0, 0]});                       // a hair wider than the tile, so that no gap can open above the cliffs
    t.nb.forEach((k, i) => { if (tiles[k].level) cliff(mesh, t, i); });
  }
  coasts(mesh, tiles);

  const under = (u, t) => { for (let q; (q = tileAt(tiles, u, t)) !== t;) t = q; return t; };               // the tile in a direction, found from one that is not far
  const away = (u, d) => { const c = Math.cos(d/Planet.R); return used.every(v => dot(u, v) < c); };
  /** Room around a direction: its distance from everything that is not bare land, 0..9. */
  const room = (u, near) => {
    const t = under(u, near); if (!open(t)) return 0;
    const p = flatten(t, u); let best = 9;
    t.nb.forEach((k, i) => {
      if (open(tiles[k])) return;
      const a = t.poly[i], b = t.poly[(i + 1) % t.poly.length], s = Math.max(0, Math.min(1, ((p[0] - a[0])*(b[0] - a[0]) + (p[1] - a[1])*(b[1] - a[1]))/span(a, b)**2)); best = Math.min(best, span(p, lerp(a, b, s)));
    });
    return best;
  };
  const swept = (u, t) => { const r = room(u, t); return r < ROOM ? 0 : wind(u) - .6*Math.max(0, 1 - (r - 2)/4); };
  const lay = (p, t, m, o = {show: "inner", only: "near"}) => { const id = mesh.id(); for (const [q, r] of split(tiles, p.corners, under(p.u, t))) mesh.on(q).face(r.map(c => at(c, .03)), m, {...o, id}); };
  const quiet = t => t.nb.every(k => tiles[k].kind !== "capital" && tiles[k].kind !== "town");                                              // not beside a town

  // The wind sweeps fields of clear ice: from the windiest places outwards, plate after plate, until enough tiles have some. Never a plate or two alone.
  const spots = [[0, 0], [5, 0], [2.5, 4.3], [-2.5, 4.3], [-5, 0], [-2.5, -4.3], [2.5, -4.3]], icy = new Set();
  const places = bare.map(t => spots.map(p => ({t, p, v: swept(lift(t, ...p), t)})).reduce((a, b) => b.v > a.v ? b : a)).sort((a, b) => b.v - a.v);
  for (const {t, p} of places) {
    if (icy.size >= bare.length*FIELDS) break; if (!away(lift(t, ...p), 16)) continue;
    const net = honeycomb(t, ...p), field = new Set([net(0, 0)]), rim = new Set(), size = SMALL + Math.floor(hash(t.id, 11)*(LARGE - SMALL + 1));
    const around = q => BESIDE.map(([i, j]) => net(q.i + i, q.j + j)), beside = q => around(q).filter(o => field.has(o)).length; for (const q of around(net(0, 0))) rim.add(q);
    while (field.size < size) {
      let next, best = .5; for (const q of rim) { q.v ??= swept(q.u, t); const n = beside(q), v = q.v + .07*n; if (q.v > .4 && v > best && (n > 1 || field.size < 2)) { best = v; next = q; } }
      if (!next) break; field.add(next); rim.delete(next); for (const q of around(next)) if (!field.has(q)) rim.add(q);
    }
    if (field.size < SMALL) continue;
    for (const q of field) { used.push(q.u); icy.add(under(q.u, t)); lay(q, t, "clear"); }
    const next = [...rim].filter(q => room(q.u, t) > ROOM && beside(q) === 2).sort((a, b) => hash(t.id, a.i, a.j) - hash(t.id, b.i, b.j))[0]; if (next) lay(next, t, "land_crust");          // on one side the joints go on for one plate, so that the ice does not stop like a carpet
  }

  /** Builds something on some of the bare tiles, never two of a kind close together; build(t) says whether it found room. */
  const some = (part, salt, build) => {
    const built = [], order = [...bare].sort((a, b) => hash(a.id, salt) - hash(b.id, salt));
    for (const t of order) if (built.length < part*bare.length && built.every(o => dot(o.c, t.c) < Math.cos(APART/Planet.R)) && build(t)) built.push(t);
  };
  // Here and there the ice is torn: a crooked line in the pale tone of the ice, as a dark one would look like a dead wire. It runs along joints, which turn by 60 degrees to the left or right, away from the viewer
  const cut = (u, v, t) => {                              // a line between two directions, cut where it crosses from one tile to the next: [[tile, from, to], ...]
    const a = under(lerp(u, v, .02), t), b = under(lerp(v, u, .02), a); if (a === b) return [[a, u, v]];
    const d = sub(a.c, b.c), s = dot(u, d), q = norm(lerp(u, v, s/(s - dot(v, d)))); return [[a, u, q], [b, q, v]];
  };
  some(CRACKS, 22, t => {
    const rnd = mulberry32(t.id*37), steps = 6 + Math.floor(rnd()*2), way = [];
    const ahead = Math.PI*(2/3 + (.2 + rnd()*.18)*(rnd() < .5 ? 1 : -1)), near = a => Math.cos(a - ahead);                                   // 2/3 pi is north; aslant it shows best
    const joints = t.poly.map((p, i, l) => Math.atan2(l[(i + 1) % l.length][1] - p[1], l[(i + 1) % l.length][0] - p[0])).sort((a, b) => near(b) - near(a)); let angle = joints[0], side = Math.sin(joints[1] - angle) > 0 ? 1 : -1, drift = 0;
    for (let n = 0, p = [-7*Math.cos(ahead), -7*Math.sin(ahead)]; n <= steps; n++) {
      const u = lift(t, ...p), s = pick(rnd, 1.9, 2.4, 3.4); if (room(u, t) > 3 && quiet(under(u, t)) && away(u, 9)) way.push(u); else if (way.length) break;
      p = [p[0] + s*Math.cos(angle), p[1] + s*Math.sin(angle)];
      if (rnd() < .3 && n > 1 && n < steps - 2 && drift !== side) drift += side; else side = -side;        // now and then twice to one side, the next time to the other
      angle += side*Math.PI/3;
    }
    if (way.length < 6) return false; used.push(...way);
    way.slice(1).forEach((v, i) => { for (const [q, a, b] of cut(way[i], v, t)) mesh.on(q).line([at(flatten(q, a), .05), at(flatten(q, b), .05)], "glacier", {only: "near", wall: [0, 0, 1]}); });    // seen almost edge-on it is left out, and from far away, where the lines between the tiles look the same
    return true;
  });
};
})();
