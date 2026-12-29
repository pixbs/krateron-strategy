// Draws one tower as hard pixel art: a depth buffer, one flat tone for each pixel, then lines one pixel wide. It is ../../page/draw.js with parts that move: pose().
// The rules are those of draw() and last() in ../../style.py. Runs in the browser and in Node.
export const W = 88, H = 104, CX = 44, CY = 62, FRONT = { yaw: 30, pitch: 35.264 };
const PPU = 16 / 6, MID = 4.4, FAR = 1e3;           // the axis of the model stands at column CX; the tether is the tallest, so more room above than below
const SUN = 320, SPAN = 46, SUN_TURN = -48, SUN_HEIGHT = 50;         // depth picture from the sun: pixels, units across, degrees to the right of the viewer, elevation
const NIGHT = 0, SHADE = 1, GLACIER = 2, SNOW = 3, OWNER = 13, N = W * H, rad = Math.PI / 180;
const WALLS = [-90, -30, 30, 90, 150, 210].map(a => [Math.cos(a * rad), Math.sin(a * rad)]);
const FLAT = 1, TRACE = 2, SHOW = 4, OPEN = 8, LIGHT = 16, STONE = 32;
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

export class Capital {
  constructor(data) {
    this.d = data; const { v, t } = data, n = this.n = t.length / 3;
    this.v = new Float64Array(v); this.lines = data.lines; this.normal = new Float64Array(n * 3); this.pts = new Float64Array(v.length); this.sunPts = new Float64Array(v.length);
    this.normals();
    this.count = data.f.reduce((a, b) => Math.max(a, b), 0) + 1;
    this.depth = new Float64Array(N); this.tri = new Int32Array(N); this.sun = new Float32Array(SUN * SUN); this.sunYaw = null;
    this.red = new Set(data.red.map(([a, b]) => pair(a, b))); this.id = {}; data.mats.forEach((m, i) => this.id[m.name] = i);
    if (data.motion) this.pose(0);
  }

