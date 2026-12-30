// The store, drawn three ways. Needs ../kit.js before it. All numbers are pixels of the picture.
// A tone is 0 to 11 of the planet of ice; a planet of another race brings twelve of its own, 12 higher for each.
const L = {w: 260, h: 562, up: true, top: 32}
const frac = v => v - Math.floor(v)
const HEX = (x, y, r) => Array.from({length: 6}, (_, i) => [x + Math.cos(i * Math.PI / 3 + Math.PI / 6) * r, y + Math.sin(i * Math.PI / 3 + Math.PI / 6) * r])
const poly = (c, o) => { let top = 1e9, low = -1e9; for (const [, y] of o) { top = Math.min(top, y); low = Math.max(low, y) } for (let y = Math.max(0, Math.floor(top)); y <= Math.min(P.h - 1, Math.ceil(low)); y++) { const m = y + .5, xs = []; o.forEach(([a, b], i) => { const [u, v] = o[(i + 1) % o.length]; if (b > m !== v > m) xs.push(a + (u - a) * (m - b) / (v - b)) }); xs.sort((a, b) => a - b); for (let i = 0; i + 1 < xs.length; i += 2) { const a = Math.round(xs[i]), b = Math.round(xs[i + 1]); if (b > a) rect(a, y, b - a, 1, c) } } }
/** Fills a shape, with a border of exactly one pixel just inside it. */
const trace = (inside, x0, y0, x1, y1, fill, edge) => {
  const w = x1 - x0 + 3, h = y1 - y0 + 3, m = new Uint8Array(w * h); for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) m[y * w + x] = inside(x0 + x - 1, y0 + y - 1) ? 1 : 0
  for (let y = 1; y < h - 1; y++) for (let x = 1; x < w - 1; x++) { const i = y * w + x; if (m[i]) { const c = m[i - 1] && m[i + 1] && m[i - w] && m[i + w] ? typeof fill === 'function' ? fill(x0 + x - 1, y0 + y - 1) : fill : edge; if (c !== null) px(x0 + x - 1, y0 + y - 1, c) } }
}
const inHex = (cx, cy, r) => (x, y) => { const dx = Math.abs(x - cx), dy = Math.abs(y - cy); return dx <= r * .866 && dy <= r - dx * .5774 }
const hexa = (cx, cy, r, face, edge) => trace(inHex(cx, cy, r), cx - r, cy - r, cx + r, cy + r, face, edge)
const spark = (x, y, r, tone) => { const p = Array.from({length: 8}, (_, i) => { const a = i * Math.PI / 4, q = i % 2 ? r * .22 : r; return [x + .5 + Math.cos(a) * q, y + .5 + Math.sin(a) * q] }); poly(N, p.map(([u, v]) => [x + .5 + (u - x - .5) * 1.25, y + .5 + (v - y - .5) * 1.25])); poly(tone, p) }
const plate = (x, y, w, h) => { cut(x - 1, y - 1, w + 2, h + 2, N, 3); cut(x, y, w, h, W, 3) }
const sayRim = (s, x, y, c, big, align) => { for (const [u, v] of [[-1, 0], [1, 0], [0, -1], [0, 1]]) say(s, x + u, y + v, N, big, align); say(s, x, y, c, big, align) }

// ---------------------------------------------------------------- what the game drew
/** A planet of the game on the sky: its own sky, found from the upper edge, is left out. */
const paste = (raw, dx, dy) => { const {w, h, t} = raw; for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const c = t[y * w + x]; if (c < 128) px(dx + x, dy + y, raw.base + c) } }
/** Where its round edge is. */
const discOf = raw => { const {w, h, t} = raw; let x0 = w, x1 = 0, y0 = h, y1 = 0; for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) if (t[y * w + x] < 128) { x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y) } return {cx: Math.round((x0 + x1) / 2), cy: Math.round((y0 + y1) / 2), R: Math.round((y1 - y0) / 2)} }
/** What stands at u, v of a picture of the game, seen through a window with its middle at x, y. */
const through = (raw, u, v, x, y) => (a, b) => { const i = a - x + u, j = b - y + v; return i >= 0 && j >= 0 && i < raw.w && j < raw.h ? raw.base + (raw.t[j * raw.w + i] & 127) : raw.base + raw.sky }
/** The units of one picture on the buildings of another: what the units change, and nothing else. */
const mixed = (houses, units, bare) => { const t = Uint8Array.from(houses.t); for (let i = 0; i < t.length; i++) if (units.t[i] !== bare.t[i]) t[i] = units.t[i]; return {...houses, t} }

