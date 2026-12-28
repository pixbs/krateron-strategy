// Sundown: the turn is a day, its end is the sun. One base with all places, and looks that push the idea further.
const SKINS = {}
const HEX = (x, y, r, turn = Math.PI / 6) => Array.from({length: 6}, (_, i) => [x + Math.cos(i * Math.PI / 3 + turn) * r, y + Math.sin(i * Math.PI / 3 + turn) * r])
let spaceKeys = null
// ---------------------------------------------------------------- tools
/** Fills one or more outlines; where two overlap there is a hole. */
const poly = (c, ...outlines) => {
  const all = outlines.flatMap(o => o.map((p, i) => [p, o[(i + 1) % o.length]])); let top = 1e9, low = -1e9; for (const [[, y]] of all) { top = Math.min(top, y); low = Math.max(low, y) }
  for (let y = Math.max(0, Math.floor(top)); y <= Math.min(P.h - 1, Math.ceil(low)); y++) { const m = y + .5, xs = []; for (const [[a, b], [u, v]] of all) if (b > m !== v > m) xs.push(a + (u - a) * (m - b) / (v - b)); xs.sort((a, b) => a - b); for (let i = 0; i + 1 < xs.length; i += 2) { const a = Math.round(xs[i]), b = Math.round(xs[i + 1]); if (b > a) rect(a, y, b - a, 1, c) } }
}
/** Fills a shape and draws a border of exactly one pixel just inside it: a pixel is border if one of the four beside it lies outside. So the border never doubles at a step. */
const trace = (inside, x0, y0, x1, y1, fill, edge) => {
  x0 = Math.max(0, Math.floor(x0)); y0 = Math.max(0, Math.floor(y0)); x1 = Math.min(P.w - 1, Math.ceil(x1)); y1 = Math.min(P.h - 1, Math.ceil(y1)); const w = x1 - x0 + 3, h = y1 - y0 + 3; if (w < 4 || h < 4) return
  const m = new Uint8Array(w * h); for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) m[y * w + x] = inside(x0 + x - 1, y0 + y - 1) ? 1 : 0
  for (let y = 1; y < h - 1; y++) for (let x = 1; x < w - 1; x++) { const i = y * w + x; if (m[i]) P.t[(y0 + y - 1) * P.w + x0 + x - 1] = m[i - 1] && m[i + 1] && m[i - w] && m[i + w] ? typeof fill === 'function' ? fill(x0 + x - 1, y0 + y - 1) : fill : edge }
}
/** A triangle in the middle for the eye: its three corners lie equally far from the point, not its box. dir: where the tip points, 1 right, -1 left. */
const tri = (x, y, r, dir, c) => { const H = Math.round(r * .866); for (let v = -H; v < H; v++) { const len = 1.5 * r * (1 - Math.abs(v + .5) / H), a = dir > 0 ? x - r / 2 : x + r / 2 - len; rect(a, y + v, len, 1, c) } }
const TRI = {before: -1, play: 1, 'fast-1': 1}
/** The sky around the planet, found from the edges of the screen inwards. */
let mask = null, stack = null
const findSky = () => {
  const {w, h, t} = P, n = w * h; if (!mask || mask.length !== n) { mask = new Uint8Array(n); stack = new Int32Array(n) } mask.fill(0); let k = 0
  const add = i => { if (!mask[i] && t[i] === ICE) { mask[i] = 1; stack[k++] = i } }
  for (let x = 0; x < w; x++) { add(x); add(n - w + x) } for (let y = 0; y < h; y++) { add(y * w); add(y * w + w - 1) }
  while (k) { const i = stack[--k], x = i % w; if (x) add(i - 1); if (x < w - 1) add(i + 1); if (i >= w) add(i - w); if (i < n - w) add(i + w) }
}
/** Draws behind the planet. */
const behind = draw => { const front = P.t.slice(); draw(); for (let i = 0; i < front.length; i++) if (!mask[i]) P.t[i] = front[i] }
/** A spring for each key: pressed it gives way, let go it swings back. */
const springs = new Map()
const spring1 = (id, to, dt, hard = 260, slow = 13) => { let s = springs.get(id); if (!s) springs.set(id, s = {v: 0, d: 0, born: G.t}); for (let i = 0; i < 2; i++) { s.d += ((to - s.v) * hard - s.d * slow) * dt / 2; s.v += s.d * dt / 2 } return s }
const forget = keys => { for (const id of springs.keys()) if (!String(id).startsWith('_') && !keys.some(k => k.id === id)) springs.delete(id) }
const centre = k => k.cx === undefined ? [k.x + k.w / 2, k.y + k.h / 2] : [k.cx, k.cy]
/** What can be done beside the next step: a small hexagon with a sign, and its word below it. */
const beside = (k, cx, cy) => { const r = L.up ? 19 : 15, w = Math.max(2 * r + 8, wide(k.word) + 4); return {...k, side: true, r, cx, cy, x: cx - w / 2, y: cy - r - 4, w, h: 2 * r + 24} }
const priced = (k, x, y, c) => { const s = small[k.o.what === 7 ? 'energy' : 'ore'], w = wide(k.o.price) + 3 + s.w; say(k.o.price, x - w / 2, y, c); sprite(s, x - w / 2 + wide(k.o.price) + 3, y - 2) }
const shaking = k => G.t - G.shake < .28 && k.dear ? [2, -2, 2, -2, 1, -1, 0][Math.floor((G.t - G.shake) / .04)] || 0 : 0
const stores = (x, y, draw, gap = 12) => { const I = G.info; if (I.ore === undefined) return x; for (const [k, v, d] of [['ore', I.ore, I.dore], ['energy', I.energy, I.denergy]]) x = draw(k === 'energy' && v + d < 0 ? 'energy-out' : k, v, d, x, y) + gap; return x }
const plainStore = (n, v, d, x, y) => { const q = icon(n, L.big); sprite(q, x, y - q.h / 2); x = sayOn(v, x + q.w + 4, y - 4); return d ? sayOn((d > 0 ? '+' : '') + d, x + 2, y - 4, S) : x }
const pauseSign = (c = N) => { const p = icon('pause', L.big); sprite(p, L.w - 10 - p.w, L.top + 6, {ink: c}) }
/** Tones of the land from left to right, 0 to 1. */
/** The bar of land: how long, how thick, how far outside the edge of the air. The air stands higher towards the sun, so the middle of its edge lies a little aside of the middle of the planet. */
const SPAN = 2.2, THICK = 6, FAR = 21
const barOf = () => { const e = edgeOf(); return e.r ? {x: Math.round(e.x + e.air[1]), y: Math.round(e.y - e.air[2]), r: Math.round(e.r + e.air[0] + FAR)} : null }
const flagAt = () => G.info.need / G.info.land


