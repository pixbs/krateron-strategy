// Every screen: a function of the metrics that gives one picture. Numbers here and in docs/interface.md are the same.
(() => {
const {Picture, SETS, draw, sign, text, width, row, column, slim, land, income, tag, plate, DARK} = Kit, {make, level, realm, sums, reach, view} = World, SINK = 14, SNOW = 3, NIGHT = 0;
const NAMES = ["Stolpen", "Garni", "Fingal", "Hirtstein", "Hofsos", "Detunata", "Penghu", "Genbudo", "Causeway", "Boyabat", "Huasca", "Svartifoss", "Postpile", "Aldeyjar", "Sheepeater", "Postpile", "Jusangjeolli"], SIZES = [2, 2, 3, 3, 2, 3, 3, 3, 4, 4, 4, 4, 5, 5, 4, 5, 6];
/** W, H: the screen in its own pixels; dpr: how many of them are one CSS pixel; top, bottom: what the device covers, in CSS pixels. */
const metrics = (W, H, dpr = 1, top = 0, bottom = 0) => {
  const k = Math.max(1, Math.min(Math.floor(Math.sqrt(W*H/140000)), Math.floor(W/260))), w = Math.ceil(W/k), h = Math.ceil(H/k), css = k/dpr, tall = h > w, big = tall && css < 2, m = {k, w, h, css, big, tall, top: Math.ceil(top/css), bottom: Math.ceil(bottom/css), tagW: 46, tagH: big ? 24 : 15, changeH: big ? 13 : 12};
  m.down = m.bottom + 3 + m.tagH + m.changeH + 3; m.up = m.down + SINK; m.cards = tall ? [0, 1, 2].map(i => Math.round((w - 156)/2) + i*52) : [64, 116, 168]; m.end = w - 52; m.barY = m.top + 4; m.storeY = tall ? m.barY + 26 : 7; m.above = tall ? m.storeY + 22 : 26; m.below = tall ? m.up + 36 : 6; return m;
};
const signed = n => (n < 0 ? "-" : "+") + Math.abs(n), mid = m => Math.round(m.w/2);
// ---------------------------------------------------------------- parts of a turn
const pause = (p, m) => { const s = sign("pause", m.big); draw(p, s, m.w - 10 - s.w, m.storeY + (m.big ? 0 : 1), {ink: NIGHT}); };
/** What the realm has, and what the next turn brings. dark: the energy will not be enough. */
const store = (p, m, {ore, energy}) => { let x = 10; const h = m.big ? 24 : 12, y = m.storeY - (m.big ? 3 : 1); for (const [name, v] of [["ore", ore], ["energy", energy]]) if (v) { const bad = name === "energy" && v[0] + v[1] < 0; x += row(p, [{sign: bad ? "energy-out" : name, big: m.big}, String(v[0]), {str: signed(v[1]), tone: SNOW, gap: m.big ? 5 : 4}], x, y, h, {big: m.big}) + (m.big ? 14 : 12); } };
const over = (p, v, i, name, {side = 1, up = 3, big = false} = {}) => { const at = v.top(i) || v.at(i, 3); if (v.front(i) < .22) return; const s = sign(name, big); draw(p, s, at[0] - Math.floor(s.w/2), at[1] - up - s.h, {side}); };
/** A stone of light over each own unit that can still do something. */
const lamps = (p, v, state, side = 1, not = []) => state.tiles.forEach((t, i) => { if (t.unit && t.owner === side && !t.idle && !not.includes(i)) over(p, v, i, "lamp", {side}); });
/** Over a base that can buy something useful. */
const canBuy = (v, state) => { const at = v.roof(find(state, t => t.owner === 1 && t.cover === "base")), s = sign("ore"); draw(v, s, at[0] - 6, at[1] - 3 - s.h); };
const middle = (p, m, lines, big = false) => { const lh = big ? 26 : 14, x = m.tall ? mid(m) : 64, y = m.h - m.bottom - (m.tall ? (big ? 40 : 40) : 26) - (lines.length - 1)*lh + (m.tall ? 0 : 6); lines.forEach((l, i) => text(p, l, x, y + i*lh, {big, align: m.tall ? .5 : 0})); };
const undo = (p, m, {off = false, lift} = {}) => column(p, 0, lift ?? (off ? m.down : m.up), "plain", m, {top: "undo", dark: off});
/** left: units that can still act. buy: only a base can still do something. done: how many of all have acted, 0 to 1. */
const end = (p, m, {left = 0, done = 0, buy = false, ready = false, win = false, dark = false} = {}) => { const lift = win ? m.up + 10 : ready ? m.up : m.down + Math.round(SINK*done*.7); return column(p, m.end, lift, "plain", m, {top: "end", ring: ready || win, light: ready || win ? 400 : 0, tags: win ? {price: ["Win"]} : dark ? {price: [{sign: "energy-out", big: m.big}]} : left ? {price: [String(left), {sign: "ready"}]} : buy ? {price: [{sign: "ore"}]} : null}); };
const card = (p, m, i, name, {cost, have, change, chosen, off, gone, lift}) => { const dear = have !== undefined && cost > have || off; return column(p, m.cards[i], lift ?? (dear ? m.down : m.up), name, m, {dark: dear, chosen, tags: {price: gone ? [{sign: "ore"}, String(cost), {sign: "spent"}] : [{sign: "ore"}, String(cost)], change}}); };
const energy = n => [signed(n), {sign: "energy", gap: 2}], both = (o, e) => [signed(o), {sign: "ore-small", gap: 1}, ...(e ? [{str: signed(e), gap: 4}, {sign: "energy", gap: 1}] : [])];
/** A match in the picture: planet, goal, store. */
const match = (m, state, {marks = {}, look, goal = {goal: .6, turns: 3, held: 0}, turn = 1, sides = [1, 4], money, below, above, noPause = false} = {}) => { const v = view(m.w, m.h, {state, marks, look: look ?? {zoom: m.tall ? .12 : 0}, above: above ?? m.above, below: below ?? m.below}), s = sums(state, 1); if (goal.kind) income(v, mid(m), m.barY, goal.kind, goal.want, goal.have); else if (goal) land(v, mid(m), m.barY, Math.min(m.w - 24, 217), s.land, sides.map(k => [k, sums(state, k).own]), {turn, ...goal}); if (money) store(v, m, money); if (!noPause) pause(v, m); return v; };
const find = (state, f) => state.tiles.findIndex(f), money = (state, ore, energy, side = 1) => { const s = sums(state, side); return {ore: [ore, s.ore], energy: [energy, s.energy]}; };
// ---------------------------------------------------------------- the planet of the pictures: red against blue
const PLAY = {start: {lon: 2, lat: 2}, land: [[4, 2, 23]], base: [[-32, 4, 1], [44, 14, 4]], drill: [[-12, 20, 1], [44, -10, 4]], panels: [[-34, -18, 1], [-20, -32, 1], [28, 28, 4]], spires: [[24, -30], [8, 40]]}, play = own => make(3, {...PLAY, own});
const OWN = [[-6, -2, 1, 1], [-14, -14, 1, 1, 1], [4, -24, 1, 2], [22, 6, 4, 1]], TURN = () => play(OWN);
/** What is not there yet or no more: night becomes shade, its light is out. */
const ghost = (p, v, before) => { v.t.forEach((t, i) => { if (t !== before.t[i]) p.t[i] = t === 0 || t > 3 ? 1 : t; }); };
const flash = (p, ids, side) => { const on = new Set(ids); for (let i = 0; i < p.t.length; i++) if (p.t[i] === 3 && on.has(p.ids[i])) p.t[i] = 3 + side; };
/** The way of a move: stones in the colour of the side, over the ground from one tile to the other. */
const way = (p, v, a, b, side) => { const T = Planet.now().world.tiles, A = T[a].c, B = T[b].c, n = 14; for (let k = 1; k < n - 1; k++) { const t = k/n, q = Planet.norm(A.map((c, i) => c + (B[i] - c)*t)), [x, y] = v.spot(q.map(c => c*(Planet.R + 1 + 26*t*(1 - t)))), r = 1; p.fill(x - r - 1, y - r - 1, 2*r + 3, 2*r + 3, NIGHT); p.fill(x - r, y - r, 2*r + 1, 2*r + 1, 3 + side); } };
/** The edge of the screen belongs to the side whose turn it is. Its cuts come again every 52 px. */
const edge = (p, side, wide = 4) => { const c = side - 1, on = k => { const q = k % 52 - 26 + c*2; return q >= 0 && q < c*4 && q % 4 < 2; }; for (let y = 0; y < p.h; y++) for (let x = 0; x < p.w; x++) { const d = Math.min(x, y, p.w - 1 - x, p.h - 1 - y); if (d > wide) continue; const along = Math.min(x, p.w - 1 - x) <= wide && d !== Math.min(y, p.h - 1 - y) ? y : x; p.set(x, y, d === wide || on(along) ? NIGHT : 3 + side); } };
const planetAt = (p, s, x, y, side, {dark = false, look} = {}) => { const v = view(side, side, {state: s, look}); for (let j = 0; j < side; j++) for (let i = 0; i < side; i++) { const id = v.ids[j*side + i], t = v.t[j*side + i]; if (id < 0 && (dark || t === 2)) continue; if (!dark) { p.set(x + i, y + j, t); continue; } const T = s.tiles, near = [v.ids[j*side + i + 1], v.ids[(j + 1)*side + i]], land = T[id].land; p.set(x + i, y + j, land && near.every(k => k === id) ? 1 : 0); } };
const won = () => make(2, {start: {lon: 4, lat: 16}, land: [[4, 6, 17]], base: [[-12, 24, 1]], drill: [[30, 22, 1]], panels: [[-26, -8, 1], [0, -14, 1], [30, -14, 1]], own: [[8, 0, 1, 2]], all: 1});
const bare = s => { for (const t of s.tiles) Object.assign(t, {cover: "none", owner: 0, unit: 0}); return s; };

const kept = new Map(), once = (key, make) => { if (!kept.has(key)) kept.set(key, make()); return kept.get(key); }, copy = p => { const q = new Picture(p.w, p.h); q.t.set(p.t); return q; };
/** The levels without their columns: three planets and the name. */
const levelsBack = (m, now) => copy(once(["levels", m.w, m.h, now].join(), () => {
  const p = new Picture(m.w, m.h), c = mid(m), R = m.tall ? Math.min(m.w - 60, m.h - m.top - m.bottom - 250) : m.h - 130, r = Math.round(R*(m.tall ? .5 : .74)), top = m.tall ? m.top + 34 : 6, y = top + R - Math.round(r*(m.tall ? .2 : .8)), at = i => level(Math.max(1, Math.min(11, i + 1)));
  if (now) planetAt(p, won(), m.tall ? -Math.round(r*.42) : c - Math.round(R*.62) - r, y, r); if (now < 16) planetAt(p, bare(at(now + 1)), m.tall ? m.w - Math.round(r*.58) : c + Math.round(R*.62), y, r, {dark: true}); planetAt(p, at(now), c - Math.round(R/2), top, R);
  text(p, NAMES[now], c, top + R + (m.tall ? 24 : 6), {big: true, align: .5}); return p;
}));
/** An own empty tile is chosen. The panels are only a ghost. */
const buildBack = m => {
    const s = play([...OWN, [-8, -44, 1]]), id = find(s, t => t.owner === 1 && t.cover === "none" && !t.unit), o = {marks: {chosen: id, realm: realm(s, id)}, money: money(s, 3, 7)}, v = match(m, s, o), clean = {t: v.t.slice()}; s.tiles[id].cover = "field"; const after = match(m, s, o); s.tiles[id].cover = "none"; const back = match(m, s, o); ghost(back, after, clean);
    lamps(back, back, s); return back;
};
/** How high the columns of the levels want to stand when level x, also between two, is under the finger. */
const heights = (m, x) => SIZES.map((s, i) => m.bottom + (m.tall ? 22 : 12) + s*(m.tall ? 13 : 7) + (m.tall ? 40 : 18)*Math.exp(-(((i - x)/1.4)**2)));

/** Whose planet it is now. Too wide for one line: the name alone above the rest. */
const heading = (p, m, name, rest) => { const one = name + " " + rest, y = m.tall ? m.top + 58 : 10, o = {big: true, align: .5}; if (width(one, true) <= m.w - 20) return text(p, one, mid(m), y, o); text(p, name, mid(m), y - 26, o); text(p, rest, mid(m), y, o); };

// ---------------------------------------------------------------- skills: eight pipes, a chain of two and two of three
/** The pipes from left to right: the sign on a slim one, and for the four things of 1.0 the tile that stands on the one in hand. */
const SKILLS = [["rank-2", "unit-2"], ["rank-3", "unit-3"], ["energy", "panels"], ["crossing"], ["twice"], ["ore", "drill"], ["harvest"], ["deep"]];
/** The place of each in its chain. */
const PLACE = [0, 1, 0, 1, 2, 0, 1, 2];
/** Where each pipe stands, how wide and how high. hand: the one under the finger. */
const pipes = (m, hand) => { const sw = Math.min(36, Math.floor((m.w - 68)/7)); let x = Math.floor((m.w - 68 - 7*sw)/2); return SKILLS.map((_, i) => { const w = i === hand ? 52 : sw, at = x; x += w + (PLACE[i + 1] === 0 ? 8 : 0); return {x: at, w, high: m.bottom + (m.tall ? 30 : 40) + (PLACE[i] + 1)*(m.tall ? 10 : 7) + (i === hand ? SINK : 0)}; }); };
/** Above a pipe: a stone for each rival that has the skill, with his cuts, as in the bar of land. y: its lower edge. */
const stones = (p, x, w, y, sides) => sides.forEach((side, k) => { const a = x + Math.floor((w - sides.length*8 + 1)/2) + k*8, b = y - 9, c = side - 1, one = (7 - c)/(c + 1); p.frame(a, b, 7, 9, NIGHT); p.fill(a + 1, b + 1, 5, 7, 3 + side); for (let j = 1; j <= c; j++) p.fill(a + 1, b + Math.round(j*one) + j, 5, 1, NIGHT); });
/** The sign on the front of a slim pipe: the side's light when learnt, snow when it can be learnt, glacier when not. */
const front = (p, s, x, y, state) => draw(p, s, x, y, s.rows.some(r => /[sgw]/.test(r)) ? {map: [{n: "n", s: "s", g: "s", w: "g"}, null, {n: "n", s: "s", g: "g", w: "o"}][state]} : {ink: [2, SNOW, 4][state]});
/** The screen of the skills. have: the pipes that are learnt. hand: the one under the finger. ore: what the realm has. rivals: [side, his pipes]. */
const tree = (m, {have = [], hand = 0, ore = 5, rivals = [], state = TURN(), sides} = {}) => {
  const v = match(m, state, {money: money(state, ore, 7), sides}), price = i => 4*(i === 1 ? 3 : PLACE[i] + 1) + have.length, open = i => PLACE[i] === 0 || have.includes(i - 1); lamps(v, v, state);
  pipes(m, hand).forEach(({x, w, high}, i) => {
    const [top, tile] = SKILLS[i], learnt = have.includes(i), can = !learnt && open(i) && price(i) <= ore, dark = !learnt && !can;
    if (i === hand) column(v, x, high, tile || "plain", m, {top: tile ? null : top, dark, ring: can, light: learnt ? high : 0, tags: learnt ? null : {price: [{sign: "ore"}, String(price(i))]}});
    else { const g = sign(top), cap = 2*Math.floor((w/2 - .5)/3) + Math.max(3, Math.round(w*.3)); slim(v, x, w, high, {dark, lit: learnt ? 1 : 0, light: (high - cap - 5 - g.h)/(high - cap - 2)}); front(v, g, x + Math.round((w - g.w)/2), v.h - high + cap + 3, learnt ? 2 : can ? 1 : 0); }
    const on = SETS.tiles[tile || "plain"] || SETS.units[tile]; stones(v, x, w, v.h - high - (i === hand ? on.h + 1 : 3), rivals.filter(([, list]) => list.includes(i)).map(([side]) => side));
  }); return v;
};
/** Nothing chosen: the way to the skills stands in place 2. It is up when a skill can be paid. */
const opens = (p, m, cost, have) => column(p, m.cards[1], cost <= have ? m.up : m.down, "plain", m, {top: "skills", tags: {state: cost <= have ? "rest" : "off", price: [{sign: "ore"}, String(cost)]}});
/** A unit that is done is chosen: Again stands in place 1 and is paid in energy. */
const again = (m, cost, have) => { const s = TURN(), id = find(s, t => t.owner === 1 && t.unit === 1 && t.idle), v = match(m, s, {marks: {chosen: id}, money: money(s, 3, have)}), dear = cost > have; lamps(v, v, s); over(v, v, id, "rank-1"); undo(v, m); column(v, m.cards[0], dear ? m.down : m.up, "plain", m, {top: "twice", dark: dear, tags: {price: [{sign: "energy"}, String(cost)]}}); card(v, m, 1, "unit-2", {cost: 2, off: true, change: energy(-1)}); end(v, m, {left: 2, done: 1/3}); return v; };

const SCREENS = {
  /** The name is an organ. Behind it the planet of the next level. */
  title(m, {ms = 1e4} = {}) {
    const v = copy(once(["title", m.w, m.h].join(), () => view(m.w, m.h, {state: level(4), above: m.top + 6, below: m.tall ? m.bottom + 150 : 96}))), LIFT = [0, 14, 6, 26, 18, 4, 22, 10], x0 = Math.floor((m.w - 248)/2), floor = m.bottom + (m.tall ? 40 : 16);
    [..."KRATERON"].forEach((c, i) => { const s = SETS.title[c], y = m.h - Motion.rise(ms - i*50, floor + LIFT[i] + 36); draw(v, s, x0 + i*32, y, {down: m.h}); if (c === "A") v.fill(x0 + i*32 + 3, y + 40, 2, m.h, 4); }); return v;
  },
  levels(m, {now = 3, highs = heights(m, now)} = {}) {
    const p = levelsBack(m, now), sw = Math.floor((m.w - 52)/16); let x = Math.floor((m.w - 52 - sw*16)/2);
    for (let i = 0; i < 17; i++) { const high = Math.round(highs[i]); if (i === now) { column(p, x, high, "plain", m, {top: "play", ring: true}); x += 52; continue; } slim(p, x, sw, high, {dark: i > now, lit: i < now ? 1 : 0}); x += sw; } return p;
  },
  turn(m) { const s = TURN(), v = match(m, s, {money: money(s, 3, 7)}); lamps(v, v, s); canBuy(v, s); undo(v, m, {off: true}); end(v, m, {left: 2, done: 1/3}); return v; },
  unit(m) {
    const s = TURN(), id = find(s, t => t.owner === 1 && t.unit === 1 && !t.idle), r = reach(s, id), v = match(m, s, {marks: {chosen: id, ring: r.ring, walk: r.walk}, money: money(s, 3, 7)}); lamps(v, v, s, 1, [id]); over(v, v, id, "rank-1"); for (const [i, k] of r.need) over(v, v, i, "rank-" + k);
    undo(v, m); card(v, m, 1, "unit-2", {cost: 2, have: 3, gone: true, change: energy(-1)}); end(v, m, {left: 2, done: 1/3}); return v;
  },
  fight(m) {
    const s = TURN(); s.tiles.forEach(t => { if (t.unit === 2) t.idle = 0; }); const id = find(s, t => t.owner === 1 && t.unit === 2), r = reach(s, id), v = match(m, s, {marks: {chosen: id, ring: r.ring, walk: r.walk}, money: money(s, 3, 7)}); lamps(v, v, s, 1, [id]); over(v, v, id, "rank-2"); for (const i of r.target) over(v, v, i, "target"); undo(v, m); card(v, m, 1, "unit-3", {cost: 2, have: 3, gone: true, change: both(-1, 0)}); end(v, m, {left: 2, done: 1/3}); return v;
  },
  build(m, {ms = 1e3} = {}) {
    const lift = i => Motion.rise(ms - i*30, m.up + 50) - 50, p = copy(once(["build", m.w, m.h].join(), () => buildBack(m)));
    undo(p, m); card(p, m, 0, "unit-1", {cost: 3, have: 3, lift: lift(0), change: energy(-1)}); card(p, m, 1, "panels", {cost: 3, have: 3, lift: lift(1), chosen: ms > 900, change: energy(1)}); card(p, m, 2, "drill", {cost: 3, have: 3, lift: lift(2), change: both(2, -4)}); end(p, m, {left: 2, done: 1/3}); return p;
  },
  dear(m) {
    const s = TURN(), id = find(s, t => t.owner === 1 && t.cover === "base"), free = s.tiles.flatMap((t, i) => t.owner === 1 && t.cover === "none" && !t.unit ? [i] : []), v = match(m, s, {marks: {chosen: id, realm: realm(s, id), ring: free}, money: money(s, 1, 7)}); lamps(v, v, s); undo(v, m);
    card(v, m, 0, "unit-1", {cost: 4, have: 1, change: energy(-1)}); card(v, m, 1, "panels", {cost: 3, have: 1, change: energy(1)}); card(v, m, 2, "drill", {cost: 3, have: 1, change: both(2, -4)}); end(v, m, {left: 2, done: 1/3}); return v;
  },
  dark(m) {
    const s = TURN(), id = find(s, t => t.owner === 1 && t.cover === "base"), weak = s.tiles.flatMap((t, i) => t.owner === 1 && (t.unit === 2 || t.unit === 1 && !t.idle) ? [i] : []), cash = money(s, 9, 1); cash.energy = [1, 0]; const v = match(m, s, {marks: {chosen: id, realm: realm(s, id)}, money: cash}); lamps(v, v, s, 1, weak); for (const i of weak) over(v, v, i, "dark"); undo(v, m);
    card(v, m, 0, "unit-1", {cost: 4, have: 9, change: energy(-1)}); card(v, m, 1, "panels", {cost: 3, have: 9, change: energy(1)}); card(v, m, 2, "drill", {cost: 3, have: 9, chosen: true, change: [signed(2), {sign: "ore-small", gap: 1}, {str: "-4", gap: 4}, {sign: "energy-out", gap: 1}]}); end(v, m, {left: 2, done: 1/3}); return v;
  },
  done(m) { const s = TURN(); s.tiles.forEach(t => { if (t.owner === 1 && t.unit) t.idle = 1; }); const v = match(m, s, {money: money(s, 0, 7)}); undo(v, m); end(v, m, {ready: true}); return v; },
  goal(m) {
    const s = play([[-6, -2, 1, 1, 1], [-14, -14, 1, 1, 1], [4, -24, 1, 2, 1], [22, 6, 1, 1, 1], [10, 24, 1], [24, -14, 1], [6, 8, 1], [-10, -40, 1], [30, -20, 1], [8, -8, 1]]), base = find(s, t => t.owner === 1 && t.cover === "base"), all = realm(s, base), v = match(m, s, {marks: {realm: all}, money: money(s, 4, 9), goal: {goal: .6, turns: 3, held: 3}}), far = new Map([[base, 0]]); for (const [i, d] of far) for (const k of s.tiles[i].nb) if (all.has(k) && !far.has(k)) far.set(k, d + 1);
    flash(v, [...far].filter(([, d]) => d === 2).map(([i]) => i), 1); undo(v, m); end(v, m, {win: true}); return v;
  },
  rival(m) {
    const s = play([[-6, -2, 1, 1, 1], [-14, -14, 1, 1, 1], [22, 6, 4], [24, -14, 4], [4, -24, 4, 2]]), from = find(s, t => t.owner === 4 && t.cover === "base"), to = find(s, t => t.owner === 4 && t.unit === 2), v = match(m, s, {turn: 4, noPause: true}); flash(v, [to], 4); way(v, v, from, to, 4); edge(v, 4); return v;
  },
  lost(m) {
    const s = play([[-6, -2, 1, 1], [-14, -14, 1, 1], [22, 6, 4], [24, -14, 4], [4, -24, 4, 2]]), v = match(m, s, {money: money(s, 5, 5)}); lamps(v, v, s); const at = find(s, t => t.owner === 4 && t.unit === 2), more = s.tiles.findIndex((t, i) => t.owner === 4 && !t.unit && t.cover === "none"); for (const [i, up] of [[at, 2], [more, -5]]) over(v, v, i, "rubble", {up});
    undo(v, m, {off: true}); [["unit-1", "1"], ["plain", "2"]].forEach(([n, k], i) => column(v, m.cards[i], m.up, n, m, {gone: true, top: i ? "rubble" : null, topTone: 1, tags: {price: [{sign: "rubble"}, k]}})); end(v, m, {left: 2}); return v;
  },
  win(m, {ms = 1e4} = {}) {
    const v = copy(once(["win", m.w, m.h].join(), () => view(m.w, m.h, {state: make(3, {start: {lon: 2, lat: 2}, land: [[4, 2, 23]], base: [[-32, 4, 1]], drill: [[-12, 20, 1], [44, -10, 1], [4, -24, 1]], panels: [[-34, -18, 1], [-20, -32, 1], [28, 28, 1], [22, 6, 1], [24, -14, 1], [8, 24, 1]], spires: [[24, -30], [8, 40]], own: [[44, 14, 1, 3], [-6, -2, 1, 1], [28, -10, 1, 2]], all: 1}), above: m.tall ? m.top + 60 : 34, below: m.tall ? m.up + 60 : 34})));
    heading(v, m, "Stolpen", "is yours"); const kinds = ["drill", "panels", "unit-2", "land", "plain", "panels", "unit-3", "drill", "base"], n = m.tall ? 2 : 4, x0 = mid(m) - 26, low = m.tall ? m.down - 10 : 18, pick = m.tall ? ["drill", "panels", null, "unit-3", "base"] : ["drill", "panels", "unit-3", "panels", null, "drill", "unit-2", "panels", "base"];
    pick.forEach((k, i) => { const d = Math.abs(i - n), lift = low + (m.tall ? [0, 22, 62] : [0, 8, 24, 52, 92])[d]; if (k) column(v, x0 + (i - n)*52, lift, k, m, {light: Motion.climb(ms, lift, n - d)}); }); column(v, x0, low, "plain", m, {top: "play", ring: true}); return v;
  },
  loss(m) {
    const s = play([[-6, -2, 4], [-14, -14, 4, 2], [4, -24, 4], [22, 6, 4]]); for (const t of s.tiles) if (t.owner === 1) Object.assign(t, {owner: 4, cover: "none"}); const v = view(m.w, m.h, {state: s, above: m.tall ? m.top + 60 : 34, below: m.tall ? m.up + 60 : 34}); heading(v, m, "Boyabat", "is blue"); pause(v, m);
    const x0 = mid(m) - 26, n = Math.ceil(m.w/104); for (let i = -n; i <= n; i++) if (i && i !== 1) column(v, x0 + i*52, m.bottom + [2, 9, 4, 12, 0, 7, 3][(i + 7) % 7] + 4, "plain", m, {dark: true});
    column(v, x0, m.up, "plain", m, {top: "again", ring: true}); column(v, x0 + 52, m.up, "plain", m, {top: "again", tags: {price: [{sign: "ore"}, "+5"]}}); return v;
  },
  pause(m) {
    const p = view(m.w, m.h, {state: TURN(), above: m.tall ? m.top + 70 : 46, below: m.tall ? m.up + 76 : m.up + 14}), c = mid(m); text(p, "Huasca", c, m.tall ? m.top + 14 : 8, {big: true, align: .5}); text(p, "Hold 60% of the land. Three turns.", c, m.tall ? m.top + 44 : 32, {align: .5});
    const two = m.w < 312, low = m.bottom + (two ? 12 : 0) + (m.tall ? 8 : 0), back = two ? low + 84 : m.up, xs = two ? [52, 104, 156] : m.tall ? [104, 156, 208].map(x => x + Math.round((m.w - 312)/2)) : [c - 78, c - 26, c + 26], front = two ? low : m.down;
    [["sound", 1, "Sound"], ["motion", 1, "Motion"], ["fast-2", .5, "Rival"]].forEach(([k, v, name], i) => column(p, xs[i], back - Math.round(SINK*(1 - v)), "plain", m, {top: k, tags: {price: [{str: name, big: false}]}}));
    column(p, 0, front, "plain", m, {top: "planets"}); column(p, two ? 78 : m.tall ? 52 : 52, front, "plain", m, {top: "again"}); column(p, m.end, m.up, "plain", m, {top: "play", ring: true}); return p;
  },
  "level-1"(m) { const s = level(1), v = match(m, s, {goal: {goal: 1}, sides: [1]}); lamps(v, v, s); undo(v, m, {off: true}); end(v, m, {left: 1}); middle(v, m, ["Tap the unit.", "Tap a glowing tile."]); return v; },
  "level-2"(m) { const s = level(2), base = find(s, t => t.cover === "base"), free = s.tiles.flatMap((t, i) => t.owner === 1 && !t.unit ? [i] : []), v = match(m, s, {goal: {goal: 1}, sides: [1], money: {ore: [5, 1]}, marks: {chosen: base, ring: free}}); undo(v, m, {off: true}); card(v, m, 0, "unit-1", {cost: 1, have: 5, chosen: true}); end(v, m, {buy: true}); return v; },
  "level-5"(m) { const s = level(5), base = find(s, t => t.cover === "base"), v = match(m, s, {goal: {kind: "energy", want: 2, have: 0}, money: {ore: [6, 1], energy: [0, sums(s, 1).energy]}, marks: {chosen: base}}); undo(v, m, {off: true}); over(v, v, find(s, t => t.unit === 2), "dark"); card(v, m, 1, "panels", {cost: 1, have: 5, change: energy(1)}); end(v, m, {dark: true}); return v; },
  "level-11"(m) { const s = level(11), v = match(m, s, {money: money(s, 5, 5)}); lamps(v, v, s); canBuy(v, s); undo(v, m, {off: true}); end(v, m, {left: sums(s, 1).ready}); middle(v, m, ["Hold 60% of the land.", "Three turns."]); return v; },
  income(m) { const s = level(6, {do: T => { let k = 0; T.forEach(t => { if (t.owner === 1 && t.cover === "none" && !t.unit) t.cover = ["field", "town", "field"][k++] || "none"; }); }}), v = match(m, s, {goal: {kind: "ore", want: 5, have: 3}, money: {ore: [2, 3], energy: [4, 1]}}); lamps(v, v, s); undo(v, m); end(v, m, {left: 1}); return v; },
  "skills-column"(m) { const s = TURN(), v = match(m, s, {money: money(s, 5, 7)}); lamps(v, v, s); canBuy(v, s); undo(v, m, {off: true}); opens(v, m, 4, 5); end(v, m, {left: 2, done: 1/3}); return v; },
  "skills-column-low"(m) { const s = TURN(), v = match(m, s, {money: money(s, 2, 7)}); lamps(v, v, s); undo(v, m, {off: true}); opens(v, m, 4, 2); end(v, m, {left: 2, done: 1/3}); return v; },
  /** Nothing learnt, 5 ore: every first pipe can be learnt. */
  skills(m, {hand = 0} = {}) { return tree(m, {hand}); },
  /** Drill is learnt. Harvest in hand costs 9, the realm has 7. */
  "skills-dear"(m) { return tree(m, {have: [5], hand: 6, ore: 7}); },
  /** Three learnt, Crossing in hand. Yellow and blue have learnt too. */
  "skills-learnt"(m) { return tree(m, {have: [0, 2, 5], hand: 3, ore: 12, rivals: [[2, [0, 2]], [4, [0, 5, 6]]], sides: [1, 2, 4], state: make(3, {...PLAY, base: [...PLAY.base, [10, 44, 2]], own: [...OWN, [22, 36, 2, 1]]})}); },
  /** Again in hand, but Crossing is not learnt. */
  "skills-closed"(m) { return tree(m, {have: [0, 2], hand: 4, ore: 9}); },
  again(m) { return again(m, 3, 7); },
  "again-dear"(m) { return again(m, 6, 4); },
  /** Not a screen of the game: all four sides at once, for the check without colour. */
  sides(m) { const s = make(4, {start: {lon: 4, lat: 8}, land: [[4, 4, 54]], base: [[-34, 20, 1], [34, 26, 2], [-30, -24, 3], [34, -18, 4]], own: [[-22, 24, 1], [-34, 6, 1], [-20, 10, 1, 1], [-46, 14, 1], [24, 34, 2], [20, 20, 2, 2], [38, 12, 2], [12, 34, 2], [-20, -16, 3], [-16, -30, 3, 1], [-34, -10, 3], [-8, -20, 3], [22, -12, 4, 3], [26, -28, 4], [42, -4, 4], [12, -18, 4]], spires: [[2, 2]]}), v = match(m, s, {sides: [1, 2, 3, 4]}); lamps(v, v, s); undo(v, m, {off: true}); end(v, m, {left: 1}); return v; },
};
/** Pictures of a movement side by side: the lower part of the phone. */
const strip = (m, high, list) => { const p = new Picture(list.length*(m.w + 6) - 6, high, NIGHT); list.forEach((q, i) => { for (let y = 0; y < high; y++) for (let x = 0; x < m.w; x++) p.set(i*(m.w + 6) + x, y, q.t[(m.h - high + y)*m.w + x]); }); return p; };
const STRIPS = {
  "motion-rise": m => strip(m, 150, [16, 50, 83, 116, 150, 220].map(ms => SCREENS.build(m, {ms}))),
  "motion-win": m => strip(m, 200, [0, 120, 240, 360, 480, 600].map(ms => SCREENS.win(m, {ms}))),
  "motion-levels": m => { let highs = heights(m, 3), list = []; for (let k = 0; k <= 15; k++) { if (k % 3 === 0) list.push(SCREENS.levels(m, {now: k < 1 ? 3 : 6, highs: highs.slice()})); highs = highs.map((h, i) => Motion.follow(h, heights(m, 6)[i])); } return strip(m, 200, list); },
};
Object.assign(globalThis, {Screens: {SCREENS, STRIPS, metrics, NAMES, heights}});
})();