// ---------------------------------------------------------------- what is for sale
const ROCKS = ['Tuff', 'Obsidian', 'Galena', 'Amber', 'Flint', 'Granite', 'Pumice', 'Slate', 'Chert', 'Gneiss', 'Schist', 'Marl', 'Jasper']
const LOOKS = ['basalt', 'keep', 'saucer', 'tether', 'shell', 'fortress'], HOMES = {basalt: 'ice', keep: 'lava', saucer: 'moss', tether: 'moor', shell: 'pearl', fortress: 'sand'}
const KINDS = [['units', 'Units', 'key-rank-2'], ['buildings', 'Buildings', 'base'], ['planet', 'Planet', 'free']]
/** now: five races with one of each. full: twelve with three, three and one. have: 'race kind skin' of what is bought, use: of what is worn. */
const stock = (full, {coins, open, have, use, at, kind, skin = 0}) => {
  const races = ROCKS.slice(0, full ? 13 : 6).map((name, i) => { const look = i < 6 ? LOOKS[i] : LOOKS[1 + (i * 2) % 5], n = full && i ? 3 : 1, price = (base, k) => i ? base + (k ? 2 : 0) : 0
    const kinds = [[6, n], [10, n], [4, 1]].map(([base, many], k) => Array.from({length: many}, (_, s) => { const id = `${i} ${k} ${s}`; return {price: price(base, s), state: use.includes(id) ? 'use' : !i || have.includes(id) ? 'own' : 'sale'} }))
    return {name, look, i, open: i <= open, kinds, used: kinds.some(k => k.some(t => t.state === 'use'))} })
  const race = races[at], thing = race.kinds[kind][skin]
  return {races, race, at, kind, skin, thing, coins, dear: thing.state === 'sale' && thing.price > coins}
}

