// The planet for the pictures: states, the marks of the interface on its tiles, and where a tile lies in the picture. Uses the engine in ../planet-js as it is.
(() => {
const Planet = globalThis.Planet, {dot, direction, hash, inset, lerp, C30, ngon, mul, add, norm} = Planet, Z = .08, up = p => [p[0], p[1], Z], FLAT = {wall: [0, 0, 1], hide: 1.2}, len = (a, b) => Math.hypot(b[0] - a[0], b[1] - a[1]);
const loop = (mesh, poly, colour, o = {}) => mesh.line([...poly, poly[0]].map(up), colour, {...FLAT, ...o});
/** A line of a side: cut 0 to 3 times on every edge of a tile. One cut takes a quarter of the edge, two a sixth each, three an eighth each. */
const cutLine = (mesh, a, b, side, o = {}) => { const c = Kit.cuts(side), gap = [0, .25, .167, .125][c], one = (1 - c*gap)/(c + 1); for (let k = 0; k <= c; k++) { const s = k*(one + gap); mesh.line([up(lerp(a, b, s)), up(lerp(a, b, s + one))], "faction", {...FLAT, ...o}); } };
Planet.borders = (world, mesh) => {
  const {tiles} = world, {marks} = Planet.now(), px = 1/Planet.current.scale().ppu;
  for (const t of tiles) if (t.owner) {
    const n = t.nb.length, own = t.nb.map(k => !tiles[k].level && tiles[k].owner === t.owner); mesh.on(t);
    for (const D of marks.realm?.has(t.id) ? [.9, .9 + px, .9 + 2*px] : [.9]) { const inner = inset(t.poly, D); for (let k = 0; k < n; k++) if (!own[k]) {
      const a = t.poly[k], b = t.poly[(k + 1) % n], before = t.poly[(k + n - 1) % n], after = t.poly[(k + 2) % n];
      cutLine(mesh, own[(k + n - 1) % n] ? lerp(a, before, D/C30/len(a, before)) : inner[k], own[(k + 1) % n] ? lerp(b, after, D/C30/len(b, after)) : inner[(k + 1) % n], t.owner);
    } }
  }
};
/** chosen: a tile. ring: tiles where a tap does something. walk: own land a unit may walk to. side: whose colour the rings have. realm: tiles whose outline is thick. */
Planet.marks = (world, mesh, {chosen = -1, ring = [], walk = [], side = 1} = {}) => {
  const T = world.tiles, px = 1/Planet.current.scale().ppu;
  for (const i of ring) { mesh.on(T[i]); for (let k = 0; k <= 2; k += .5) loop(mesh, inset(T[i].poly, 1.9 + k*px*1.1), "faction", {owner: side}); }
  for (const i of walk) { mesh.on(T[i]); for (const r of [.4, .9, 1.4]) loop(mesh, ngon(6, r, 0, 0, 30), "shade"); }
  if (chosen >= 0) { mesh.on(T[chosen]); loop(mesh, inset(T[chosen].poly, 1.9), "night"); loop(mesh, inset(T[chosen].poly, 2.7), "night"); }
};
/** Where the head of a unit is: above the spot its feet stand on (units.js). */
const head = (t, unit, pose, spot, ppu) => { const kit = Planet.data["units-e-stacks.json"], [east, south] = kit.spots[t.kind], e = t.kind === "town" ? east*kit.yard[t.variant] : east, s = t.size, [x, y] = spot(new Planet.Mesh().on(t).at([(e*C30 + south*Planet.S30)*s, (e*Planet.S30 - south*C30)*s, 0])); return [x, y - kit[ppu >= kit.near_from ? "near" : "far"][unit - 1][pose][0].y]; };
// ---------------------------------------------------------------- states
const blank = n => Planet.sphere(n).map(t => ({c: t.c, nb: t.nb, land: false, cover: "none", owner: 0, unit: 0}));
/** Places are longitude and latitude; each takes the nearest free tile of land. */
const make = (n, D) => {
  const tiles = blank(n), done = new Set(), at = (lon, lat) => { const u = direction(lon, lat); let best = -1, d = -2; tiles.forEach((t, i) => { const e = dot(t.c, u); if (e > d && t.land && !done.has(i)) { d = e; best = i; } }); return best; };
  for (const [lon, lat, count] of D.land) { const u = direction(lon, lat); tiles.map((t, i) => [dot(t.c, u) + .1*hash(i, n), i]).sort((a, b) => b[0] - a[0]).slice(0, count).forEach(([, i]) => { tiles[i].land = true; }); }
  for (const [key, cover] of [["base", "base"], ["drill", "town"], ["panels", "field"], ["spires", "forest"], ["own", "none"]]) for (const [lon, lat, owner = 0, unit = 0, idle = 0] of D[key] || []) { const i = at(lon, lat); if (i < 0) continue; done.add(i); Object.assign(tiles[i], {cover, owner, unit, idle}); }
  if (D.all) for (const t of tiles) if (t.land) t.owner = D.all; return {n, start: D.start, tiles};
};
/** A level of levels.json on the sphere of the engine, whose tiles have another order: the one of the 120 ways to lay it on that shows the own base low and the rival high. */
const level = (id, change = {}) => {
  const L = LEVELS.find(l => l.id === id), codes = L.tiles.split(" ").flatMap(c => { const [, a, k] = /^(.*?)(?:\*(\d+))?$/.exec(c); return Array(+(k || 1)).fill(a); }), B = BOARDS[L.n].map(r => (Array.isArray(r) ? r : String(r).split(" ")).map(Number)), T = blank(L.n), N = T.map(t => t.nb), both = (g, a, b) => g[a].filter(k => g[b].includes(k));
  let best = null, score = -1e9; const first = B.findIndex(r => r.length === 5), next = B[first][0], third = both(B, first, next)[0];
  for (let p = 0; p < N.length; p++) if (N[p].length === 5) for (const q of N[p]) for (const r of both(N, p, q)) {
    const m = Array(B.length).fill(-1); m[first] = p; m[next] = q; m[third] = r; const todo = [[first, next], [first, third], [next, third]]; while (todo.length) { const [a, b] = todo.pop(), x = both(B, a, b), y = both(N, m[a], m[b]), i = x.findIndex(k => m[k] < 0); if (i < 0) continue; const known = m[x[1 - i]], to = y.find(k => k !== known); m[x[i]] = to; todo.push([a, x[i]], [b, x[i]]); }
    const lands = codes.map((c, i) => c === "~" ? null : m[i]).filter(i => i !== null), mid = norm(lands.map(i => T[i].c).reduce(add)), lat = i => Planet.lonlat(T[i].c)[1], tilt = Planet.lonlat(mid)[1], base = codes.findIndex(c => c.startsWith("RC")), foe = codes.findIndex(c => /^[YGB]C/.test(c)), near = codes.filter((c, i) => /R\w0?[pwk]/.test(c) && lat(m[i]) > lat(m[base]) && Math.abs(Planet.lonlat(T[m[i]].c)[0] - Planet.lonlat(T[m[base]].c)[0]) < 25).length, s = -Math.abs(tilt - 8) - 15*near + (foe < 0 ? -.5*lat(m[base]) : lat(m[foe]) - lat(m[base])); if (s > score) { score = s; best = {m, mid}; }
  }
  const COVER = {E: "none", F: "field", O: "forest", T: "town", C: "base"}; codes.forEach((c, i) => { if (c === "~") return; const [, o, k, u] = /^([.RYGB])([EFOTC])\d*(?:([pwk]).*)?$/.exec(c); Object.assign(T[best.m[i]], {land: true, cover: COVER[k], owner: ".RYGB".indexOf(o), unit: u ? "pwk".indexOf(u) + 1 : 0, idle: 0}); });
  const [lon, lat] = Planet.lonlat(best.mid), s = {n: L.n, start: {lon, lat}, tiles: T}; change.do?.(T, s); return s;
};
const realm = (state, id) => { const T = state.tiles, all = new Set([id]); for (const i of all) for (const k of T[i].nb) if (T[k].land && T[k].owner === T[id].owner) all.add(k); return all; };
/** The rules, as far as the pictures need them. */
const sums = (state, owner) => { const mine = state.tiles.filter(t => t.land && t.owner === owner), n = f => mine.filter(f).length, u = r => n(t => t.unit === r), drills = n(t => t.cover === "town"), panels = n(t => t.cover === "field"), land = state.tiles.filter(t => t.land).length; return {land, own: mine.length, units: n(t => t.unit), ready: n(t => t.unit && !t.idle), energy: n(t => t.cover === "none") + n(t => t.cover === "base") + 2*panels - u(1) - 2*u(2) - 2*u(3) - 3*drills, ore: n(t => t.cover === "base") + 2*drills - u(3), price: {unit: 1 + n(t => t.unit), panels: 1 + panels, drill: 2 + drills, rank2: 1 + u(2) + u(3), rank3: 2 + 2*u(3)}}; };
/** Up to 4 steps through own land, then one onto any other tile it may enter. walk: own tiles it may stop on. */
const reach = (state, id) => { const T = state.tiles, me = T[id], far = new Map([[id, 0]]), ring = new Set(), target = new Set(), need = new Map(), walk = new Set(); for (const [i, d] of far) for (const k of T[i].nb) { const t = T[k]; if (!t.land) continue; if (t.owner === me.owner) { if (d < 4 && !far.has(k)) { far.set(k, d + 1); if (!t.unit) walk.add(k); } continue; } const rank = Math.max(t.unit ? Math.min(3, t.unit + 1) : 1, ["town", "base"].includes(t.cover) ? 2 : 1); if (me.unit < rank) { if (me.nb.includes(k)) need.set(k, rank); continue; } ring.add(k); if (t.owner && (t.unit || t.cover === "base")) target.add(k); } return {ring: [...ring], target: [...target], need, walk: [...walk]}; };
// ---------------------------------------------------------------- the picture
const canvas = document.getElementById("planet"); let size = [0, 0];
/** Draws a planet and gives it as a Picture, with ids: the tile under each pixel, and at(tile, height): where it lies. sky: false leaves the sky out. */
const view = (w, h, {state, above = 0, below = 0, marks = {}, look = {}, time = 1, step = 0}) => {
  const e = Planet.current; e.pixel = 1; Planet.poses = Object.fromEntries(state.tiles.flatMap((t, i) => t.unit ? [[i, t.idle ? ["done", 0] : ["ready", step]]] : [])); const box = (a, b) => { canvas.style.width = a + "px"; canvas.style.height = b + "px"; size = [a, b]; };
  if (view.n !== state.n) { box(40, 40); e.insets = [0, 0]; Planet.setState(state); Planet.setMarks({}); Planet.show({zoom: 0, time}); e.step(99); view.n = state.n; }          // small first: the engine keeps which tiles are near from the planet before
  box(w, h); e.insets = [above, below]; Object.assign(e.view, state.start, {zoom: 0}, look); Planet.setState(state); Planet.setMarks(marks); Planet.show({time}); e.step(99); Planet.setMarks(marks); e.draw(); const a = e.art(), {ids} = e.map(), p = new Kit.Picture(w, h); p.t.set(a.data);
  const c = Planet.camera(e.view, w, h, {at: [0, 0]}, true, [above, below]), M = Planet.lens(c), spot = q => { const k = M[3]*q[0] + M[7]*q[1] + M[11]*q[2] + M[15], x = (M[0]*q[0] + M[4]*q[1] + M[8]*q[2] + M[12])/k, y = (M[1]*q[0] + M[5]*q[1] + M[9]*q[2] + M[13])/k; return [Math.round((x + 1)/2*w), Math.round((1 - y)/2*h)]; };
  const T = e.world.tiles; return Object.assign(p, {ids, spot, ppu: c.ppu, front: i => dot(T[i].c, c.toward), at: (i, up = 0) => spot(mul(T[i].c, Planet.R + up)), roof: i => { const [x] = spot(mul(T[i].c, Planet.R)); let y = 0; while (y < h && ![-6, -3, 0, 3, 6].some(d => ids[y*w + x + d] === i)) y++; return [x, y]; }, top: i => T[i].unit ? head(T[i], T[i].unit, state.tiles[i].idle ? "done" : "ready", spot, c.ppu) : null});
};
Object.assign(globalThis, {World: {make, level, realm, sums, reach, view}});
})();
