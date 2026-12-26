// fields.js: the owners' fields, terraces of hexagonal melt pans. Each field is one honeycomb whose rows run from west to east over all of its tiles.
(() => {
const Planet = globalThis.Planet, {PX, PZ, LIE, add, sub, mul, dot, norm, lerp, tileAt, flatten, split, mat} = Planet;
mat("melt", "night shade night shade", {rim: "snow glacier"});          // dark melt water in a pan with a rim of snow
mat("algae", "night shade shade glacier", {rim: "snow glacier"});       // pale growth in such a pan
mat("frost", "shade glacier glacier snow");                            // the wall of a terrace that is seen edge-on
const WIDE = 10*PX, ROW = 5*PX*Math.sqrt(3);                         // a pan is 10 pixels of the main picture wide, its rows lie 5 pixels apart
// Six rows that repeat, counted away from the viewer: their water, and how many pixels they rise. A block falls towards the viewer, so that its walls show, and stands free: the row
// behind its highest terrace stays snow, because pans there would be hidden up to their tips and look like dots.
const WATER = ["melt", "melt", "algae", "algae", null, "algae"], RISE = [0, 2, 2, 4, 0, 0];
const FAR = ["melt", "melt", "algae"], LARGE = 2;                    // far away: pans twice as large, three rows of them for the six. Smaller ones are no hexagons any more on a phone, only crumbs
// Corners of a pan, east and north of its middle. Side k runs from corner k to corner k + 1: west, front left, front right, east; the two at the back are never seen. BESIDE: the pan behind
// each side, so many places to the east and rows to the north.
const CORNERS = [150, 210, 270, 330, 30, 90].map(a => [Math.cos(a*Math.PI/180)*WIDE/Math.sqrt(3), Math.sin(a*Math.PI/180)*WIDE/Math.sqrt(3)]), BESIDE = [[-1, 0], [0, -1], [1, -1], [1, 0]];
const DIP = .65;                                                     // so far into its last pan a heater line goes
const AROUND = [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1], [1, -1], [-1, 1]];          // a pan and the six beside it
const key = (i, j) => i + " " + j, turn = (j, n) => (j % n + n) % n, long = (x, y) => Math.sqrt(x*x + y*y);

/** Gives a function: the tile of the field under a direction and how far it is from there to everything that is not field, in units: [tile, room]; null beside the field. */
function ground(world, zone) {
  const mine = new Set(zone.tiles), some = new Set(mine), edges = [];
  for (const id of zone.tiles) { const t = world.tiles[id]; t.nb.forEach((n, k) => { some.add(n); if (!mine.has(n)) edges.push([t, t.poly[k], t.poly[(k + 1) % t.poly.length]]); }); }
  const tiles = [...some].map(id => world.tiles[id]);
  return u => {
    const tile = tileAt(tiles, u); if (!mine.has(tile.id)) return null;
    let room = 99, at = null, p;
    for (const [t, a, b] of edges) {
      if (t !== at) { at = t; p = flatten(t, u); }
      const x = b[0] - a[0], y = b[1] - a[1], s = Math.max(0, Math.min(1, ((p[0] - a[0])*x + (p[1] - a[1])*y)/(x*x + y*y))); room = Math.min(room, Math.hypot(p[0] - a[0] - x*s, p[1] - a[1] - y*s));
    }
    return [tile, room];
  };
}
/** Gives a function: how far a point of the field, in units to the east and north of its middle, is from its outline; below 0 outside. */
function outline(world, zone) {
  const mine = new Set(zone.tiles), flat = u => { const k = Planet.R/dot(u, zone.c); return [dot(u, zone.E)*k, dot(u, zone.N)*k]; }, sides = zone.tiles.flatMap(id => { const t = world.tiles[id]; return t.nb.flatMap((n, k) => mine.has(n) ? [] : [[...flat(t.corners[k]), ...flat(t.corners[(k + 1) % t.corners.length])]]); });
  return (e, n) => {
    let far = 1e9, inside = false;
    for (const [a, b, c, d] of sides) { const x = c - a, y = d - b, s = Math.max(0, Math.min(1, ((e - a)*x + (n - b)*y)/(x*x + y*y))), u = e - a - x*s, v = n - b - y*s; far = Math.min(far, u*u + v*v); if (b > n !== d > n && e < a + x*(n - b)/y) inside = !inside; }
    return inside ? Math.sqrt(far) : -1;
  };
}
/** The pans of a honeycomb that lie wholly on the field, by their place: { i, j, east, north, tile, mid, corners }. size: 1, or more for larger pans;
    east, north: the middle of pan 0, 0; free: so far their middles stay away from the outline of the field; least: so many have to lie side by side. */
function comb(zone, under, size, east, north, free, least) {
  const at = (e, n) => norm(add(mul(zone.c, Planet.R), add(mul(zone.E, e), mul(zone.N, n)))), rows = Math.ceil(42/ROW/size), n = Math.ceil(42/WIDE/size), out = new Map();
  for (let j = -rows; j <= rows; j++) {
    let run = [];
    for (let k = -n; k <= n + 1; k++) {
      const i = k - Math.floor(j/2), e = east + (i + j/2)*WIDE*size, y = north + j*ROW*size, mid = at(e, y), g = k <= n && under(mid);
      if (g && g[1] > free) { run.push({i, j, east: e, north: y, tile: g[0], mid, corners: CORNERS.map(c => at(e + c[0]*size, y + c[1]*size))}); continue; }
      if (run.length >= least) for (const p of run) out.set(key(p.i, j), p);
      run = [];
    }
  }
  return out;
}

/** The owner's light in a field: a heater line along the front of every row that is heated, and the net that joins these lines with each other and with the borders through which light comes. It prefers to go down the field in one place.
    It runs between the pans, near and far, and wherever it goes the pans beside it stay on the ground: no terrace may hide it, from whatever side one looks. A line ends dipped into its last pan.
    rim: how far a point is from the end of the field; size, east, north as in comb; at: a point in the frame of the field -> direction; heated: tells whether a row has a line; only: 'near' or 'far'. */
function heat(world, mesh, zone, rim, pans, {size, east, north, at, heated, only}) {
  const {tiles} = world, own = zone.tiles.map(id => tiles[id]), W = WIDE*size, H = ROW*size, r = W/Math.sqrt(3), by = new Map(), cell = (i, j) => i + 128 + 256*(j + 128), high = c => by.get(c)?.high || 0;
  for (const p of pans.values()) by.set(cell(p.i, p.j), p);
  // every corner of the honeycomb is the front or the back corner of one pan, or of a place without a pan
  const front = (i, j) => 2*cell(i, j), back = (i, j) => 2*cell(i, j) + 1, corners = new Map(), known = new Map();
  /** A corner, or null too close to the end of the field. Those of a pan never are. */
  const corner = k => {
    let c = corners.get(k); if (c !== undefined) return c; const i = (k >> 1)%256 - 128, j = (k >> 9) - 128, d = k & 1 ? 1 : -1, e = east + (i + j/2)*W, n = north + j*H + d*r;
    const pan = by.has(cell(i, j)) || by.has(cell(i, j + d)) || by.has(cell(i - d, j + d)); c = pan || rim(e, n) > .4 ? {k, i, j, e, n, joints: 0, heights: []} : null; corners.set(k, c); return c;
  };
  /** The corners beside one: [[corner, the two places that meet at the side between them], ...]. Where a pan is missing there is also a way straight through. */
  const beside = k => {
    let out = known.get(k); if (out) return out; out = []; known.set(k, out); const {i, j} = corner(k), d = k & 1 ? 1 : -1, other = d > 0 ? front : back, add = (q, a, b) => { if (corner(q)) out.push([q, a, b]); }, ahead = cell(i, j + d), aside = cell(i - d, j + d);
    add(other(i, j + d), ahead, cell(i, j)); add(other(i - d, j + d), aside, cell(i, j)); add(other(i - d, j + 2*d), ahead, aside); if (!by.has(cell(i, j))) add(other(i, j)); return out;
  };
  const lit = new Map(), side = (a, b) => Math.min(a, b)*2e5 + Math.max(a, b), light = (a, b, heater) => { const k = side(a, b); if (lit.has(k)) return; const [, c, d] = beside(a).find(q => q[0] === b); lit.set(k, {a, b, c, d, heater}); corner(a).joints++; corner(b).joints++; };
  const warm = [...pans.values()].filter(p => heated(p.j)).sort((a, b) => a.j - b.j || a.i - b.i), runs = []; for (const p of warm) { const run = runs[runs.length - 1], q = run?.[run.length - 1]; if (q && q.j === p.j && q.i === p.i - 1) run.push(p); else runs.push([p]); }
  const lines = runs.map(run => {
    const line = run.flatMap((p, n) => n ? [back(p.i, p.j - 1), front(p.i, p.j)] : [front(p.i, p.j)]).filter(corner); for (let n = 1; n < line.length; n++) light(line[n-1], line[n], true); return line;
  });

  // the borders with light, numbers below 0: from there to a corner close by, rather straight on, over snow
  const flat = u => { const k = Planet.R/dot(u, zone.c); return [dot(u, zone.E)*k, dot(u, zone.N)*k]; };
  const doors = own.flatMap(tile => tile.gates.map(g => ({tile, home: tiles[tile.nb[g]].kind === "capital", ...Planet.gate(world, tile, g)}))), next = new Map();
  doors.forEach((d, n) => {
    const [e, m] = flat(d.u), [x, y] = flat(d.tile.c).map((v, i) => v - [e, m][i]), l = long(x, y), j0 = Math.round((m - north)/H), i0 = Math.round((e - east)/W - j0/2), all = []; d.e = e; d.n = m; d.ends = [];
    for (let j = j0 - 3; j <= j0 + 3; j++) for (let i = i0 - 4; i <= i0 + 4; i++) for (const k of [front(i, j), back(i, j)]) {
      const c = corner(k); if (!c) continue; const u = c.e - e, v = c.n - m, way = long(u, v), cos = (u*x + v*y)/way/l; if (way < 2.4*r && cos > .4) all.push([k, 1.1*way + 1.5*(1 - cos), u, v]);
    }
    const free = ([, , u, v]) => [.25, .5, .75, 1].every(s => { const a = e + u*s, b = m + v*s, j = Math.round((b - north)/H), i = Math.round((a - east)/W - j/2); for (const [k, l] of AROUND) { const p = by.get(cell(i + k, j + l)); if (p && long(p.east - a, p.north - b) < r*.86 - .05) return false; } return true; }); let left = 4;
    for (const q of all.sort((a, b) => a[1] - b[1])) if (left && free(q)) { left--; for (const [a, b] of [[-1 - n, q[0]], [q[0], -1 - n]]) { if (!next.has(a)) next.set(a, []); next.get(a).push([b, q[1]]); } }
  });
  // where most of the lines have a pan, there the light goes down the field. A step to the side costs more than its length, a way beside a terrace as well
  const span = runs.map(run => [run[0].east, run[run.length - 1].east]), home = (doors.find(d => d.home) || doors[0])?.e || 0; let trunk = 0, best = -1;
  for (const p of warm) { const v = span.filter(([a, b]) => p.east >= a && p.east <= b).length - Math.abs(p.east - home)*.01; if (v > best) { best = v; trunk = p.east; } }
  const ways = k => k < 0 ? next.get(k) || [] : [...beside(k).map(([q, c, d]) => { const a = corner(k), b = corner(q); return [q, long(a.e - b.e, a.n - b.n)*(1 + .02*Math.abs((a.e + b.e)/2 - trunk)) + .6*((high(c) > 0) + (high(d) > 0))]; }), ...(next.get(k) || [])];
  for (const [a, b] of Planet.join([...lines.sort((a, b) => b.length - a.length), ...doors.map((d, n) => [-1 - n])], ways)) if (a < 0 || b < 0) { doors[-1 - Math.min(a, b)].ends.push(Math.max(a, b)); corner(Math.max(a, b)).joints++; } else light(a, b);

  // the light lies on the ground: pans beside it come down, and pans that would hide it as far as needed. A way from west to east is hidden from end to end, so there even a viewer who looks at a flat angle has to see it
  const raised = [...pans.values()].filter(p => p.high > 0), clear = (e, n, long, wide) => { for (const p of raised) { const d = n - p.north; while (p.high > .01 && d > 0 && d < r + long*p.high + .4 && Math.abs(e - p.east) < W/2 + wide*d) p.high = Math.max(0, p.high - 2*PZ); } };
  const aslant = new Map(); for (const {a, b, heater} of lit.values()) if (!heater && Math.abs(corner(a).e - corner(b).e) > .1) for (const k of [a, b]) aslant.set(k, (aslant.get(k) || 0) + 1);
  for (const {a, b, c, d, heater} of lit.values()) if (!heater) {
    for (const q of [c, d]) if (by.has(q)) by.get(q).high = 0; const p = corner(a), q = corner(b), east = Math.abs(p.e - q.e) > .1 && (aslant.get(a) > 1 || aslant.get(b) > 1);
    for (const s of [0, .5, 1]) clear(p.e + (q.e - p.e)*s, p.n + (q.n - p.n)*s, east ? 3.4 : 1.6, east ? .1 : .4);
  }
  for (const d of doors) for (const k of d.ends) { const c = corner(k); for (let s = 0; s <= 1; s += .2) clear(d.e + (c.e - d.e)*s, d.n + (c.n - d.n)*s, 1.6, .4); }
  for (const p of raised) if (p.high) { let n = 1; for (const w of [-1, 1]) for (let i = p.i + w; high(cell(i, p.j)); i += w) n++; if (n < 3) p.low = true; } for (const p of raised) if (p.low) p.high = 0;
  // where a wire joins close to the end of a line, the line ends there
  for (const line of lines) for (const way of [line, [...line].reverse()]) { const n = [0, 1, 2].find(n => corner(way[n])?.joints > (n ? 2 : 1)); if (n) for (let i = 0; i < n; i++) { lit.delete(side(way[i], way[i + 1])); corner(way[i]).joints--; corner(way[i + 1]).joints--; } }

  // draw it
  const point = (u, t, z) => mul(u, Planet.R/dot(u, t.c)*(1 + (z + LIE)/Planet.R)), place = k => { const c = corner(k); if (!c.u) { c.u = at(c.e, c.n); c.tile = tileAt(own, c.u); c.at = new Map(); } return c; };
  const spot = (c, z) => { const k = Math.round(z*1000); if (!c.at.has(k)) { c.at.set(k, point(c.u, c.tile, z)); c.heights.push(z); } return c.at.get(k); };
  const lay = (u, a, v, b, by, z, o) => {                     // a straight piece between two directions, cut where it crosses from one tile to the next
    const s = tileAt(tiles, lerp(u, v, .02), by), t = tileAt(tiles, lerp(v, u, .02), by); if (s === t) return Planet.wire(mesh, s, a, b, {only, ...o});
    const d = sub(s.c, t.c), f = dot(u, d), q = norm(lerp(u, v, f/(f - dot(v, d)))), m = point(q, s, z); Planet.wire(mesh, s, a, m, {only}); Planet.wire(mesh, t, m, b, {only, ...o});
  };
  for (const {a, b, c, d} of lit.values()) {
    const p = place(a), q = place(b), z = Math.max(high(c), high(d)); lay(p.u, spot(p, z), q.u, spot(q, z), p.tile, z);
  }
  for (const d of doors) for (const k of d.ends) { const c = place(k); lay(d.u, d.at, c.u, spot(c, 0), d.tile, 0); }
  for (const run of runs) for (const p of new Set([run[0], run[run.length - 1]])) { const c = place(front(p.i, p.j)), u = norm(lerp(c.u, p.mid, DIP)), t = tileAt(tiles, u, p.tile); if (c.joints === 1) lay(c.u, spot(c, p.high), u, point(u, t, p.high), c.tile, p.high, {pan: true}); }
  for (const c of corners.values()) if (c?.heights.length > 1) { const z = c.heights.sort((a, b) => a - b); for (let n = 1; n < z.length; n++) Planet.wire(mesh, c.tile, spot(c, z[n-1]), spot(c, z[n]), {only}); }       // up the step of a terrace
}

Planet.fields = (world, mesh) => {
  const tiles = world.tiles;
  /** The point of tile t under a direction, raised to height z straight away from the middle of the planet: so raised pans meet at the crease between two tiles, too. */
  const lift = (t, u, z) => { const p = flatten(t, u), k = 1 + z/Planet.R; return [p[0]*k, p[1]*k, z]; };
  /** Cuts a straight line of a pan where it crosses from one tile to the next: [[tile, from, to], ...]. */
  const cut = (p, u, v) => {
    const a = tileAt(tiles, lerp(u, v, .02), p.tile), b = tileAt(tiles, lerp(v, u, .02), p.tile); if (a === b) return [[a, u, v]];
    const d = sub(a.c, b.c), s = dot(u, d), q = norm(lerp(u, v, s/(s - dot(v, d)))); return [[a, u, q], [b, q, v]];
  };
  /** The top of a pan. Its pieces on two tiles share one number and one light. */
  const top = (p, z, water, only) => {
    const id = mesh.id(), k = 1 + z/Planet.R;
    for (const [t, poly] of split(tiles, p.corners, p.tile)) mesh.on(t).face(poly.map(q => [q[0]*k, q[1]*k, z]), water, {id, only, mid: lift(t, p.mid, z)});
  };
  for (const zone of world.zones) if (zone.kind === "field") mesh.keep("field " + world.n + " " + zone.owner + zone.tiles.map(i => " " + i + ":" + tiles[i].gates).join(""), () => {
    const under = ground(world, zone), rim = outline(world, zone), near = comb(zone, under, 1, 0, 0, 2.7, 3);
    // the six rows begin where the line gets long and the snow takes little
    const gain = first => { let sum = 0; for (const {i, j} of near.values()) { const r = turn(j - first, 6); sum += r === 1 ? near.has(key(i, j - 1)) + near.has(key(i + 1, j - 1)) : r === 4 ? -1 : 0; } return sum; };
    const first = [0, 1, 2, 3, 4, 5].reduce((a, b) => gain(b) > gain(a) ? b : a), row = p => turn(p.j - first, 6);
    for (const [k, p] of near) if (WATER[row(p)]) p.high = RISE[row(p)]*PZ; else near.delete(k);
    const at = (e, n) => norm(add(mul(zone.c, Planet.R), add(mul(zone.E, e), mul(zone.N, n)))); heat(world, mesh, zone, rim, near, {size: 1, east: 0, north: 0, at, heated: j => turn(j - first, 6) === 1, only: "near"});          // first of all, because it lowers pans
    const high = (p, k) => near.get(key(p.i + BESIDE[k][0], p.j + BESIDE[k][1]))?.high;
    for (const p of near.values()) {
      top(p, p.high || .03, WATER[row(p)], "near");
      // walls, only where the ground or a lower pan lies before them. Beside the way of the light they are seen edge-on: snow, for a dark wall would only be a tick between two pans
      for (let k = 0; k < 4; k++) {
        const next = high(p, k), foot = next ?? 0; if (foot >= p.high) continue;
        for (const [t, u, v] of cut(p, p.corners[k], p.corners[k + 1])) mesh.on(t).face([lift(t, u, foot), lift(t, v, foot), lift(t, v, p.high), lift(t, u, p.high)], next === 0 && k%3 === 0 ? "frost" : "rock", {only: "near"});
      }
    }
    // far away: flush, and moved sideways to where most of the large pans find room; their line lies where the near one does
    const low = (first + .5 - LARGE/2)*ROW;
    const [far, east] = [0, 1, 2, 3, 4, 5, 6, 7].map(k => [comb(zone, under, LARGE, k*WIDE*LARGE/8, low, 2.05*LARGE, 2), k*WIDE*LARGE/8]).reduce((a, b) => b[0].size > a[0].size ? b : a);
    for (const p of far.values()) { p.high = 0; top(p, .03, FAR[turn(p.j, FAR.length)], "far"); }
    heat(world, mesh, zone, rim, far, {size: LARGE, east, north: low, at, heated: j => turn(j, FAR.length) === 1, only: "far"});
  });
};
})();
