// squads.js: where the squads are and what they do. A squad has a list of things to do, one after the other; for every picture each of its figures gets its place, its direction and its steps. figure.js moves the bodies.
(() => {
const Planet = globalThis.Planet, {add, sub, mul, dot, norm, cross, DO, PLACES} = Planet, F = .375, rad = Math.PI/180;
const TILE = .5, TURN = 720, CYCLE = 19.5;                   // seconds for a tile, as in the game; degrees a second; ground for two steps, eight times the reach of a foot, for each is a quarter of the time on the ground
const LONG = {strike: 1.2, fall: 2.9, rise: 1.1, arrive: 1.5, wake: .6};          // seconds of each movement
const squads = new Map(); let world = null, count = 0;
const flat = (v, up) => norm(sub(v, mul(up, dot(v, up)))), spin = (v, up, a) => add(mul(v, Math.cos(a)), mul(cross(up, v), Math.sin(a)));
/** The ground in a direction from the middle of the planet: on the flat face of the tile that lies there. */
const ground = (d, tiles) => { const u = norm(d), t = tiles.reduce((a, b) => dot(b.c, u) > dot(a.c, u) ? b : a); return mul(u, Planet.R/dot(u, t.c)); };
const slide = (a, b, k) => { const w = Math.acos(Math.min(1, dot(a, b))); return w < 1e-5 ? a : norm(add(mul(a, Math.sin((1 - k)*w)/Math.sin(w)), mul(b, Math.sin(k*w)/Math.sin(w)))); };
/** The direction to the front right of a tile: so all stand when nothing happens. */
const front = t => { const a = Math.atan2(F*.25 - F/.57735*.5*Planet.C30, F*.5*Planet.C30 + F/.57735*.25); return add(mul(t.X, Math.cos(a)), mul(t.Y, Math.sin(a))); };
class Squad {
  constructor(tile, rank, owner) { Object.assign(this, {tile, rank, owner, at: world.tiles[tile].c, ahead: front(world.tiles[tile]), act: DO.idle, age: 0, todo: [], loose: 0, phase: Planet.hash(++count, 31), men: PLACES.map(() => ({gait: Math.random(), run: 0, p: null}))}); }
  /** Things to do, as [name, more]: run (to a tile, or to a direction from the middle of the planet), face (a tile, or the front), wait (seconds), call (a function), rest, idle, gone, and those in LONG. */
  then(...list) { this.todo.push(...list); return this; }
  stop() { this.todo = []; this.now = null; return this; }
  /** Back to where the world has it. */
  home(id) { const t = world.tiles[id]; this.stop(); this.next = 0; Object.assign(this, {tile: id, at: t.c, ahead: front(t), act: DO.idle, age: 0, loose: 0, order: 0, rank: t.unit}); this.men.forEach(m => { m.p = null; m.run = 0; }); return this; }
  get busy() { return !!(this.now || this.todo.length); }
  step(dt) {
    this.age += dt; if (this.next && this.act === DO.rise && this.age > .46) { this.rank = this.next; this.next = 0; } let left = 20;
    while (left--) {
      if (!this.now) { if (!this.todo.length) return; const [name, more] = this.todo.shift(); this.now = {name, more, time: 0, from: this.at}; if (name in DO) { this.act = DO[name]; this.age = 0; } else if (name === "run") { this.act = DO.idle; } }
      const n = this.now, {tiles} = world; n.time += dt;
      if (n.name === "call") { this.now = null; n.more(this); continue; }
      if (n.name === "run") {
        const point = Array.isArray(n.more), to = point ? n.more : tiles[n.more].c, way = flat(sub(to, this.at), this.at), left = Math.atan2(dot(cross(this.ahead, way), this.at), dot(this.ahead, way))/rad, most = TURN*dt, far = Math.acos(Math.min(1, dot(n.from, to)));
        if (n.gone === undefined) n.gone = 0;
        if (far > 1e-4) { this.ahead = spin(flat(this.ahead, this.at), this.at, Math.max(-most, Math.min(most, left))*rad); if (Math.abs(left) < 60 || n.gone) n.gone += dt/(TILE*far*Planet.R/19.5); }          // first he turns, then he goes
        const k = Math.min(1, n.gone); this.at = slide(n.from, to, k); this.ahead = flat(this.ahead, this.at); this.loose = 1;
        if (k >= 1 || far <= 1e-4) { if (!point) this.tile = n.more; this.now = null; dt = 0; continue; } return;
      }
      if (n.name === "face") {                                          // turns on the spot: to a tile, or back to the front
        const way = n.more === undefined ? front(tiles[this.tile]) : flat(sub(tiles[n.more].c, this.at), this.at), left = Math.atan2(dot(cross(this.ahead, way), this.at), dot(this.ahead, way))/rad, most = TURN*dt;
        this.ahead = spin(this.ahead, this.at, Math.max(-most, Math.min(most, left))*rad); this.loose = Math.abs(left) > 4 ? 1 : 0; if (this.loose) return; this.now = null; dt = 0; continue;
      }
      const long = n.name === "wait" ? n.more : LONG[n.name] ?? 0; this.loose = 0; if (n.time < long) return;
      if (n.name in LONG && n.name !== "fall") { this.act = DO.idle; this.age = 0; } this.now = null; dt = 0;
    }
  }
  /** Seventeen numbers for each figure: place, two directions, who, what he does. The feet follow the ground he covers, whatever moves him. */
  figures(dt, out) {
    const {tiles} = world, near = [this.tile, ...tiles[this.tile].nb, ...(this.now?.name === "run" && !Array.isArray(this.now.more) ? [this.now.more, ...tiles[this.now.more].nb] : [])].map(i => tiles[i]), side = cross(this.at, this.ahead), loose = this.loose;
    this.order = (this.order ?? 0) + (loose - (this.order ?? 0))*Math.min(1, dt*12);          // on the way all look ahead
    PLACES.forEach(([f, s, turn], k) => {
      const m = this.men[k], p = ground(add(mul(this.at, Planet.R), add(mul(this.ahead, f*F), mul(side, s*F))), near), gone = m.p ? Math.hypot(...sub(p, m.p)) : 0, speed = dt > 0 ? gone/dt : 0, want = speed > 1.2 ? 1 : 0;
      m.p = p; m.run += Math.max(-dt*10, Math.min(dt*12, want - m.run)); if (m.run < .02 && want) m.gait = (this.step0 = (this.step0 ?? 0) + (k ? 0 : .5)) + k*.3; m.gait += (gone > .02 ? gone/CYCLE : m.run > .02 ? dt*2 : 0);
      const up = norm(p), a = turn*(1 - this.order)*rad, h = flat(spin(this.ahead, this.at, a), up); out.push(...p, ...h, ...cross(up, h), this.phase, this.rank, this.owner, k, this.act, this.age, m.gait, m.run);
    });
  }
}
/** Makes the squads fit the tiles of the world; what is on its way is left alone. */
Planet.muster = w => { world = w; for (const [id, s] of squads) if (!s.busy && !w.tiles[id].unit) squads.delete(id); for (const t of w.tiles) if (t.unit) { const s = squads.get(t.id); if (!s) squads.set(t.id, new Squad(t.id, t.unit, t.owner)); else if (!s.busy) Object.assign(s, {rank: t.unit, owner: t.owner}); } };
/** Moves all on and gives the numbers for the picture. */
Planet.march = dt => { const out = []; for (const s of squads.values()) { s.step(dt); s.figures(dt, out); } return new Float32Array(out); };
Object.assign(Planet, {squads});
})();
