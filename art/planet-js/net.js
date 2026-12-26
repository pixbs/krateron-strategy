// net.js: the owners' light as one net in each realm: out of the capital, through the snow from tile to tile, always through the middle of a border, to the lights of every town and into the pans of every field.
(() => {
const Planet = globalThis.Planet, {C30, S30, mul, dot, lift, flatten} = Planet;
const LIE = .06;                                            // so high above the ground the light lies
const BARE = 1.25, YARD = 4.5, FIELD = 3;                   // open land costs more than own land; the lights of a town start in its yard, so far south of its middle; from a border into the pans of a field
const long = (x, y) => Math.sqrt(x*x + y*y), middle = (a, b) => [(a[0] + b[0])/2, (a[1] + b[1])/2], unit = p => { const l = long(p[0], p[1]); return [p[0]/l, p[1]/l]; }, compass = ([x, y]) => [x*C30 + y*S30, y*C30 - x*S30];      // frame of a tile -> east, north

/** A queue that gives the cheapest entry first. */
class Queue {
  constructor() { this.a = []; }
  push(cost, what) { const a = this.a; let i = a.push([cost, what]) - 1; while (i) { const p = (i - 1) >> 1; if (a[p][0] <= a[i][0]) break; [a[p], a[i]] = [a[i], a[p]]; i = p; } }
  pop() { const a = this.a, top = a[0], last = a.pop(); if (a.length) { a[0] = last; for (let i = 0;;) { let k = 2*i + 1; if (k >= a.length) break; if (k + 1 < a.length && a[k + 1][0] < a[k][0]) k++; if (a[i][0] <= a[k][0]) break; [a[i], a[k]] = [a[k], a[i]]; i = k; } } return top; }
}
/** Joins groups of places by short ways: the first group with the nearest other one, both with the next, and so on. beside(place) gives [[place, cost], ...]. Returns the steps: [[from, to], ...]. */
Planet.join = (groups, beside) => {
  if (!groups.length) return [];                              // SPIKE: a field without a base has no light
  const goal = new Map(), cost = new Map(), from = new Map(), open = new Queue(), steps = [], take = p => { cost.set(p, 0); from.delete(p); goal.delete(p); open.push(0, p); };
  groups.slice(1).forEach(g => g.forEach(p => goal.set(p, g))); groups[0].forEach(take);
  while (goal.size && open.a.length) {
    const [low, at] = open.pop(); if (low > cost.get(at)) continue;
    if (goal.has(at)) {                                     // the way back to what is joined already; from now on it belongs to it, and the search goes on from there
      const way = []; for (let p = at; from.has(p); p = from.get(p)) { steps.push([from.get(p), p]); way.push(p); } goal.get(at).forEach(take); way.forEach(take); continue;
    }
    for (const [q, c] of beside(at)) if (low + c < (cost.get(q) ?? Infinity) - 1e-9) { cost.set(q, low + c); from.set(q, at); open.push(low + c, q); }
  }
  return steps;                                             // what is not joined lies behind the sea or a wood
};

let gates = new Map();
/** The middle of border k of a tile, where light crosses it: { u: its direction, at: the point in space }. Both tiles get the very same one, so that no line jumps there. */
Planet.gate = (world, t, k) => {
  const n = world.tiles[t.nb[k]]; if (n.id < t.id) return Planet.gate(world, n, n.nb.indexOf(t.id));
  const key = t.id*1000 + n.id; if (!gates.has(key)) { const u = lift(t, ...middle(t.poly[k], t.poly[(k + 1) % t.poly.length])); gates.set(key, {u, at: mul(u, Planet.R/dot(u, t.c)*(1 + LIE/Planet.R))}); } return gates.get(key);
};
/** Lays a piece of the net between two points in space. o.only: 'near' or 'far'; o.pan: it ends in a pan. */
Planet.wire = (mesh, tile, a, b, o = {}) => { mesh.lines.push({a, b, colour: "faction", only: o.only, hide: o.hide ?? .4, tile: tile.id, s0: 0, s1: 0, flow: false, wall: tile.c, net: true, field: tile.kind === "field", owner: tile.owner || tile.light, pan: !!o.pan}); };
Planet.LIE = LIE;

/** Decides which borders the light crosses: t.gates, their numbers, and t.light, whose it is. The shortest net between the capital, the towns and the fields of a realm, over own land and, where there is none, over open land that no other realm uses; never
    through a wood, the sea or the land of others. Runs before anything is built, so that open land with light on it stays empty. */
Planet.plan = world => {
  const {tiles, zones, capitals} = world, hub = t => t.kind === "field" ? "field " + t.zone : "tile " + t.id; gates = new Map(); for (const t of tiles) { t.gates = []; t.light = 0; }
  capitals.forEach(id => {
    const owner = tiles[id].owner, realm = Planet.realm(tiles, id), open = t => realm.has(t.id) && t.kind !== "forest", places = new Map(), link = (a, b, c) => { for (const [p, q] of [[a, b], [b, a]]) { if (!places.has(p)) places.set(p, []); places.get(p).push([q, c]); } };
    for (const t of tiles) if (open(t)) t.nb.forEach((k, e) => {
      const n = tiles[k]; if (!open(n) || hub(n) === hub(t)) return; const [x, y] = compass(middle(t.poly[e], t.poly[(e + 1) % t.poly.length]));
      link(hub(t), Math.min(k, t.id) + " " + Math.max(k, t.id), t.kind === "land" ? BARE*long(x, y) : t.kind === "field" ? FIELD : long(x, y + YARD));
    });
    const groups = [[hub(tiles[id])], ...tiles.filter(t => t.kind === "town" && realm.has(t.id)).map(t => [hub(t)]), ...zones.flatMap((z, k) => z.kind === "field" && realm.has(z.tiles[0]) ? [["field " + k]] : [])];
    for (const step of Planet.join(groups, p => places.get(p) || [])) {
      const [place, border] = /^\d/.test(step[1]) ? step : [step[1], step[0]], [a, b] = border.split(" ").map(k => tiles[k]), t = hub(a) === place ? a : b, k = t.nb.indexOf(t === a ? b.id : a.id); if (!t.gates.includes(k)) t.gates.push(k); t.light = owner;
    }
  });
};

// ---------------------------------------------------------------- around the houses
const STEP = .4, SIDE = 66;                                 // the chart of a tile: its cells, how many of them
/** How a wire keeps away from the walls: side, depth: so far from what stands beside it, and before or behind it, for the ground is seen aslant; near: only so close to the foot of its light it may come nearer; lead: so far it runs straight on from there.
    In a town a pixel of snow lies between every wall and the wire, except at the foot. */
const KEEP = {town: {side: .95, depth: 1.3, near: 2.2, lead: 2}, capital: {side: .45, depth: .45, near: 1.3, lead: 3}, distant: {side: .45, depth: .45, near: 1.3, lead: 2}};
const BEND = 3, SHARP = 9, LIMIT = 38;                      // what a bend of 60 degrees costs, one of 120, and the longest way to the main light of a house, in units of length
const N = 14, SPAN = 2*N + 1, MOVE = [[1, 0], [0, 1], [-1, 1], [-1, 0], [0, -1], [1, -1]];          // places on a tile, one unit apart in six directions
/** A tile from above: which ground is built on or too close to it, and which lies hidden behind houses for a viewer in the south. solids: [[outline, height], ...]. */
function chart(solids, keep) {
  const high = new Float32Array(SIDE*SIDE), hidden = new Uint8Array(SIDE*SIDE), cell = v => Math.floor(v/STEP + SIDE/2), clamp = v => Math.max(0, Math.min(SIDE - 1, v));
  for (const [shape, h] of solids) {
    let p = shape.map(compass), turn = 0, x0 = 99, x1 = -99, y0 = 99, y1 = -99; const n = p.length;
    for (let i = 0; i < n; i++) { const a = p[i], b = p[(i + 1) % n]; turn += a[0]*b[1] - b[0]*a[1]; x0 = Math.min(x0, a[0]); x1 = Math.max(x1, a[0]); y0 = Math.min(y0, a[1]); y1 = Math.max(y1, a[1]); }
    if (Math.abs(turn) < .05) continue; if (turn < 0) p = p.reverse(); const side = new Float64Array(3*n);          // for every side x, y, c: x*u + y*v + c is above 0 for a point inside of it, or outside and too close
    for (let i = 0; i < n; i++) { const a = p[i], b = p[(i + 1) % n], l = long(b[0] - a[0], b[1] - a[1]) || 1, u = (b[0] - a[0])/l, v = (b[1] - a[1])/l; side[3*i] = -v; side[3*i + 1] = u; side[3*i + 2] = v*a[0] - u*a[1] + long(v*keep.side, u*keep.depth); }
    for (let j = clamp(cell(y0 - keep.depth)), e = clamp(cell(y1 + keep.depth)); j <= e; j++) for (let i = clamp(cell(x0 - keep.side)), f = clamp(cell(x1 + keep.side)); i <= f; i++) {
      if (high[j*SIDE + i] >= h) continue; const x = (i + .5 - SIDE/2)*STEP, y = (j + .5 - SIDE/2)*STEP; let k = 0; while (k < 3*n && side[k]*x + side[k + 1]*y + side[k + 2] > 0) k += 3; if (k === 3*n) high[j*SIDE + i] = h;
    }
  }
  for (let i = 0; i < SIDE; i++) for (let j = 0, cover = 0; j < SIDE; j++) { const h = high[j*SIDE + i]; cover = Math.max(h, cover - STEP*.7); hidden[j*SIDE + i] = !h && cover > .3 ? 1 : 0; }
  const at = p => { const [x, y] = compass(p); return clamp(cell(y))*SIDE + clamp(cell(x)); };
  return {built: p => high[at(p)] > 0, hidden: p => hidden[at(p)] > 0};
}
/** The ways of the light on a tile with houses: from the borders with light to the main light, only in the six directions of the tile, around every wall and rather not close to one or behind a house. The second way joins the first
    where that is shorter. foot: where the main light touches the ground, before a wall that looks south; keep: one of KEEP; from: the points on the borders. Gives for each of them its way, from the foot or
    from another way to the border, with its cost, or null if there is none that is short enough. */
function roads(t, map, foot, keep, from) {
  const angle = t.poly.map((a, i) => { const [x, y] = middle(a, t.poly[(i + 1) % t.poly.length]); return Math.atan2(y, x)*6; }), turn = Math.atan2(angle.reduce((s, a) => s + Math.sin(a), 0), angle.reduce((s, a) => s + Math.cos(a), 0))/6;
  const D = MOVE.map((_, k) => [Math.cos(turn + k*Math.PI/3), Math.sin(turn + k*Math.PI/3)]), point = (i, j) => [foot[0] + i*D[0][0] + j*D[1][0], foot[1] + i*D[0][1] + j*D[1][1]], cross = (a, b) => a[0]*b[1] - a[1]*b[0];
  const inside = p => t.poly.every((a, k) => { const b = t.poly[(k + 1) % t.poly.length], l = long(b[0] - a[0], b[1] - a[1]); return cross([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]])/l > .9; }), far = p => long(p[0] - foot[0], p[1] - foot[1]);
  const ground = new Float32Array(SPAN*SPAN), price = (i, j) => {          // what a step onto a place costs; 99: no way
    const k = (i + N)*SPAN + j + N; if (Math.abs(i) > N || Math.abs(j) > N) return 99; if (ground[k]) return ground[k]; const p = point(i, j), d = far(p); if (!inside(p) || d > keep.near && map.built(p)) return ground[k] = 99;
    return ground[k] = 1 + (map.hidden(p) ? .5 : 0) + (d > 3 && D.some(q => map.built([p[0] + q[0]*1.1, p[1] + q[1]*1.1])) ? .8 : 0);
  };
  const open = (p, q) => { const l = long(q[0] - p[0], q[1] - p[1]); for (let e = STEP; e < l; e += STEP) { const o = [p[0] + (q[0] - p[0])*e/l, p[1] + (q[1] - p[1])*e/l]; if (far(o) > keep.near && map.built(o)) return false; } return true; };
  const state = (i, j, d) => ((i + N)*SPAN + j + N)*6 + d, place = s => { const k = Math.floor(s/6); return [Math.floor(k/SPAN) - N, k % SPAN - N, s % 6]; }, found = from.map(() => null), starts = [];
  /** Spreads from some starts, [i, j, d, cost, the points before], and brings the cheapest way to one of the borders that have none. lean: so much a straight piece may differ from the six directions; more for the second way, which then can go on where the first one came from. */
  const spread = () => {
    const cost = new Float32Array(SPAN*SPAN*6).fill(1e9), before = new Int32Array(SPAN*SPAN*6).fill(-1), queue = [], lean = found.some(Boolean) ? .12 : .09, put = (s, c, b) => { if (c < cost[s] - 1e-4) { cost[s] = c; before[s] = b; (queue[Math.round(c*4)] ??= []).push(s); } }; let best = null;
    for (const [i, j, d, c] of starts) put(state(i, j, d), c, -1);
    for (let q = 0; q < queue.length && q < (best ? best.total : LIMIT)*4; q++) for (let n = 0; n < (queue[q]?.length || 0); n++) {
      const s = queue[q][n], c = cost[s]; if (Math.round(c*4) < q) continue; const [i, j, d] = place(s), p = point(i, j);
      from.forEach((m, k) => {                                // from here to the border: straight, or with one bend and then straight out through its middle
        if (found[k]) return; const across = unit(m), v = [m[0] - p[0], m[1] - p[1]], way = long(v[0], v[1]); let total, mid = null;
        if (way > 1.5 && Math.abs(cross(D[d], v)) < lean*way && D[d][0]*v[0] + D[d][1]*v[1] > 0) total = c + way;
        else { const w = cross(D[d], across); if (Math.abs(w) < .5) return; const sharp = D[d][0]*across[0] + D[d][1]*across[1] < .2; const x = cross(v, across)/w, y = cross(D[d], v)/w; if (x < 0 || y < 1) return; mid = [p[0] + D[d][0]*x, p[1] + D[d][1]*x]; total = c + x + y + (sharp ? SHARP : BEND) + (y < 2 ? 1 : 0); }
        if (total < (best ? best.total : LIMIT) && (mid ? open(p, mid) && open(mid, m) : open(p, m))) best = {total, s, mid, k};
      });
      for (const w of [0, 1, 5, 2, 4]) {                      // on, or a bend; after a bend at least two steps
        const e = (d + w) % 6, [x, y] = MOVE[e], a = price(i + x, j + y); if (a > 90 || !open(p, point(i + x, j + y))) continue; if (!w) { put(state(i + x, j + y, d), c + a, s); continue; }
        const b = price(i + 2*x, j + 2*y); if (b < 90) put(state(i + 2*x, j + 2*y, e), c + a + b + (w % 4 === 1 ? BEND : SHARP), s);
      }
    }
    if (!best) return false;
    const places = []; for (let s = best.s; s >= 0; s = before[s]) places.unshift(place(s)); const root = starts.find(q => q[0] === places[0][0] && q[1] === places[0][1] && q[2] === places[0][2]), way = [root[4]]; let last = null;
    for (const [i, j, d] of places) { const p = point(i, j); if (d === last) way[way.length - 1] = p; else if (p !== way[0] && long(p[0] - way[way.length - 1][0], p[1] - way[way.length - 1][1]) > 1e-6) way.push(p); last = way.length > 1 ? d : null; }
    if (best.mid) way.push(best.mid); way.push(from[best.k]); way.cost = best.total; found[best.k] = way;
    // the next one may join this way at any place, but not in its direction
    let [i, j] = places[0]; for (const [x, y, d] of places) for (let on = true; on;) { if (i !== x || j !== y) { i += MOVE[d][0]; j += MOVE[d][1]; } on = i !== x || j !== y; for (const w of [1, 2, 4, 5]) starts.push([i, j, (d + w) % 6, 1.5, point(i, j)]); }
    return true;
  };
  for (const down of [keep.lead, 1]) for (let d = 0; d < 6; d++) {
    if (D[d][0]*S30 - D[d][1]*C30 < (down > 1 ? .4 : -.2)) continue; let c = down > 1 ? 0 : 5; for (let n = 1; n <= down; n++) c += price(n*MOVE[d][0], n*MOVE[d][1]); if (c < 90 && open(foot, point(down*MOVE[d][0], down*MOVE[d][1]))) starts.push([down*MOVE[d][0], down*MOVE[d][1], d, c, foot]);
  }
  while (starts.length && found.some(f => !f) && spread());
  /** Light that crosses a town from side to side runs straight on, and a branch with one bend at most joins it with the main light. */
  const through = () => {
    const [a, b] = from; if (!b || a[0]*b[0] + a[1]*b[1] > -.85*long(a[0], a[1])*long(b[0], b[1]) || !open(a, b)) return null;
    const l = long(b[0] - a[0], b[1] - a[1]), e = [(b[0] - a[0])/l, (b[1] - a[1])/l]; let best = null; const meet = (p, v, cost, way) => {          // from p on into the direction v
      const w = cross(v, e), s = cross([a[0] - p[0], a[1] - p[1]], e)/w, q = [p[0] + v[0]*s, p[1] + v[1]*s], r = (q[0] - a[0])*e[0] + (q[1] - a[1])*e[1];
      if (Math.abs(w) > .5 && s > 1 && r > 1 && r < l - 1 && cost + s < (best ? best.cost : LIMIT) && open(p, q)) best = {cost: cost + s, r, way: [...way, q]};
    };
    for (let d = 0; d < 6; d++) if (D[d][0]*S30 - D[d][1]*C30 > .4) {
      meet(foot, D[d], 0, [foot]);
      for (let n = keep.lead; n < N; n++) { const p = point(n*MOVE[d][0], n*MOVE[d][1]); if (!inside(p) || !open(foot, p)) break; for (const w of [1, 5]) meet(p, D[(d + w) % 6], n + BEND, [foot, p]); }
    }
    return best && [Object.assign([...best.way, a], {cost: best.cost + best.r}), Object.assign([best.way[best.way.length - 1], b], {cost: l - best.r})];
  };
  const straight = keep === KEEP.town && through(), sum = ways => ways.reduce((s, w) => s + (w ? w.cost : 1e9), 0); return straight && sum(straight) < sum(found) ? straight : found;
}
/** The ways of the light on a tile with houses, as roads() finds them; also for tools/turns.mjs. only: 'near' or 'far'. t.lamps, from city.js, gives for both { feet: [[x, y], ...], solids }: where the lights of the houses touch the ground, the main one
    first; and what is built. */
Planet.ways = (world, t, only) => { const {feet, solids} = t.lamps[only], keep = KEEP[t.kind === "town" ? "town" : only === "near" ? "capital" : "distant"]; return roads(t, chart(solids, keep), feet[0], keep, t.gates.map(k => flatten(t, Planet.gate(world, t, k).u))); };
/** Lays the light on open land and on tiles with houses; in the fields it is laid together with their pans. In a town the light starts at the same place near and far, so there one wire is enough. */
Planet.net = (world, mesh) => {
  for (const t of world.tiles) if (t.gates.length && t.kind !== "field") mesh.keep("net " + world.n + " " + t.id + t.kind + t.variant + (t.owner || t.light) + " " + t.gates, () => {
    const doors = t.gates.map(k => Planet.gate(world, t, k)); mesh.on(t);
    if (t.kind === "land") { const hub = mesh.at([0, 0, LIE]); for (const d of doors) Planet.wire(mesh, t, d.at, hub); return; }
    if (t.lamps) for (const only of t.lamps.near === t.lamps.far ? ["near"] : ["near", "far"]) {
      const found = Planet.ways(world, t, only), space = new Map(), key = p => p[0].toFixed(4) + " " + p[1].toFixed(4), point = p => { const k = key(p); if (!space.has(k)) space.set(k, mesh.at([p[0], p[1], LIE])); return space.get(k); };
      found.forEach((way, i) => { if (way) space.set(key(way[way.length - 1]), doors[i].at); else { Planet.lost = (Planet.lost || 0) + 1; const [foot] = t.lamps[only].feet, p = flatten(t, doors[i].u); found[i] = [[foot[0], foot[1]], p]; space.set(key(p), doors[i].at); } });          // SPIKE: no way around the houses: straight on, and the houses hide it
      // where a way starts on another one, that one gets a point there, so that both share it
      const laid = found.filter(Boolean).flatMap(way => way.slice(1).map((p, i) => [way[i], p]));
      for (const way of found) if (way) for (let n = 0; n < laid.length; n++) { const [a, b] = laid[n], x = b[0] - a[0], y = b[1] - a[1], l = long(x, y), u = way[0][0] - a[0], v = way[0][1] - a[1], s = (u*x + v*y)/l; if (s > .01 && s < l - .01 && Math.abs(u*y - v*x)/l < .01) { laid.splice(n, 1, [a, way[0]], [way[0], b]); break; } }
      for (const [a, b] of laid) Planet.wire(mesh, t, point(a), point(b), t.lamps.near === t.lamps.far ? {} : {only});
    }
  });
};
})();