// ================================================================ the base: every place, the land around the planet, and a plain sun, moon, star and cloud
/** Words on a plate as wide as they need, with the same room on all four sides. Upright it ends at `low`, lying it stands in the lower left corner of a match, and in space beside the pause, where no orbit runs. sign: what the name is about. */
const infoBox = (name, body, low, o = null, sign = null) => {
  const PAD = 12, far = G.screen !== 'match', most = (L.up ? L.w - 28 : far ? 142 : 128) - 2 * PAD, lines = rows(body, most), q = sign && small[sign], w = Math.max(wide(name) + (o ? 10 + effectWide(o) : q ? 6 + q.w : 0), ...lines.map(l => wide(l))) + 2 * PAD, h = lines.length * 14 + 9 + 2 * PAD, x = L.up ? Math.round((L.w - w) / 2) : far ? L.w - 34 - w : 12, y = Math.round(L.up ? low - h : far ? 8 : L.h - 12 - h)
  plate(x, y, w, h); say(name, x + PAD, y + PAD, N); lines.forEach((l, i) => say(l, x + PAD, y + PAD + 14 + i * 14, S)); if (o) effect(x + PAD + wide(name) + 10, y + PAD, o); if (q) sprite(q, x + PAD + wide(name) + 6, y + PAD + 4 - q.h / 2, {ink: N}); return y
}
const plate = (x, y, w, h) => { cut(x - 1, y - 1, w + 2, h + 2, N, 3); cut(x, y, w, h, W, 3) }
const effectWide = o => [[o.dore, 'ore'], [o.denergy, 'energy']].reduce((q, [v, k]) => v ? q + wide((v > 0 ? '+' : '') + v) + 1 + small[k].w + 4 : q, -4)
const sunset = look => {
  const st = {night: 0, turn: -1, total: 1, fallen: [], were: [], pos: {}}
  const sunAt = () => L.up ? {x: L.w / 2, y: L.h + 112, r: 188} : {x: L.w + 6, y: L.h + 22, r: 116}
  const land = (c, mark1 = false) => {
    const {I} = c, b = barOf(); if (!I.land || !b) return
    const T = 2 * Math.PI, a0 = -SPAN / 2, dark = st.night > .6, ink = dark ? W : N, at1 = (a, q) => [b.x + Math.sin(a) * (b.r + q), b.y - Math.cos(a) * (b.r + q)]
    // own land from the left, that of the rivals from the right, what is free lies between them. A goal of income fills up instead
    const income = I.goal && I.goal !== 'land', got = income ? clamp((I.goal === 'ore' ? I.dore : I.denergy) / I.need) : 0, parts = income ? [[got, RED], [1, W]] : (() => { const [r, y, g, b] = I.sides, n = I.land; return [[r / n, RED], [(n - y - g - b) / n, W], [(n - g - b) / n, 5], [(n - b) / n, 6], [1, BLUE]] })()
    c.st.bar = parts.map(([to, t], i) => [lerp(c.st.bar?.[i]?.[0] ?? to, to, 1 - Math.exp(-c.dt * 6)), t]); const tone = u => (c.st.bar.find(([to]) => u < to) || c.st.bar[c.st.bar.length - 1])[1]
    const out = b.r + THICK / 2 + 1, inn = b.r - THICK / 2 - 1, slope = Math.tan(SPAN / 2)
    if (!mark1) return trace((x, y) => { const u = x - b.x, v = b.y - y, d = u * u + v * v; return v > 0 && Math.abs(u) <= v * slope + .5 && d <= out * out + out && d > inn * inn + inn }, b.x - out - 1, b.y - out - 1, b.x + out + 1, b.y - inn * Math.cos(SPAN / 2) + 2, (x, y) => tone(clamp((Math.atan2(x - b.x, b.y - y) - a0) / SPAN, 0, .9999)), dark ? S : N)
    // where it is won: a line across the bar. White until somebody has enough, then in his colour
    const goal = (u, face) => { const f = a0 + SPAN * u, co = Math.cos(f), si = Math.sin(f), [x0, y0] = at1(f, 0); if (face !== W) G.goalAt = [x0, y0]; trace((x, y) => { const u = x - b.x, v = b.y - y; return Math.abs(u * co - v * si) <= 2.5 && Math.abs(u * si + v * co - b.r) <= THICK / 2 + 6 }, x0 - 14, y0 - 14, x0 + 14, y0 + 14, face, N) }
    G.goalAt = null; if (income) goal(1, got >= 1 ? RED : W); else { if (I.his) goal(1 - flagAt(), BLUE); goal(flagAt(), I.red >= I.need ? RED : W) }
  }
  return {
    top: 88, low: 190,
    place(all) {
      const s = sunAt(), row = all.filter(k => k.slot[0] === 'r'), r = row.some(k => k.o) ? look.out ? 28 : 31 : row.length > 5 ? 17 : !L.up && row.length > 4 ? 17 : 21, R = s.r + r + 10 + (look.out ? L.up ? 9 : 13 : 0), step = (2 * r + 5) / R
      if (look.out && L.up) row.forEach((k, i) => { const d = (i - (row.length - 1) / 2) * (2 * r + 5), y = L.h - (r > 24 ? 124 : 120) + d * d / 1400; Object.assign(k, {x: L.w / 2 + d - r, y: y - r, w: 2 * r, h: 2 * r, r, a: 0}) })
      else row.forEach((k, i) => { const a = L.up ? -Math.PI / 2 + (i - (row.length - 1) / 2) * step : -Math.PI + .83 + (i - (row.length - 1) / 2) * step; Object.assign(k, {x: s.x + Math.cos(a) * R - r, y: s.y + Math.sin(a) * R - r, w: 2 * r, h: 2 * r, r, a}) })
      for (const k of all) {
        if (k.id === 'end' || k.id === 'faster') Object.assign(k, L.up ? {x: 56, y: L.h - 88, w: L.w - 112, h: 88} : {x: L.w - 108, y: L.h - 84, w: 108, h: 84})
        if (k.id === 'undo') Object.assign(k, L.up ? beside(k, 34, L.h - 62) : beside(k, L.w - 54, L.h - 196))
        if (k.id === 'win') Object.assign(k, L.up ? {x: L.w * .5 - 34, y: L.top + 30, w: 68, h: 68} : {x: 20, y: 70, w: 84, h: 84})
      } return all
    },
    draw({g, dt, keys, say: words1, down, hot, quiet}) {
      const I = G.info, left = I.ready.length + I.bases.length; findSky(); st.night = clamp(st.night + (!I.own && !I.arrives ? dt : -dt) / .6); forget(keys)
      if (I.own && I.turn + ':' + G.id !== st.turn) { st.turn = I.turn + ':' + G.id; st.total = 1 } if (I.own) st.total = Math.max(st.total, left)
      const now = [...I.ready, ...I.bases].map(i => 'u' + i); if (!I.undo || now.length < st.were.length) for (const id of st.were) if (!now.includes(id) && st.pos[id]) st.fallen.push({...st.pos[id], at: G.t}); st.were = now; for (const k of keys) if (k.tile !== undefined) st.pos[k.id] = {x: k.x + k.w / 2, y: k.y + k.h / 2, r: k.r || 20}; st.fallen = st.fallen.filter(f => G.t - f.at < 1.2)
      const s = sunAt(), c = {g, dt, I, keys, s, night: st.night, dark: st.night > .6, fallen: st.fallen, sink: soft(st.night) * (L.up ? 110 : 130), left, total: st.total, ptr: G.ptr, st}
      behind(() => { look.sky(c); if (!G.talk || G.pause) land(c) }); if (!quiet) signs(); if (!G.talk || G.pause) behind(() => land(c, true))
      if (!G.talk || G.pause) stores(10, L.top + (L.up ? 18 : 12), c.dark ? (n, v, d, x, y) => { const q = icon(n, L.big); sprite(q, x, y - q.h / 2); x = sayDark(v, x + q.w + 4, y - 4, W); return d && c.I.own ? sayDark((d > 0 ? '+' : '') + d, x + 2, y - 4, ICE) : x } : plainStore); if (!G.pause) pauseSign(c.dark ? W : N)
      look.before?.(c)
      const end = keys.find(k => k.id === 'end' || k.star); if (end || st.night < 1 || look.space) look.sun(c, end || {word: 'End turn', off: true}, spring1('_end', end && down(end) ? 1 : 0, dt).v)
      for (const k of keys) {
        if (k === end || k.bare) continue
        const p = down(k), sp = spring1(k.id, p ? 1 : 0, dt), age = G.t - sp.born, [x, y0] = centre(k)
        if (k.id === 'win') { look.star(c, x, y0 + Math.sin(G.t * 1.7) * 2, k.w / 2 - 4 + sp.v * 6, p); continue }
        look.moon(c, k, x, y0 + (1 - out3(age / .3)) * 60 + Math.sin(G.t * 1.4 + k.x * .05) * 1.5 + (k.id === 'faster' ? 5 : 0), Math.round((k.id === 'faster' ? 25 : k.r || 20) * (1 - sp.v * .1)), p || hot(k), shaking(k))
      }
      if (words1) infoBox(words1.name, words1.body, Math.min(...keys.filter(k => k.slot[0] === 'r' || k.slot === 'b9').map(k => k.y - (k.slot[0] === 'r' ? 5 : 0)), L.h - 80) - 8, words1.o)
    },
  }
}
const star = (x, y, r, turn, c, n = 12, deep = .72) => poly(c, Array.from({length: n * 2}, (_, i) => { const a = i / n * Math.PI + turn, q = i % 2 ? r * (typeof deep === 'function' ? 1 : deep) : typeof deep === 'function' ? r * deep(i / 2) : r; return [x + Math.cos(a) * q, y + Math.sin(a) * q] }))
/** What a moon carries: a rank, a house, or a thing with its price. */
const carry = (k, x, y, r, ink, close = false) => { if (k.big) say(k.big, x + (L.up ? 1 : 0), y - (L.up ? 9 : 4), ink, L.up, .5); else if (k.text) { mark(k.icon, x, y - 6, false, {ink}); say(k.text, x, y + 2, ink, false, .5) } else if (k.o) { mark(k.icon, x, y - 14, false, {ink}); say(k.word, x, y - 4, ink, false, .5); priced(k, x, y + 10, ink) } else if (k.icon && (k.tile !== undefined || k.sign)) mark(k.icon, x, y, r > 18 && !close, {ink}); else say(k.word, x, y - 4, ink, false, .5) }
const nightSky = far => { for (const [a, b, k] of STAR) if (far(a * L.w, b * L.h)) px(a * L.w, b * L.h, k ? ICE : W) }
const flag = (x, y, ink = N) => { mark('win', x, y - 8, true, {ink}); say('Win', x, y + 7, ink, false, .5) }

