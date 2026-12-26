// woods.js: the woods. A floor of bare blue rock that runs on from tile to tile, and on it what nobody tends: bundles of pointed needles, black on the left, blue on the right, white only at the tip.
(() => {
const Planet = globalThis.Planet, {C30, S30, PX, PZ, TILE_R, add, sub, mul, lerp, dot, cross, hash, cells, flatten, clip, within, area} = Planet;
const STEPS = 6;                                                       // cells of the floor from the middle of one tile to the next: they are 3.3 units wide
const SHORE = .7, SLACK = -.1, RIM = 1.8;                              // so much snow stays at least between the floor and a cliff, and how much from far away; towards other land a cell may stick out by a hair
for (const [name, tone] of [["needle", "night"], ["needle_lit", "shade"], ["needle_cap", "snow"]]) Planet.mat(name, [tone, tone, tone, tone].join(" "), {loose: 1, needle: 1});          // the black side, the blue one, the white tip

/** The two woods of the tile kit: bundles of needles. First the leader, [right, down, height] in pixels of the main picture from the middle of the tile, then the lower ones close around it, measured from the leader.
    A fourth number: so far the foot of a needle stands further to the left than its point. In the kit a bundle turns with its tile, and what the leader hides comes out on another side. Here one always looks north, so all of
    them stand side by side, and always the right one before the left one, or the blue side of the left one would cover the black side of the right one. */
const CROWD = [
  [[9, -7, 19], [-3, -1, 15], [-6, 0, 11], [3, 3, 8]], [[-15, -7, 15], [3, 1, 11, 2], [-3, -1, 8]], [[18, 4, 14, 2], [-3, -1, 11], [3, 1, 7]], [[-3, 1, 13], [-6, 0, 9]], [[3, 9, 12], [-3, -1, 9], [3, 1, 7]],
  [[-12, 8, 12], [3, 1, 8]], [[0, -14, 9]], [[21, -7, 9]], [[-21, -1, 9]]];
const FALL = [
  [[-9, -7, 19], [3, 1, 14, 2], [-3, -1, 10], [6, 2, 15]], [[6, -8, 12], [-3, -1, 9], [3, 1, 7]], [[0, 2, 12], [3, 1, 9], [-3, -1, 7]], [[-21, 1, 13], [3, 1, 10]], [[-12, 10, 13], [3, 1, 9], [-3, -1, 10]],
  [[-15, 3, 8]], [[6, 12, 10], [-3, -1, 7]], [[0, 14, 7]], [[21, -3, 9], [-3, -1, 7]], [[15, -7, 7]], [[15, 1, 7]], [[18, 6, 7]]];
/** Where a bundle may go if its own place is no good: so far to the right and down, in the same pixels, the nearest first. */
const ASIDE = [[0, 0], [3, 0], [-3, 0], [0, 2], [0, -2], [5, 1], [-5, 1], [5, -1], [-5, -1], [7, 0], [-7, 0], [2, 4], [-2, 4], [2, -4], [-2, -4], [4, 5], [-4, 5], [4, -5], [-4, -5]];
const TOUCH = 6.5;                                                     // needles of two bundles that are closer than so many pixels touch each other

const FLAT = .57735, STEEP = PX/PZ;                                    // what the main picture shows of a length on the ground towards the viewer, and of a height
const compass = (east, north) => [east*C30 - north*S30, east*S30 + north*C30];                                  // -> x, y in the frame of a tile
const plan = (right, down) => compass(right*PX, -down*PX/FLAT), chart = ([x, y]) => [(x*C30 + y*S30)/PX, (x*S30 - y*C30)*FLAT/PX];          // pixels of the main picture -> x, y, and back
/** The same for a point in space: where a viewer south of tile t sees it, in pixels to the right of the middle of the tile and down. */
const seen = (t, p) => { const q = sub(p, mul(t.c, Planet.R)); return [dot(q, t.E)/PX, -(dot(q, t.N)*FLAT + dot(q, t.c)*STEEP)/PX]; };
const wood = t => t.kind === "forest", norm = a => mul(a, 1/Math.sqrt(dot(a, a)));          // norm: faster than the one in geo.js, and the floor has many corners

/** The cells of Planet.cells(8*STEPS) around the woods: { c, corners, on: the wood tiles under them, floor: whether a cell lies wholly on the woods }. The finer sphere cuts every flat triangle between the middles of three tiles
    into small ones and blows them up; to do this only where there is a wood takes a fifth of the time. */
function paving(tiles, ids) {
  const solid = cells(1).flatMap(t => t.corners), middles = {}, rows = {}, points = [], seen = new Set();
  const point = p => { p = {p, c: norm(p), corners: [], on: [], floor: true}; points.push(p); return p; };
  const middle = id => middles[id] ??= point(mul(tiles[id].c, 1/Math.max(...solid.map(n => dot(n, tiles[id].c)))));        // on the icosahedron from which the sphere was blown up
  const row = (a, b) => a > b ? [...row(b, a)].reverse() : rows[a + "-" + b] ??= Array.from({length: STEPS + 1}, (_, i) => i % STEPS ? point(lerp(middle(a).p, middle(b).p, i/STEPS)) : middle(i ? b : a));
  for (const a of ids) tiles[a].nb.forEach((b, k, nb) => {
    const c = nb[(k + 1) % nb.length], three = [a, b, c], key = [...three].sort().join(); if (seen.has(key)) return; seen.add(key);
    const ab = row(a, b), ac = row(a, c), bc = row(b, c), at = ab.map((p, i) => Array.from({length: STEPS + 1 - i}, (_, j) => !j ? p : !i ? ac[j] : i + j === STEPS ? bc[j] : point(add(p.p, sub(ac[j].p, ac[0].p)))));
    const corner = (p, q, r) => {
      const u = norm(cross(sub(q.c, p.c), sub(r.c, p.c))); let own = -2, other = -2, on = null;
      for (const id of three) { const t = tiles[id], d = dot(u, t.c); if (!wood(t)) other = Math.max(other, d + (t.level ? SHORE : SLACK)*.15/Planet.R); else if (d > own) { own = d; on = t; } }
      for (const v of [p, q, r]) { v.corners.push(u); if (own < other) v.floor = false; if (!v.on.includes(on)) v.on.push(on); }
    };
    for (let i = 0; i < STEPS; i++) for (let j = 0; i + j < STEPS; j++) { corner(at[i][j], at[i+1][j], at[i][j+1]); if (i + j < STEPS - 1) corner(at[i+1][j], at[i+1][j+1], at[i][j+1]); }
  });
  return points.filter(p => p.corners.length > 4);
}
/** Outline of a cell on tile t, counter-clockwise. */
function outline(t, cell) {
  const [x, y] = flatten(t, cell.c); return cell.corners.map(u => { const p = flatten(t, u); return [p, Math.atan2(p[1] - y, p[0] - x)]; }).sort((a, b) => a[1] - b[1]).map(q => q[0]);
}

/** The shape of a needle in pixels of the main picture: half its width at the foot and where its point begins, and how far down from its end it is white. */
const shape = n => n > 15 ? [3.4, 2.2, 6.4] : n > 12 ? [2.95, 2.1, 6.4] : [2.2, 2.1, 4.6], BLUNT = .6;          // BLUNT: so many pixels a point gets wider with every pixel down
/** One needle, n pixels high: the two front walls of a slim column, with one edge towards the viewer. The shaders set it upright and on whole pixels. [x, y]: the middle of its foot; white: whether its tip may be white; note: a number for the shaders, see Planet.woods. */
function needle(mesh, [x, y], n, lean = 0, white, note) {
  const [foot, tip, snow] = shape(n), out = foot*PX/C30, h = (n + .25)*PZ + out*Math.SQRT1_2;                     // the front edge stands lower on the screen than the middle of the foot, so it is higher
  const z = h - tip/BLUNT*PZ, s = h - snow*PZ, neck = tip + (foot - tip)*(z - s)/z, body = [[neck, s], [foot, 0], [0, 0], [0, s]], point = [[tip, z], [neck, s], [0, s], [0, h]];       // [pixels from the edge, height]
  const at = (u, z) => { const [i, j] = compass(u*PX*C30 - lean*PX*Math.max(0, 1 - z/s), Math.abs(u)*PX*S30 - out); return [x + i, y + j, z]; }, o = {id: note, mid: at(0, h - .8)};
  const left = p => mesh.face(p.map(([u, z]) => at(-u, z)), "needle", o), right = (p, m) => mesh.face(p.map(([u, z]) => at(u, z)).reverse(), m, o);
  if (lean) { left(body); left(point); } else left([[tip, z], [foot, 0], [0, 0], [0, h]]); right(body, "needle_lit"); right(point, white ? "needle_cap" : "needle_lit");
}

const SHADE = [.69, .44];                                              // a shadow falls so many pixels to the left and up for each pixel of height
const WIDE = 96, view = new Int16Array(WIDE*WIDE);                     // a small picture of a tile and its surroundings for judge()
/** Which needles may keep their white tip. No other one may cast its shadow on it, a viewer in the south must see most of it and of the black side beside it, and no other white tip may touch it, or there would be a fleck or a
    scribble. list: [{X, Y, n, high}], its place in pixels to the right and down, its height, and the same as it is seen. Sets white for the first `own` of them, and gone if next to nothing can be seen of one. */
function judge(list, own) {
  /** Goes through the pixels of a needle: see(place in the picture, part): 0 the black side and 1 the blue one of its body, 2 and 3 of its point. */
  const walk = ({X, Y, n, high}, see) => {
    const [foot, tip, snow] = shape(n), x0 = Math.round(X) + WIDE/2, y0 = Math.round(Y - high) + 60, rows = Math.round(high + foot*.67);
    for (let r = Math.max(0, 1 - y0); r < rows && y0 + r < WIDE; r++) {
      const d = r + 1.17, half = Math.min(d*BLUNT, tip + (foot - tip)*d/rows), part = d > snow ? 0 : 2, p = (y0 + r)*WIDE + x0;
      for (let c = 0; c + .5 < half; c++) { if (x0 - 1 - c > 0) see(p - 1 - c, part); if (x0 + c < WIDE - 1) see(p + c, part + 1); }
    }
  };
  view.fill(-1); for (const i of list.map((_, i) => i).sort((a, b) => list[a].Y - list[b].Y)) walk(list[i], (p, part) => { view[p] = i*4 + part; });
  const black = v => v >= 0 && !(v & 1), other = (v, i) => v >= 0 && (v & 3) === 3 && v >> 2 !== i ? 1 : 0;
  for (let i = 0; i < own; i++) {
    let body = 0, dark = 0, lit = 0, all = 0, close = 0;
    walk(list[i], (p, part) => {
      if (part === 3) all++; if (view[p] !== i*4 + part) return;
      if (part === 3) { lit++; close += other(view[p + 1], i) + other(view[p - WIDE], i); } else if (part === 2) dark++; else if (!part && (black(view[p - 1]) || black(view[p + 1]))) body++;
    });
    // one on the right may cast its shadow on the tip; one that stands before it on the left covers its black side with the own blue one as soon as the viewer looks from a little further aside
    const {X, Y, high} = list[i], spoils = o => { const x = o.X - X, y = o.Y - Y; return x > 1 ? Math.abs(y - SHADE[1]/SHADE[0]*x) < 2.4 && high + x/SHADE[0] < o.high + 1.5 : x < -.5 && x > -6 && y > 0 && o.high - y > high - 4; };
    list[i].white = !list.some(spoils) && lit > 2 && lit >= .8*all && dark >= .5*lit && close < .25*lit; list[i].gone = body + dark < 4;
  }
}
/** How badly a needle goes with those of other bundles: they touch, or one behind the other they look like one long pole, or the front one covers the black side of the other. near: X, Y and height of count others, one after the other. */
function clash(X, Y, high, near, count) {
  let bad = 0;
  for (let i = 0; i < 3*count; i += 3) {
    const x = X - near[i], y = Y - near[i + 1], beside = Math.abs(x), before = y > 0; if (beside > TOUCH) continue;
    const far = Math.sqrt(x*x + y*y/FLAT/FLAT), front = before ? high : near[i + 2], back = before ? near[i + 2] : high, gap = Math.abs(y) - front;          // gap: between the tip of the front one and the foot of the other
    if (far < TOUCH) bad += 30 + 10*(TOUCH - far); if (beside < 4.6 && gap < 3.5) bad += (beside < 2.6 ? 1.6 : before === x < 0 ? 1 : .1)*(4 + Math.max(0, Math.min(back, gap + back)));
  }
  return bad;
}
/** The place on tile t for a place in the kit's tile, turned by k sixths. No outline here is quite the hexagon of the kit; a place keeps its share of the way to the next two corners. null: a pentagon lacks one side. */
function place(t, right, down, k) {
  const [x, y] = plan(right, down), m = t.poly.length, angle = (Math.atan2(y, x)*3/Math.PI + 6) % 6, side = Math.floor(angle), rest = (angle - side)*Math.PI/3, r = Math.hypot(x, y)/TILE_R/C30, turned = (side + k) % 6; if (turned >= m) return null;
  const east = t.poly.reduce((a, p, i) => p[0] > t.poly[a][0] ? i : a, 0), p = t.poly[(east + turned) % m], q = t.poly[(east + turned + 1) % m], a = r*Math.sin(Math.PI/3 - rest), b = r*Math.sin(rest); return [p[0]*a + q[0]*b, p[1]*a + q[1]*b];
}

Planet.woods = (world, mesh) => {
  const {tiles} = world, zones = world.zones.filter(z => z.kind === "forest"), ids = zones.flatMap(z => z.tiles), sides = {}, ends = {}, number = {}, paved = {};
  for (const z of zones) { const id = mesh.id(); for (const t of z.tiles) number[t] = id; }
  // sides: the borders of a wood tile, [[tile behind it, x, y, c], ...]; x*p[0] + y*p[1] + c is how far a place lies inside. ends: those towards everything that is no wood.
  // From far away the floor fills the whole tile but for a straight rim above the cliffs: a rim of cells would tremble while the planet turns. A line on it
  // keeps it closed where it is seen flat, close up as well, or the snow there would be a row of white crumbs
  for (const id of ids) {
    const t = tiles[id]; let floor = t.wide; mesh.on(t); sides[id] = t.nb.map((k, i) => {
      const a = t.poly[i], b = t.poly[(i + 1) % t.poly.length], u = b[0] - a[0], v = b[1] - a[1], l = Math.sqrt(u*u + v*v), x = -v/l, y = u/l;
      if (tiles[k].level) {
        floor = clip(floor, [a[0] + x*RIM, a[1] + y*RIM], [b[0] + x*RIM, b[1] + y*RIM]); const edge = [a, b].map(p => [p[0] + x*.25, p[1] + y*.25, .05]);
        mesh.line(edge, "snow", {only: "far", wall: [0, 0, 1], hide: .6, whole: true}); mesh.line(edge, "snow", {only: "near", hide: 1.2, whole: true});
      }
      return [tiles[k], x, y, -x*a[0] - y*a[1]];
    });
    ends[id] = sides[id].filter(([n]) => !wood(n)); mesh.face(floor.map(p => [...p, .02]), "bare", {id: number[id], only: ends[id].length ? "far" : undefined});
  }
  for (const cell of paving(tiles, ids)) for (const t of cell.on) if (t && ends[t.id].length) {
    (paved[t.id] ??= []).push([...flatten(t, cell.c), cell.floor]); if (!cell.floor) continue;
    const whole = outline(t, cell), q = cell.on.length > 1 ? within(whole, t.wide) : whole; if (q.length > 2 && area(q) > .01) mesh.on(t).face(q.map(p => [...p, .02]), "bare", {id: number[t.id], only: "near"});
  }
  /** Whether the floor lies a step to the left and a step to the right of a place. */
  const under = (list, x, y) => { let best = 99, on = false; for (const c of list) { const u = x - c[0], v = y - c[1], d = u*u + v*v; if (d < best) { best = d; on = c[2]; } } return on; };
  const [i0, j0] = compass(.8, 0), floor = (t, [x, y]) => under(paved[t.id], x - i0, y - j0) && under(paved[t.id], x + i0, y + j0);

  // Each tile gets one of the two woods, turned by some sixths, so that no neighbour has the same: first all giants, then the other bundles around them
  const stand = new Map(ids.map(id => [id, []])), turns = {}, near = new Float32Array(3*400);          // stand: the needles of each tile. seat: the place of one beside the first of its bundle, in the steps of the tables, as one number
  const around = t => t.nb.flatMap(k => (stand.get(k) || []).map(q => { const [X, Y] = seen(t, q.foot); return {...q, X, Y, high: Y - seen(t, q.end)[1]}; })).filter(q => Math.abs(q.X) < 40 && Math.abs(q.Y) < 40);
  for (const giants of [true, false]) for (const id of ids) {
    const t = tiles[id], out = stand.get(id), others = around(t), taken = t.nb.filter(j => tiles[j].variant === t.variant).map(j => turns[j]), start = Math.floor(hash(id, 9)*6);
    turns[id] ??= [0, 1, 2, 3, 4, 5].map(k => (start + k) % 6).find(k => !taken.includes(k)) ?? start;
    const inside = (p, of = () => true) => { let d = 99; for (const [n, x, y, c] of ends[id]) if (of(n)) d = Math.min(d, x*p[0] + y*p[1] + c - (n.level ? .4 : 0)); return d; }, good = (p, d) => { const r = inside(p); return r > 4.5 || r > d && floor(t, p); };
    [CROWD, FALL][t.variant].forEach((bundle, b) => {
      const at = !b === giants && place(t, bundle[0][0], bundle[0][1], turns[id]); if (!at) return;
      const [X0, Y0] = chart(at), turned = hash(id, b, 3) < .5 ? 1 : -1; let count = 0, best = [], least = bundle[0][2]*1.6 + 8;          // least: if a bundle would do more harm than that, it is left out
      for (const l of [out, others]) for (const o of l) if (Math.abs(o.X - X0) < 20 && Math.abs(o.Y - Y0) < 30) { near[3*count] = o.X; near[3*count + 1] = o.Y; near[3*count++ + 2] = o.high; }
      for (const [i, j] of ASIDE) {
        let bad = Math.sqrt(i*i + j*j/FLAT/FLAT)*.6; if (bad >= least) break; const s = plan(i, j), o = [at[0] + s[0], at[1] + s[1]], some = []; if (!good(o, 1.4)) continue;
        for (const [e, [right, down, height, lean]] of bundle.entries()) {
          if (bad >= least) break; const w = e ? plan(right*turned, down*turned) : [0, 0], p = [o[0] + w[0], o[1] + w[1]], city = inside(p, n => n.kind === "capital"), n = Math.round(height*Math.min(1, .4 + .05*city));
          if (city < 3.5 || n < 5 || e && !good(p, 1)) { bad += e ? 2 : 99; continue; }          // beside a capital the wood is low, and it ends before its foot
          const [X, Y] = chart(p); bad += clash(X, Y, n, near, count); some.push({p, X, Y, n, high: n, lean: city > 9 ? lean : 0, seat: e ? right*turned/3 + 2 + 5*(down*turned + 3) : 17});
        }
        if (bad < least) { least = bad; best = some; }
      }
      out.push(...best);
    });
    mesh.on(t); for (const q of out) { q.foot = mesh.at(q.p); q.end = mesh.at([...q.p, q.n*PZ]); }
  }

  /** Where white ground begins behind a place for a viewer in the south: the way north through the wood, in eighths of a unit; 255: nowhere, or too far away to matter. The shaders take it for one tile wide. */
  const [i1, j1] = compass(0, 1), behind = (t, [x, y]) => {
    for (let hop = 0, way = 0; hop < 4 && way < 26; hop++) {
      let s = 99, n = null; for (const [next, a, b, c] of sides[t.id]) { const rise = a*i1 + b*j1, q = -(a*x + b*y + c)/rise; if (rise < -1e-9 && q < s) { s = q; n = next; } }
      way += s; if (n.level) return 255; if (!wood(n)) return Math.min(255, Math.round(Math.max(0, way - .8)*8));
      [x, y] = flatten(n, add(mul(t.c, Planet.R), add(mul(t.X, x + i1*(s + .01)), mul(t.Y, y + j1*(s + .01))))); t = n;
    }
    return 255;
  };
  /** Whether a needle stands right behind the giant of the next tile for a viewer who looks at that one: together they would be one long pole. Near the poles of the planet north is not the same for two tiles, so clash() does not see it. */
  const pole = (t, q) => t.nb.some(k => { const [g] = stand.get(k) || []; if (!g || g.n < 16) return false; const [X, Y] = seen(tiles[k], q.foot), up = g.Y - Y; return Math.abs(X - g.X) < 2.6 && up > 0 && up < g.n + 3.5 && up + q.n > 25; });
  // the number for the shaders: what behind() says, and from the ninth bit on the seat
  for (const [id, out] of stand) { const t = tiles[id]; judge([...out, ...around(t)], out.length); mesh.on(t); for (const q of out) if (!q.gone && !pole(t, q)) needle(mesh, q.p, q.n, q.lean, q.white, behind(t, q.p) | q.seat << 8); }
};
})();