// ---------------------------------------------------------------- parts
const space = () => { rect(0, 0, L.w, L.h, N); for (let i = 0; i < 150; i++) px(frac(Math.sin(i * 127.1) * 43758.5) * L.w, frac(Math.sin(i * 311.7) * 24634.6) * L.h, i % 3 ? ICE : W) }
const head = m => { const big = L.up, q = icon('coin', big), y = L.up ? L.top + 9 : 7; sprite(q, 10, y); say(m.coins, 10 + q.w + 5, y + q.h / 2 - 4, W); const p = icon('pause', big); sprite(p, L.w - 10 - p.w, y + (q.h - p.h) / 2, {ink: W}) }
const sideKey = (x, y, sign, word) => { const r = L.up ? 19 : 15; hexa(x, y, r, S, ICE); mark(sign, x, y, L.up, {ink: W}); sayRim(word, x, y + r + 7, W, false, .5) }
/** The next step: a star on its word. */
const next = word => { if (!word) return; const x = L.up ? L.w / 2 : L.w - 54, wy = L.up ? L.h - 48 : L.h - 36, r = L.up ? 14 : 11; spark(Math.round(x), wy - 4 - r, r, W); sayRim(word, x, wy, W, L.up, .5) }
const back = (word = 'Back', sign = 'back') => L.up ? sideKey(34, L.h - 62, sign, word) : sideKey(L.w - 54, L.h - 106, sign, word)
const price = (n, x, y, c) => { const q = icon('coin-flat', false), w = wide(n) + 3 + q.w; say(n, x - w / 2, y, c); sprite(q, x - w / 2 + wide(n) + 3, y - 1, {ink: c}) }
/** A house of a race looks out of a hexagon. Not won yet: nobody knows it. */
const house = (S_, race, x, y, r, chosen) => { if (!race.open) { hexa(x, y, r, N, S); mark('guide', x, y, false, {ink: ICE}) } else { const pic = S_.house(race.look); hexa(x, y, r, through(pic, pic.at[0], pic.at[1] - 5, x, y), chosen ? W : ICE) } }
/** What can be bought looks out of a hexagon too, its word and its price below it. */
const thing = (S_, m, k, x, y, chosen) => {
  const skins = m.race.kinds[k], s = chosen ? m.skin : Math.max(0, skins.findIndex(t => t.state === 'use')), t = skins[s], r = chosen ? 33 : 29, [id, word, sign] = KINDS[k], open = m.race.open, home = S_.home
  if (!open) { hexa(x, y, r, N, S); mark(sign, x, y, true, {ink: ICE}) } else if (id === 'planet') { const pic = S_.small(HOMES[m.race.look]), d = discOf(pic); hexa(x, y, r, N, chosen ? W : ICE); paste(pic, x - d.cx, y - d.cy) } else { const pic = id === 'units' ? S_.squad(m.race.look, home) : S_.near(m.race.look, home), [u, v] = id === 'units' ? pic.ring[4 + s % 2] : pic.at; hexa(x, y, r, through(pic, u, v - (id === 'units' ? 9 : 7), x, y), chosen ? W : ICE) }
  let ty = y + (chosen ? r - 4 : r) + 6; if (skins.length > 1) skins.forEach((q, i) => rect(x - skins.length * 3 + 1 + i * 6, ty + 4, 4, 4, i === s ? W : S)); if (m.race.kinds.some(q => q.length > 1)) ty += 13
  sayRim(word, x, ty, open ? W : ICE, false, .5)
  if (t.state === 'sale') price(t.price, x, ty + 14, open && t.price <= m.coins ? W : ICE); else sayRim(t.state === 'use' ? 'In use' : 'Yours', x, ty + 14, t.state === 'use' ? W : ICE, false, .5)
}
/** One short line, only when there is something to say. */
const why = m => !m.race.open ? 'Win ' + m.race.name : m.dear ? `${m.thing.price - m.coins} coin${m.thing.price - m.coins > 1 ? 's' : ''} short` : ''
const step = m => !m.race.open || m.dear || m.thing.state === 'use' ? '' : m.thing.state === 'own' ? 'Use' : 'Buy'
const things = (S_, m, xs, y) => m.race.kinds.forEach((_, k) => thing(S_, m, k, xs[k], y, k === m.kind))
/** Every tone of the interface becomes that of the planet one stands at. */
const tinted = base => { for (let i = 0; i < P.t.length; i++) if (P.t[i] < 12) P.t[i] += base }

// ---------------------------------------------------------------- 1: the fitting room
const way1 = (S_, m) => {
  space(); const up = L.up, pl = S_.own(up), {cx, cy, R} = discOf(pl); paste(pl, 0, 0)
  const RW = R + (up ? 31 : 29), gap = up ? .5 : .46
  m.races.forEach((race, i) => { const d = i - m.at, a = d * gap; if (Math.abs(a) > 1.1) return; const x = Math.round(cx + RW * (up ? Math.sin(a) : Math.cos(a))), y = Math.round(cy + RW * (up ? Math.cos(a) : Math.sin(a))), r = d ? 19 : 24; house(S_, race, x, y, r, !d); if (race.used) { const [u, v] = up ? [x, y + r + 5] : [x + r + 4, y]; rect(u - 1, v - 1, 3, 3, W) } })
  head(m)
  if (up) { const ny = cy + RW + 35; say(m.race.name, cx, ny, W, true, .5); const ty = ny + 18 + 14 + 33; things(S_, m, [52, 130, 208], ty); sayRim(why(m), L.w / 2, L.h - 96, W, false, .5) }
  else { const x0 = cx + RW + 36; say(m.race.name, x0, 30, W, true, 0); things(S_, m, [x0 + 30, x0 + 92, x0 + 154], 100); sayRim(why(m), x0, 186, W, false, 0) }
  back(); next(step(m))
}