const sayDark = (s, x, y, c, align = 0) => { x = Math.round(x - wide(s) * align); for (const [u, v] of [[-1, 0], [1, 0], [0, -1], [0, 1]]) say(s, x + u, y + v, N); return say(s, x, y, c) }


// ================================================================ the sky of the match: blue in the own turn, dark in his
const T2 = 2 * Math.PI, rnd = i => { const q = Math.sin(i * 127.1 + 3.7) * 43758.5453; return q - Math.floor(q) }
const hump = n => Math.sin(Math.PI * clamp(n)), up0 = () => -Math.PI / 2 - (L.up ? 0 : .75)
const space = () => { rect(0, 0, L.w, L.h, N); nightSky(() => true) }

// ================================================================ GATE: all keys are hexagons, as the tiles are. The end of the turn is something else: a thing of space, neither round nor a tile.
{
  const hex = HEX
  /** The middle of the star that ends the turn, and the upper edge of its word. */
  const end = () => L.up ? {x: L.w / 2, y: L.h - 68, word: L.h - 48} : {x: L.w - 54, y: L.h - 53, word: L.h - 36}
  /** One key. */
  const cell = (x, y, r, [edge, face], day) => { poly(day && edge !== W ? N : edge, hex(x, y, r + 4)); poly(face, hex(x, y, r + 2.4)) }
  const used = c => c.I.own ? 1 - c.left / c.total : 0
  const follow = (c, name, to, fast = 6) => c.st[name] = lerp(c.st[name] ?? to, to, 1 - Math.exp(-c.dt * fast))
  const spark = (x, y, r, tone, turn = 0, thin = .22) => { const p = Array.from({length: 8}, (_, i) => { const a = i * Math.PI / 4 + turn, q = i % 2 ? r * thin : r; return [x + Math.cos(a) * q, y + Math.sin(a) * q] }); poly(N, p.map(([u, v]) => [x + (u - x) * 1.25, y + (v - y) * 1.25])); poly(tone, p) }
  /** The end of the turn: a star that stands on its word. It grows with each unit, but never comes nearer to the word. */
  const endStar = (c, k, v = 0, tone = W) => { const e = end(), large1 = L.up && wide(k.word, true) < L.w - (k.star ? 130 : 124) && !(G.talk && L.w < 256), wy = e.word + (L.up && !large1 ? 5 : 0), big = L.up ? 1 : .8, r = (k.lit ? 17 + Math.sin(G.t * 5) * 1.4 : 14 + (k.star ? 0 : used(c) * 3) + (tone === BLUE ? Math.sin(G.t * 4) * 1.5 : 0)) * big + v * 3, y = e.word - 4 - r; if (k.lit) spark(e.x, y, r * .6, c.dark ? ICE : S, Math.PI / 4); spark(e.x, y, r, c.white ? N : tone); for (const [a, b] of [[-1, 0], [1, 0], [0, -1], [0, 1]]) say(k.word, e.x + a, wy + b, c.white ? W : c.dark ? N : ICE, large1, .5); say(k.word, e.x, wy, c.dark ? W : N, large1, .5) }
  /** Where the star of a unit stands: how far from the middle of the planet, and at which angle. Above the bar of land, where the screen shows it. */
  const orbit = (i, n, seed) => { const e = edgeOf(), r = e.r + 50 + i % 4 * 9, side = Math.acos(clamp((Math.min(e.x, L.w - e.x) - 12) / r)); return [r, -Math.PI + side + (i + .3 + rnd(i + seed) * .4) / n * (Math.PI - 2 * side)] }
  /** The units used in this turn, each with the moment its star is born. Undo takes it back. */
  const marks = c => { const {st, I} = c, key = I.turn + ':' + G.id; if (st.key !== key && I.own) { st.key = key; st.born = []; st.seed = I.turn * 13 } if (I.own) { const many = c.total - c.left; while (st.born.length < many) st.born.push(G.t + .45); st.born.length = many } return st.born || [] }
  const count = c => Math.max(3, c.total)
  /** Outside a match: the star for the next step, hexagons for the rest, on the dark of space. */
  spaceKeys = ({dt, keys, down, hot, dark = true, white = false}) => { forget(keys); const c = {dark, white, dt, I: G.info, st: {}}; for (const k of keys) { if (k.bare) continue; const p = down(k), sp = spring1(k.id, p ? 1 : 0, dt), [x, y] = centre(k); if (k.star) endStar(c, k, sp.v); else { { const y1 = y + (1 - out3((G.t - sp.born) / .3)) * 60, r = Math.round(k.r * (1 - sp.v * .1)); if (k.side) sideKey(c, k, x, y1, r, p || hot(k), shaking(k)); else { cell(x, y1, r, k.dear ? [S, N] : p || hot(k) ? [W, S] : [ICE, S]); carry(k, x + shaking(k), y1, r, k.dear ? ICE : W) } } } } }
  const sideKey = (c, k, x, y, r, on, sx = 0) => { cell(x, y, r, on ? [W, S] : k.off ? [S, N] : [ICE, S], !c.dark); if (k.big) say(k.big, x + sx + (L.up ? 1 : 0), y - (L.up ? 9 : 4), W, L.up, .5); else TRI[k.icon] ? tri(x + sx, y, L.big ? 11 : 7, TRI[k.icon], W) : mark(k.icon, x + sx, y, L.big, {ink: k.off ? ICE : W}); const ty = y + r + 7; for (const [a, b] of [[-1, 0], [1, 0], [0, -1], [0, 1]]) say(k.word, x + a, ty + b, c.dark ? N : ICE, false, .5); say(k.word, x, ty, c.dark ? k.off ? ICE : W : k.off ? S : N, false, .5) }
  const gate = own => sunset({space: true, out: true, sun(c, k, v) { c.st.lit = k.lit; if (!k.off) endStar(c, k, v) },
    moon(c, k, x, y, r, on, sx) { if (k.id === 'faster') return endStar(c, k, 0, BLUE); if (k.side) return sideKey(c, k, x, y, r, on, sx); cell(x, y, r, on ? [W, S] : [ICE, S], !c.dark); carry(k, x + sx, y, r, k.dear ? ICE : W) },
    star(c, x, y, r) { star(x, y, r + 2, Math.PI / 4, N, 8, .8); star(x, y, r, Math.PI / 4, W, 8, .8); flag(x, y) },
    ...own})

  // ---- Trails: the sky turns around the planet, as on a picture that was exposed all night. In the own turn all stars stand still. When it ends the sky turns, and it goes on turning while Blue moves.
  {
    const sky = Array.from({length: 84}, (_, i) => ({a: rnd(i) * T2, q: Math.sqrt(rnd(i + 100)), v: rnd(i + 200)}))
    const trail = (e, r, a, len, tone, thick) => { const n = Math.ceil(len * r); for (let i = 0; i <= n; i++) { const b = a - i / r, q = i / (n || 1), x = Math.round(e.x + Math.cos(b) * r), y = Math.round(e.y + Math.sin(b) * r); if (x < -2 || y < -2 || x > L.w + 2 || y > L.h + 2) continue; const c = tone(q, i); if (c === null) continue; px(x, y, c); if (thick) { px(x + 1, y, c); px(x, y + 1, c) } } }
    SKINS.trails = gate({
      sky(c) {
        const {night, st} = c; rect(0, 0, L.w, L.h, ICE); const born = marks(c); if (!night) return
        const e = edgeOf(), blue = night > .5 && !c.I.own, far = Math.hypot(Math.max(e.x, L.w - e.x), Math.max(e.y, L.h - e.y)), part = follow(c, 'part', c.I.own ? st.lit ? 1 : used(c) : .35, 3), dusk = e.r + soft(night) * (far - e.r + 30); disc(e.x, e.y, dusk, N)
        st.spin ??= 0; if (!c.I.own && !G.still) st.spin += c.dt * (blue ? -.22 : .5) * (1 + hump(night) * 9)
        const way = blue ? -1 : 1, more = hump(night) * (c.I.own ? 1.5 : 5)
        for (const s1 of sky) { const r = e.r + 46 + s1.q * Math.max(40, far - e.r - 46); if (r > dusk) continue; const len = .012 + part * (.25 + s1.v * .55) + more; trail(e, r, s1.a + st.spin * (.8 + s1.v * .4) + (way < 0 ? len : 0), Math.min(len, T2), q => { if (way < 0) q = 1 - q; return blue ? q < .12 ? W : q < .6 ? BLUE : S : q < .1 ? W : q < .45 ? ICE : S }, false) }
        if (!blue) born.forEach((at, i) => { const t = clamp((G.t - at) / .6); if (!t) return; const [r, a0] = orbit(i, count(c), st.seed); if (r > dusk) return; const a = a0 + night * night * 2.5; trail(e, r, a, (.5 + part * .7) * t + more, q => q < .5 ? W : q < .8 ? ICE : S, true); spark(e.x + Math.cos(a) * r, e.y + Math.sin(a) * r, 7 + (1 - t) * 8, W) })
      },
      // what a unit has done runs into the star, and the star grows
      before(c) { const e = end(); for (const f of c.fallen) { const t = (G.t - f.at) / .4; if (t >= 1) continue; const q = soft(t); spark(lerp(f.x, e.x, q), lerp(f.y, e.word - 20, q), 9 * (1 - q * .4), W) } },
    })
  }

}