  // Moves the turning parts: `at` runs from 0 to 1 for one loop.
  pose(at) {
    const { v, t, part, motion: { centre: c, groups }, lines } = this.d, turns = {};
    for (const [g, list] of Object.entries(groups)) turns[g] = list.map(([k, rounds, start, swing, hinge]) => {   // a turn about the axis k; with a swing: so many degrees to and fro; hinge: a point of the axis, if it does not run through the centre; k = "lift": up by so much, or along a vector, and back again
      const a = (at * rounds * 360 + start) * rad; if (k === "lift") return [k, (Array.isArray(swing) ? swing : [0, 0, swing]).map(v => v * (.5 - .5 * Math.cos(a)))]; const b = swing ? swing * rad * Math.sin(a) : a; return [k, Math.cos(b), Math.sin(b), hinge]; });
    const spin = (g, p, way) => { for (const [k, cos, sin, h] of turns[g]) { if (k === "lift") { if (!way) p = p.map((v, i) => v + cos[i]); continue; } if (h && !way) p = p.map((v, i) => v - h[i]); const d = dot(k, p) * (1 - cos); p = [p[0] * cos + (k[1] * p[2] - k[2] * p[1]) * sin + k[0] * d, p[1] * cos + (k[2] * p[0] - k[0] * p[2]) * sin + k[1] * d, p[2] * cos + (k[0] * p[1] - k[1] * p[0]) * sin + k[2] * d]; if (h && !way) p = p.map((v, i) => v + h[i]); } return p; };
    const move = (g, p) => spin(g, [p[0] - c[0], p[1] - c[1], p[2] - c[2]]).map((q, i) => q + c[i]);
    if (!this.moved) { this.moved = new Map(); t.forEach((q, i) => { if (part[i / 3 | 0]) this.moved.set(q, part[i / 3 | 0]); }); }
    for (const [q, g] of this.moved) { const p = move(g, [v[q * 3], v[q * 3 + 1], v[q * 3 + 2]]); this.v[q * 3] = p[0]; this.v[q * 3 + 1] = p[1]; this.v[q * 3 + 2] = p[2]; }
    const end = (g, p) => g ? move(g, p) : p;                           // a cable has a group for each of its points: it stays taut between what moves and what stands
    this.lines = lines.map(l => Array.isArray(l[6]) ? [l[0].map((p, i) => end(l[6][i], p)), ...l.slice(1)] : l[6] ? [l[0].map(p => move(l[6], p)), ...l.slice(1, 5), l[5] && spin(l[6], l[5], true), l[6], l[7]] : l);
    this.normals(); this.sunYaw = null;
  }
  normals() {
    const { v } = this, { t } = this.d;
    for (let i = 0; i < this.n; i++) {
      const a = t[i * 3] * 3, b = t[i * 3 + 1] * 3, c = t[i * 3 + 2] * 3;
      const p = [v[b] - v[a], v[b + 1] - v[a + 1], v[b + 2] - v[a + 2]], q = [v[c] - v[a], v[c + 1] - v[a + 1], v[c + 2] - v[a + 2]];
      const m = [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]], l = Math.hypot(...m) || 1;
      for (let k = 0; k < 3; k++) this.normal[i * 3 + k] = m[k] / l;
    }
  }

  // Palette index of every pixel for a view, in degrees.
  draw(yaw, pitch) {
    const d = this.d, y = yaw * rad, p = pitch * rad, id = this.id, mats = d.mats;
    const r = [Math.cos(y), Math.sin(y), 0], t = [Math.sin(y) * Math.cos(p), -Math.cos(y) * Math.cos(p), Math.sin(p)];
    const u = [t[1] * r[2] - t[2] * r[1], t[2] * r[0] - t[0] * r[2], t[0] * r[1] - t[1] * r[0]];
    const put = (q, z = q[2] - MID) => [(q[0] * r[0] + q[1] * r[1]) * PPU + CX, CY - (q[0] * u[0] + q[1] * u[1] + z * u[2]) * PPU, 120 - q[0] * t[0] - q[1] * t[1] - z * t[2]];
    project(this.v, this.pts, put); this.depth.fill(FAR); this.tri.fill(-1); raster(d.t, this.pts, this.depth, this.tri, W, H);
    this.light(yaw);

    // ---- what each pixel shows
    const { depth, tri, normal } = this, s = this.sunDir;
    const out = new Uint8Array(N).fill(GLACIER), F = new Int32Array(N).fill(-1), M = new Int32Array(N).fill(-1), Z = new Float64Array(N);
    const bits = new Uint8Array(N), up = new Uint8Array(N), wall = new Uint8Array(N), right = new Uint8Array(N), lit = new Uint8Array(N), free = new Uint8Array(N), show = new Uint8Array(N), nz = new Float64Array(N);
    const eye = [t[0], t[1]];
    for (let i = 0; i < N; i++) {
      const k = tri[i]; if (k < 0) continue;
      let m = [normal[k * 3], normal[k * 3 + 1], normal[k * 3 + 2]]; if (dot(m, t) < 0) m = m.map(v => -v);
      const X = (i % W + .5 - CX) / PPU, Y = (CY - (i / W | 0) - .5) / PPU, D = 120 - depth[i];
      const P = [0, 1, 2].map(j => X * r[j] + Y * u[j] + D * t[j] + (j === 2 ? MID : 0));
      F[i] = d.f[k]; M[i] = d.m[k]; bits[i] = d.g[k]; Z[i] = P[2]; nz[i] = m[2]; up[i] = m[2] > .8; wall[i] = Math.abs(m[2]) <= .3; right[i] = dot(m, r) > .1;
      const ndl = dot(m, s); free[i] = m[2] <= .3 || ndl <= 0 || this.sees(P, m, ndl); lit[i] = free[i] && ndl > .1;
      const c = d.c[k]; show[i] = (bits[i] & SHOW) && !(c >= 0 && t[2] < .9 && d.cells[c][0] * eye[0] + d.cells[c][1] * eye[1] < .5);
    }
    const is = (i, b) => (bits[i] & b) > 0, flat = i => is(i, FLAT), stone = i => is(i, STONE), of = (i, ...names) => M[i] >= 0 && names.some(q => id[q] === M[i]);
    const loose = i => stone(i) && mats[M[i]].loose, soft = i => mats[M[i]].soft, roof = i => flat(i) && !soft(i) && !is(i, TRACE), ground = i => flat(i) && !roof(i);
    const share = (want, value) => {                                   // for each top: whether more than half of its pixels have the value
      const all = new Int32Array(this.count), yes = new Int32Array(this.count);
      for (let i = 0; i < N; i++) if (want(i)) { all[F[i]]++; yes[F[i]] += value[i]; }
      return i => yes[F[i]] > all[F[i]] * .5;
    };

    // ---- one tone for each top and each wall
    for (const q of [roof, i => loose(i) && up[i]]) { const most = share(q, lit), next = []; for (let i = 0; i < N; i++) if (q(i)) next.push(i, most(i)); for (let j = 0; j < next.length; j += 2) lit[next[j]] = next[j + 1]; }
    const plain = lit.slice(), vote = (x, yy) => { const i = yy * W + x; return x < 0 || yy < 0 || x >= W || yy >= H || !ground(i) ? 0 : plain[i] ? 1 : -1; };
    for (let i = 0; i < N; i++) if (ground(i)) { const x = i % W, yy = i / W | 0, v = vote(x - 1, yy) + vote(x + 1, yy) + vote(x, yy - 1) + vote(x, yy + 1); if (v >= 3) lit[i] = 1; else if (v <= -3) lit[i] = 0; }
    const slope = i => stone(i) && nz[i] > .3 && !up[i], open = share(slope, free), l = Math.hypot(t[0], t[1]);
    const front = [t[0] / l * .743 + r[0] * .669, t[1] / l * .743 + r[1] * .669];
    for (let i = 0; i < N; i++) {
      if (tri[i] < 0) continue;
      const m = mats[M[i]], k = tri[i];
      if (!stone(i)) out[i] = m.emit ?? GLACIER;
      else if (up[i]) out[i] = m.ramp[lit[i] ? 3 : 2];
      else if (wall[i]) out[i] = m.ramp[right[i] ? 1 : 0];
      else if (nz[i] < -.3) out[i] = NIGHT;
      else { const g = normal[k * 3 + 2] < 0 ? -1 : 1, to = g * (normal[k * 3] * front[0] + normal[k * 3 + 1] * front[1]) > .5 * Math.sqrt(1 - nz[i] ** 2); out[i] = m.ramp[to && open(i) ? 3 : 2]; }
      if (is(i, TRACE)) out[i] = lit[i] ? SNOW : SHADE;
      if (of(i, "leaner") && nz[i] > .3) out[i] = nz[i] > .9 ? GLACIER : SNOW;
      if (of(i, "crack")) out[i] = right[i] ? NIGHT : SHADE;
      if (of(i, "slot")) out[i] = right[i] ? SHADE : NIGHT;
    }

    // ---- light between two columns is one pixel wide; single pixels of small things go
    const glow = i => of(i, "glow") && wall[i] && is(i, LIGHT);
    for (let yy = 0; yy < H; yy++) for (let x = 0, run = 0; x < W; x++) { const i = yy * W + x; run = glow(i) ? run + 1 : 0; if (run > 1) out[i] = right[i] ? SHADE : NIGHT; }
    const take = (list) => {                                           // pixels take the colour of others, but never the owner's unless his line turns there
      const old = out.slice(), own = (i, j) => old[j] >= OWNER - 1 && (tri[i] < 0) === (tri[j] < 0);
      for (const [i, j] of list) if (old[j] < OWNER - 1 || own(i, j) && (own(i, i - 1) || own(i, i + 1))) out[i] = old[j];
    };
    const lone = i => { const x = i % W, c = out[i]; return !(x && out[i - 1] === c) && !(x < W - 1 && out[i + 1] === c) && !(i >= W && out[i - W] === c) && !(i < N - W && out[i + W] === c); };
    const drop = []; for (let i = 0; i < N - W; i++) if (tri[i] >= 0 && loose(i) && !of(i, "mast", "deck", "leaner", "cliff") && lone(i)) drop.push([i, i + W]); take(drop);

    // ---- the great fault lights the rock beside it
    const hot = i => of(i, "fault", "core"), rock = i => of(i, "rock", "cliff", "dark") && wall[i];
    if ("fault" in id) for (const step of [1, 2]) for (let i = 0; i < N; i++) if (hot(i)) for (const j of [i % W + step < W ? i + step : -1, i % W >= step ? i - step : -1]) if (j >= 0 && rock(j) && (step === 1 || Z[j] < 4.4)) out[j] = SHADE;

    // ---- joints between tops of one height, edges of higher tops, rims
    const snowy = out.map(c => c === SNOW), before = out.slice(), edge = new Uint8Array(N), side = i => i % W < W - 1 ? i + 1 : -1, below = i => i < N - W ? i + W : -1;
    const both = (next, fn) => { for (let a = 0; a < N; a++) { const b = next(a); if (b >= 0 && flat(a) && flat(b)) fn(a, b, Z[a] - Z[b]); } };
    const tied = (a, b, dz) => Math.abs(dz) < .3 && F[a] !== F[b];
    for (const next of [side, below]) {
      both(next, (a, b, dz) => { if (tied(a, b, dz) && (show[a] || show[b]) && (show[a] && show[b] || !(is(a, OPEN) || is(b, OPEN)))) out[b] = mats[M[snowy[b] || !snowy[a] ? b : a]].joints[lit[b] ? 0 : 1]; });
      if (this.red.size) both(next, (a, b, dz) => { if (tied(a, b, dz) && this.red.has(pair(F[a], F[b]))) out[b] = OWNER; });
      for (const way of [1, -1]) both(next, (a, b, dz) => { const low = way > 0 ? b : a, h = dz * way; if (h >= .3 && snowy[low]) { edge[low] = 1; out[low] = h > 1.6 ? SHADE : GLACIER; } });
    }
    const kind = new Int32Array(this.count).fill(-1), rimmed = i => flat(i) && mats[M[i]].rim; let any = false;
    for (let i = 0; i < N; i++) if (tri[i] >= 0 && rimmed(i)) { kind[F[i]] = M[i]; any = true; }
    if (any) {
      const on = i => i >= 0 && i < N && tri[i] >= 0 && (roof(i) || rimmed(i)) && kind[F[i]] >= 0, same = (i, j) => on(j) && F[i] === F[j], inner = new Int32Array(this.count), list = [];
      for (let i = 0; i < N; i++) if (on(i)) { const beside = same(i, i - 1) && same(i, i + 1), inside = beside && same(i, i - W) && same(i, i + W); inner[F[i]] += inside; list.push([i, beside, inside]); }
      for (const [i, beside, inside] of list) { const m = mats[kind[F[i]]], own = m.emit !== null; out[i] = inside || own && beside && inner[F[i]] < 4 ? m.ramp[own ? 0 : lit[i] ? 3 : 2] : m.rims[lit[i] ? 0 : 1]; }
    }

    // ---- corners of roofs that catch a single pixel of a row
    const cell = i => i >= 0 && i < N && tri[i] >= 0 && roof(i) ? F[i] : -1, nubs = [], redo = [];
    for (let i = W; i < N - W; i++) { const c = cell(i); if (c < 0 || i % W && cell(i - 1) === c || i % W < W - 1 && cell(i + 1) === c) continue; const above = cell(i + W) === c; nubs.push([i, above ? i - W : i + W]); if (above && edge[i - W]) redo.push(i - W); }
    take(nubs); for (const i of redo) out[i] = before[i];

    // ---- windows: one whole pixel each
    for (const q of d.windows) { const m = q.slice(3); if (dot(m, t) <= .05) continue; const [a, b, z] = put(q), x = Math.floor(a), yy = Math.floor(b), i = yy * W + x; if (x >= 0 && x < W && yy >= 0 && yy < H && z < depth[i] + .2) out[i] = dot(m, r) > .1 ? NIGHT : SNOW; }

    // ---- lines, on top of everything
    for (const [pts, tone, under, walls, hide, face, , contrast] of this.lines) {
      if (face && dot(face, t) < .05) continue;
      const colour = contrast ? dot(face, r) > .1 ? NIGHT : SHADE : tone;
      if (walls.some(k => WALLS[k][0] * eye[0] + WALLS[k][1] * eye[1] < .1)) continue;
      const q = pts.map(v => { const p = put(v); return [p[0] + .004, p[1] - .004, p[2]]; });   // a point between two pixels always falls to the same side
      for (let k = 0; k + 1 < q.length; k++) {
        const a = Math.floor(q[k][0]), b = Math.floor(q[k][1]), e = Math.floor(q[k + 1][0]) - a, f = Math.floor(q[k + 1][1]) - b, m = Math.max(Math.abs(e), Math.abs(f), 1);
        for (let j = 0; j <= m; j++) {
          const x = Math.floor(a + e * j / m + .5), yy = Math.floor(b + f * j / m + .5), z = q[k][2] + (q[k + 1][2] - q[k][2]) * j / m;
          for (const [c, v] of [[colour, yy], [under, yy + 1]]) if (c >= 0 && x >= 0 && x < W && v >= 0 && v < H && z < depth[v * W + x] + hide) out[v * W + x] = c;
        }
      }
    }
    return out;
  }

  // The sun turns with the viewer and keeps its height. Its picture is drawn again only after a turn.
  light(yaw) {
    if (this.sunYaw === yaw) return;
    const a = (yaw + SUN_TURN) * rad, e = SUN_HEIGHT * rad, s = this.sunDir = [Math.cos(a) * Math.cos(e), Math.sin(a) * Math.cos(e), Math.sin(e)];
    const r = [-Math.sin(a), Math.cos(a), 0], u = [-Math.cos(a) * Math.sin(e), -Math.sin(a) * Math.sin(e), Math.cos(e)], k = SUN / SPAN;
    this.sunPut = q => [dot(q, r) * k + SUN / 2, dot(q, u) * k + SUN / 2 - 4 * k, -dot(q, s)]; this.sunYaw = yaw;
    project(this.v, this.sunPts, this.sunPut); this.sun.fill(FAR); raster(this.d.t, this.sunPts, this.sun, null, SUN, SUN);
  }
  sees(P, m, ndl) {
    const [x, y, z] = this.sunPut(P), i = Math.floor(y) * SUN + Math.floor(x); if (x < 0 || y < 0 || x >= SUN || y >= SUN) return 1;
    return this.sun[i] > z - .04 - SPAN / SUN * .75 * Math.sqrt(1 - Math.min(1, ndl * ndl)) / Math.max(ndl, .1) ? 1 : 0;
  }
}