// ---------------------------------------------------------------- 2: the journey
const SKY = [[.5, 1], [.5, .8], [.1, .86], [.12, .62], [.9, .84], [.88, .6], [.5, .56], [.1, .36], [.5, .33], [.9, .36], [.14, .1], [.52, .1], [.9, .12]]
const WAYS = [[0, 1], [1, 2], [1, 4], [2, 3], [4, 5], [1, 6], [3, 7], [6, 8], [5, 9], [7, 10], [8, 11], [9, 12]]
const way2sky = (S_, m) => {
  space(); const up = L.up, [x0, y0, w, h] = up ? [40, L.top + 50, L.w - 80, 270] : [40, 30, 300, 230], at = i => [Math.round(x0 + SKY[i][0] * w), Math.round(y0 + SKY[i][1] * h)]
  for (const [a, b] of WAYS) if (a < m.races.length && b < m.races.length) { const [p, q] = [at(a), at(b)]; line(p[0], p[1], q[0], q[1], S, 2, 3) }
  m.races.forEach((race, i) => { const [x, y] = at(i), on = i === m.at; disc(x, y, 9, N); if (i % 4 === 1) { circle(x, y, 7, W); circle(x, y, 6, W); disc(x, y, 2, W) } else { circle(x, y, 8, ICE); disc(x, y, 5, W) } if (on) for (const [u, v] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) { rect(x + u * 14 - (u > 0 ? 4 : 0), y + v * 14, 5, 1, W); rect(x + u * 14, y + v * 14 - (v > 0 ? 4 : 0), 1, 5, W) }
    const own = race.kinds.flat().filter(t => t.state !== 'sale').length, all = race.kinds.flat().length; sayRim(race.name, x, y + 16, race.open ? W : ICE, false, .5); sayRim(race.open ? `${own} of ${all}` : 'Win ' + race.name, x, y + 29, ICE, false, .5) })
  head(m); const body = 'Looks for your side. Tap a galaxy.', bw = Math.min(L.w - 28, wide(body) + 24)
  if (up) { plate((L.w - bw) / 2, L.h - 152, bw, 47); say('Store', (L.w - bw) / 2 + 12, L.h - 140, N); say(body, (L.w - bw) / 2 + 12, L.h - 126, S) } else { plate(L.w - 34 - 142, 8, 142, 61); say('Store', L.w - 164, 20, N); words(body, L.w - 164, 34, 118, S) }
  back('Map', 'map'); next(m.race.name)
}
const way2 = (S_, m) => {
  space(); const up = L.up, home = HOMES[m.race.look], pl = S_.visit(m.race.open ? m.race.look : 'basalt', home, up), {cx, cy, R} = discOf(pl); paste(pl, 0, 0); head(m)
  if (up) { const ny = cy + R + 16; say(m.race.name, cx, ny, W, true, .5); things({...S_, home}, m, [52, 130, 208], ny + 18 + 14 + 33); sayRim(why(m), L.w / 2, L.h - 96, W, false, .5) }
  else { const x0 = cx + R + 34; say(m.race.name, x0, 30, W, true, 0); things({...S_, home}, m, [x0 + 30, x0 + 92, x0 + 154], 100); sayRim(why(m), x0, 186, W, false, 0) }
  back('Galaxies', 'galaxies'); next(step(m)); tinted(pl.base)
}

// ---------------------------------------------------------------- 3: the window
const way3comb = (S_, m) => {
  space(); head(m); const up = L.up, n = m.races.length, rows = up ? (n > 6 ? [4, 3, 4, 2] : [3, 3]) : n > 6 ? [5, 4, 4] : [3, 3], gx = up ? 58 : 54, gy = up ? 68 : 64, x0 = up ? L.w / 2 : 150, y0 = up ? L.top + (n > 6 ? 96 : 130) : n > 6 ? 62 : 92
  say('Store', up ? L.w / 2 : x0, up ? L.top + 40 : 10, W, true, .5)
  let i = 0; rows.forEach((many, row) => { for (let k = 0; k < many && i < n; k++, i++) { const race = m.races[i], on = i === m.at, x = Math.round(x0 + (k - (many - 1) / 2) * gx), y = y0 + row * gy, r = on ? 25 : 21; house(S_, race, x, y, r, on); if (race.used) rect(x - 1, y - r - 6, 3, 3, W); sayRim(race.name, x, y + r + 6, race.open ? W : ICE, false, .5) } })
  const own = m.race.kinds.flat().filter(t => t.state !== 'sale').length, all = m.race.kinds.flat().length, body = m.race.open ? `${all} looks. ${own ? own + (own > 1 ? ' are' : ' is') + ' yours.' : 'None is yours yet.'}` : 'Win ' + m.race.name + '.', bw = Math.max(wide(body), wide(m.race.name)) + 24
  if (up) { plate(Math.round((L.w - bw) / 2), L.h - 152, bw, 47); say(m.race.name, Math.round((L.w - bw) / 2) + 12, L.h - 140, N); say(body, Math.round((L.w - bw) / 2) + 12, L.h - 126, S) } else { plate(L.w - 34 - bw, 8, bw, 47); say(m.race.name, L.w - 22 - bw, 20, N); say(body, L.w - 22 - bw, 34, S) }
  back('Map', 'map'); next(m.race.open ? m.race.name : '')
}
const way3 = (S_, m) => {
  space(); head(m); const up = L.up, [id, word] = KINDS[m.kind], all = m.race.kinds.flat(), at = m.race.kinds.slice(0, m.kind).flat().length + m.skin, t = m.thing
  const [pw, ph] = up ? [L.w - 52, 220] : [250, 176], x = up ? 14 : 22, y = up ? L.top + 44 : 34, high = ph + 12 + 12 + 9 + 14 + 9 + 12
  plate(x, y, pw + 24, high); const pic = S_.scene(m.race.look, id, m.skin, pw, ph); for (let b = 0; b < ph; b++) for (let a = 0; a < pw; a++) px(x + 12 + a, y + 12 + b, pic.base + (pic.t[b * pic.w + a] & 127))
  const ty = y + 12 + ph + 12; say(m.race.name + ' ' + word.toLowerCase(), x + 12, ty, N); say(`${at + 1} of ${all.length}`, x + 12 + pw, ty, S, false, 1)
  if (t.state === 'sale') { const s = why(m) || t.price + ' coins'; say(s, x + 12, ty + 14, S) } else say(t.state === 'use' ? 'In use' : 'Yours', x + 12, ty + 14, S)
  const py = y + high + (up ? 30 : 0), keys = up ? [[44, py], [L.w - 44, py]] : [[x + pw + 24 + 34, 60], [x + pw + 24 + 34, 120]], r = up ? 19 : 15
  keys.forEach(([u, v], i) => { hexa(u, v, r, S, ICE); const q = up ? 9 : 6, d = i ? 1 : -1; for (let j = -q; j < q; j++) { const len = Math.round(1.5 * q * (1 - Math.abs(j + .5) / q)); rect(d > 0 ? u - q / 2 : u + q / 2 - len, v + j, len, 1, W) } sayRim(i ? 'Next' : 'Before', u, v + r + 7, W, false, .5) })
  if (up) all.forEach((q, i) => rect(L.w / 2 - all.length * 4 + 1 + i * 8, py - 2, 5, 5, i === at ? W : q.state === 'sale' ? S : ICE))
  back(); next(step(m))
}
if (typeof module !== 'undefined') module.exports = {}