const pair = (a, b) => Math.min(a, b) * 1e7 + Math.max(a, b);
function project(v, into, put) { for (let i = 0; i < v.length; i += 3) { const q = put([v[i], v[i + 1], v[i + 2]]); into[i] = q[0]; into[i + 1] = q[1]; into[i + 2] = q[2]; } }

// Triangles into a depth buffer, tested at the middle of each pixel. Points are column, row, depth.
function raster(t, p, depth, tri, w, h) {
  for (let i = 0; i < t.length; i += 3) {
    const a = t[i] * 3, b = t[i + 1] * 3, c = t[i + 2] * 3, ax = p[a], ay = p[a + 1], bx = p[b] - ax, by = p[b + 1] - ay, cx = p[c] - ax, cy = p[c + 1] - ay, area = bx * cy - by * cx;
    if (Math.abs(area) < 1e-9) continue;
    const x0 = Math.max(0, Math.ceil(ax + Math.min(0, bx, cx) - .5)), x1 = Math.min(w - 1, Math.floor(ax + Math.max(0, bx, cx) - .5)), y0 = Math.max(0, Math.ceil(ay + Math.min(0, by, cy) - .5)), y1 = Math.min(h - 1, Math.floor(ay + Math.max(0, by, cy) - .5));
    const az = p[a + 2], bz = p[b + 2] - az, cz = p[c + 2] - az;
    for (let y = y0; y <= y1; y++) for (let x = x0, k = y * w + x0; x <= x1; x++, k++) {
      const X = x + .5 - ax, Y = y + .5 - ay, m = (X * cy - Y * cx) / area, n = (bx * Y - by * X) / area;
      if (m < -1e-9 || n < -1e-9 || m + n > 1 + 1e-9) continue;
      const z = az + m * bz + n * cz; if (z < depth[k] - 1e-6) { depth[k] = z; if (tri) tri[k] = i / 3; }
    }
  }
}
