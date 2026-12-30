// The store: a comb of races, then a window that plays what is chosen in the comb of things.
// Needs ../kit.js before it, and PICS: what the game drew, from data.js. All numbers are pixels of the picture.
// A tone is 0 to 11 of the planet of ice; the planet of another race has twelve of its own, 12 higher for each.
const L = {w: 260, h: 562, up: true, top: 32, low: false}
const frac = v => v - Math.floor(v)
const poly = (c, o) => { let top = 1e9, low = -1e9; for (const [, y] of o) { top = Math.min(top, y); low = Math.max(low, y) } for (let y = Math.max(0, Math.floor(top)); y <= Math.min(P.h - 1, Math.ceil(low)); y++) { const m = y + .5, xs = []; o.forEach(([a, b], i) => { const [u, v] = o[(i + 1) % o.length]; if (b > m !== v > m) xs.push(a + (u - a) * (m - b) / (v - b)) }); xs.sort((a, b) => a - b); for (let i = 0; i + 1 < xs.length; i += 2) { const a = Math.round(xs[i]), b = Math.round(xs[i + 1]); if (b > a) rect(a, y, b - a, 1, c) } } }
/** Fills a shape, with a border of exactly one pixel just inside it. */
const trace = (inside, x0, y0, x1, y1, fill, edge) => {
  const w = x1 - x0 + 3, h = y1 - y0 + 3, m = new Uint8Array(w * h); for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) m[y * w + x] = inside(x0 + x - 1, y0 + y - 1) ? 1 : 0
  for (let y = 1; y < h - 1; y++) for (let x = 1; x < w - 1; x++) { const i = y * w + x; if (m[i]) px(x0 + x - 1, y0 + y - 1, m[i - 1] && m[i + 1] && m[i - w] && m[i + w] ? typeof fill === 'function' ? fill(x0 + x - 1, y0 + y - 1) : fill : edge) }
}
const inHex = (cx, cy, r) => (x, y) => { const dx = Math.abs(x - cx), dy = Math.abs(y - cy); return dx <= r * .866 && dy <= r - dx * .5774 }
const hexa = (cx, cy, r, face, edge) => trace(inHex(cx, cy, r), cx - r, cy - r, cx + r, cy + r, face, edge)
const spark = (x, y, r, tone) => { const p = Array.from({length: 8}, (_, i) => { const a = i * Math.PI / 4, q = i % 2 ? r * .22 : r; return [x + .5 + Math.cos(a) * q, y + .5 + Math.sin(a) * q] }); poly(N, p.map(([u, v]) => [x + .5 + (u - x - .5) * 1.25, y + .5 + (v - y - .5) * 1.25])); poly(tone, p) }
const plate = (x, y, w, h) => { cut(x - 1, y - 1, w + 2, h + 2, N, 3); cut(x, y, w, h, W, 3) }
const sayRim = (s, x, y, c, big, align) => { for (const [u, v] of [[-1, 0], [1, 0], [0, -1], [0, 1]]) say(s, x + u, y + v, N, big, align); say(s, x, y, c, big, align) }
/** Big letters. A script that has none gets its small ones twice as large. */
const drawn = s => [...s].every(c => c === ' ' || SHEET['letters-big'][c])
const wideBig = s => drawn(s) ? wide(s, true) : [...s].reduce((w, c) => w + glyph(c).w * 2 + 2, -2)
const sayBig = (s, x, y, c, align = 0) => { if (drawn(s)) return say(s, x, y, c, true, align); x = Math.round(x - wideBig(s) * align); for (const k of s) { const g = twice(glyph(k)); sprite(g, x, y - 4, {ink: c}); x += g.w + 2 } }

// ---------------------------------------------------------------- what the game drew
/** By name: g-home-view the ground, h-race-home-view its houses and u-race-view its units as layers, 255 where nothing is, house-race a base alone. */
const PICS = {}
const unpack = bytes => { for (const [name, [w, h, sky, fx, fy, at]] of Object.entries(DATA.pics)) PICS[name] = {w, h, sky, f: [fx, fy], t: bytes.subarray(at, at + w * h)} }

// ---------------------------------------------------------------- words
const TEXT = {
  en: {store: 'Store', kinds: ['Units', 'Buildings', 'Planet'], use: 'In use', own: 'Yours', buy: 'Buy', wear: 'Use', back: 'Back', map: 'Map', win: 'Win {galaxy}', short: n => `${n} coin${n > 1 ? 's' : ''} short`},
  de: {store: 'Laden', kinds: ['Ein~heiten', 'Gebäude', 'Planet'], use: 'Gewählt', own: 'Gekauft', buy: 'Kaufen', wear: 'Wählen', back: 'Zurück', map: 'Karte', win: 'Erst {galaxy} gewinnen', short: n => `${n} ${n > 1 ? 'Münzen fehlen' : 'Münze fehlt'}`},
  ru: {store: 'Магазин', kinds: ['Отряды', 'Здания', 'Пла~нета'], use: 'Выбрано', own: 'Куплено', buy: 'Купить', wear: 'Выбрать', back: 'Назад', map: 'Карта', win: 'Победите {galaxy}', short: n => `Не хватает ${n}`},
  ja: {store: 'ストア', kinds: ['ユニット', '建物', '星'], use: '使用中', own: '入手', buy: '買う', wear: '使う', back: '戻る', map: 'マップ', win: '{galaxy}に勝利', short: n => `コインが${n}不足`},
}
let T = TEXT.en

// ---------------------------------------------------------------- what is for sale
const ROCKS = ['Tuff', 'Obsidian', 'Galena', 'Amber', 'Flint', 'Granite', 'Pumice', 'Slate', 'Chert', 'Gneiss', 'Schist', 'Marl', 'Jasper']
const LOOKS = ['basalt', 'keep', 'saucer', 'tether', 'shell', 'fortress'], HOMES = ['ice', 'lava', 'moss', 'moor', 'pearl', 'sand'], KIND = ['units', 'buildings', 'planet']
const SIGNS = [['key-rank-1', 'key-rank-2', 'key-rank-3'], ['base', 'tower', 'high-tower'], ['free']]
/** now: five races with one of each. full: twelve with three, three and one. The races after Granite only fill places. */
const start = full => ({full, coins: full ? 14 : 12, open: full ? 9 : 3, have: full ? ['1 0 0', '1 2 0', '3 1 0', '5 2 0', '7 0 1', '7 0 2', '2 1 0', '7 1 0'] : ['1 0 0', '1 2 0'], use: full ? ['7 0 1', '3 1 0', '5 2 0'] : ['1 0 0', '0 1 0', '0 2 0'], screen: 'comb', at: 1, kind: 0, skin: 0})
/** How the skin of a race looks: 0 to 5 of LOOKS. */
const lookOf = (i, s = 0) => { const own = i < 6 ? i : 1 + i * 2 % 5; return own && s ? 1 + (own - 1 + s * 2) % 5 : own }
const races = st => ROCKS.slice(0, st.full ? 13 : 6).map((name, i) => { const many = st.full && i ? 3 : 1
  const kinds = [[6, many], [10, many], [4, 1]].map(([cost, n], k) => Array.from({length: n}, (_, s) => { const id = `${i} ${k} ${s}`; return {id, price: i ? cost + (s ? 2 : 0) : 0, state: st.use.includes(id) ? 'use' : !i || st.have.includes(id) ? 'own' : 'sale'} }))
  return {name, i, open: i <= st.open, kinds, used: kinds.some(k => k.some(t => t.state === 'use'))} })
const chosen = st => { const race = races(st)[st.at], thing = race.kinds[st.kind][st.skin]; return {race, thing, dear: thing.state === 'sale' && thing.price > st.coins} }
/** What the own side wears, with what is tried on in the place of its kind: units, buildings, planet as 0 to 5. */
const worn = st => st.use.map((id, k) => { const [i, , s] = (k === st.kind && st.screen === 'race' ? `${st.at} ${k} ${st.skin}` : id).split(' ').map(Number); return lookOf(i, s) })
const step = st => { const {race, thing, dear} = chosen(st); return st.screen === 'comb' ? race.open ? race.name : '' : !race.open || dear || thing.state === 'use' ? '' : thing.state === 'own' ? T.wear : T.buy }
const why = st => { const {race} = chosen(st); return race.open ? '' : T.win.replace('{galaxy}', race.name) }
/** A tap, a key: what it changes. */
const press = (st, id) => { const [what, a, b] = id.split(':'), {race, thing, dear} = chosen(st)
  if (what === 'race') { if (st.at === +a && race.open) Object.assign(st, {screen: 'race', kind: 0, skin: 0}); else st.at = +a }
  else if (what === 'thing') Object.assign(st, {kind: +a, skin: +b})
  else if (what === 'back') st.screen = 'comb'
  else if (what === 'star' && st.screen === 'comb') { if (race.open) Object.assign(st, {screen: 'race', kind: 0, skin: 0}) }
  else if (what === 'star' && race.open && thing.state === 'sale' && !dear) { st.have.push(thing.id); st.coins -= thing.price }
  else if (what === 'star' && thing.state === 'own') st.use[st.kind] = thing.id }

// ---------------------------------------------------------------- parts
/** What can be pressed, filled anew with each picture: id, middle, reach. */
let KEYS = []
const space = () => { rect(0, 0, L.w, L.h, N); for (let i = 0; i < 150; i++) px(frac(Math.sin(i * 127.1) * 43758.5) * L.w, frac(Math.sin(i * 311.7) * 24634.6) * L.h, i % 3 ? ICE : W) }
const head = st => { const q = icon('coin', L.up), y = L.up ? L.top + 9 : 7; sprite(q, 10, y); say(st.coins, 10 + q.w + 5, y + q.h / 2 - 4, W); const p = icon('pause', L.up); sprite(p, L.w - 10 - p.w, y + (q.h - p.h) / 2, {ink: W}) }
const beside = (id, sign, word, left = false) => { const r = L.up ? 23 : 19, [x, y] = L.up ? [34, L.h - 66] : left ? [L.w - 110, L.h - 50] : [L.w - 54, L.h - 106]; hexa(x, y, r, S, ICE); mark(sign, x, y, L.up, {ink: W}); sayRim(word, x, y + r + 3, W, false, .5); KEYS.push({id, x, y, r}) }
/** The next step: a star on its word. Without one, a short line says why. */
const end = st => { const word = step(st), x = Math.round(L.up ? L.w / 2 : L.w - 54), wy = L.up ? L.h - 48 : L.h - 36, r = L.up ? 14 : 11
  if (word) { const big = L.up && wideBig(word) < L.w - 130; spark(x, wy - 4 - r, r, W); for (const [u, v] of [[-1, 0], [1, 0], [0, -1], [0, 1], [0, 0]]) big ? sayBig(word, x + u, wy + v, u || v ? N : W, .5) : say(word, x + u, wy + v + (L.up ? 5 : 0), u || v ? N : W, false, .5); KEYS.push({id: 'star', x, y: wy - 8, r: 30}) }
  else { const s = why(st), room = L.up ? L.w - 120 : 100, lines = wide(s) > room ? rows(s, room) : [s]; lines.forEach((l, i) => sayRim(l, Math.min(x, L.w - 6 - wide(l) / 2), wy + (L.up ? 5 : 0) + (i - lines.length + 1) * 12, W, false, .5)) } }
const price = (n, x, y, c) => { const q = icon('coin-flat', false), w = wide(n) + 3 + q.w; say(n, x - w / 2, y, c); sprite(q, x - w / 2 + wide(n) + 3, y - 1, {ink: c}) }
/** The base of a race looks out of a hexagon, its galaxy stands below. Not won yet: nobody knows it. */
const house = (race, x, y, r, on) => {
  if (!race.open) { hexa(x, y, r, N, S); mark('guide', x, y, false, {ink: ICE}) } else { const pic = PICS['house-' + LOOKS[lookOf(race.i)]]; hexa(x, y, r, (a, b) => pic.t[(b - y + (pic.h >> 1)) * pic.w + a - x + (pic.w >> 1)] ?? W, on ? W : ICE) }
  sayRim(race.name, x, y + r + 6, race.open ? W : ICE, false, .5); if (race.used) rect(x - 1, y - r - 6, 3, 3, W); KEYS.push({id: 'race:' + race.i, x, y, r})
}
const RT = 34, GX = Math.round(RT * 1.732) + 4
/** Its word in a key: one row, or two where its language breaks it and one would come nearer than 4 to the edge. */
const label = word => wide(word.replace('~', '')) > Math.round(RT * 1.732) - 10 && word.includes('~') ? word.replace('~', '-~').split('~') : [word.replace('~', '')]
const tall = () => T.kinds.some(w => label(w).length > 1)
/** What can be bought: sign, word and price in a hexagon. In use: snow. Bought: no price. Not won yet: night. */
const thing = (st, race, k, s, x, y) => {
  const t = race.kinds[k][s], on = k === st.kind && s === st.skin, used = t.state === 'use', ink = !race.open ? ICE : used ? N : W, lines = label(T.kinds[k]), up = tall() ? 6 : 0
  hexa(x, y, RT + (on ? 4 : 0), !race.open ? N : used ? W : S, on ? W : race.open ? ICE : S)
  mark(SIGNS[k][s], x, y - 15 - up, false, {ink}); lines.forEach((l, i) => say(l, x, y - 4 - (lines.length - 1) * 6 + i * 12, ink, false, .5))
  if (t.state === 'sale') price(t.price, x, y + 11 + up, race.open && t.price <= st.coins ? ink : ICE); KEYS.push({id: `thing:${k}:${s}`, x, y, r: RT})
}
/** How the things of one race stand: rows of `per`, every second one shorter by one. */
const combOf = (race, per) => { const all = race.kinds.flatMap((skins, k) => skins.map((_, s) => [k, s])), list = []; for (let i = 0; i < all.length;) { const many = Math.min(all.length - i, list.length % 2 ? per - 1 : per); list.push(all.slice(i, i + many)); i += many } return list }
const rowHigh = () => RT * 1.5 + 5 + (tall() ? 12 : 0)
const combHigh = (race, per) => 2 * RT + (combOf(race, per).length - 1) * rowHigh()
/** All things of one race as a comb. x: its middle upright, its right edge lying. */
const things = (st, race, x, y, per) => {
  const up = L.up, x0 = x - per * GX + 4
  const keys = combOf(race, per).flatMap((row, j) => row.map(([k, s], n) => [k, s, Math.round(up ? x + (n - (row.length - 1) / 2) * GX : x0 + GX / 2 + (j % 2 ? GX / 2 : 0) + n * GX), Math.round(y + RT + j * rowHigh())]))
  for (const on of [false, true]) for (const [k, s, u, v] of keys) if ((k === st.kind && s === st.skin) === on) thing(st, race, k, s, u, v)
}
/** The window: the own side on its planet, with what is tried on. Houses and units lie as layers on the ground. */
const scene = (st, x, y, w, h) => {
  const [units, houses, home] = worn(st), view = KIND[st.kind], G = PICS[`g-${HOMES[home]}-${view}`], B = PICS[`h-${LOOKS[houses]}-${HOMES[home]}-${view}`], U = PICS[`u-${LOOKS[units]}-${view}`], base = home * 12
  const ox = G.w < w ? (G.w - w) >> 1 : Math.max(0, Math.min(G.w - w, G.f[0] - (w >> 1))), oy = G.h < h ? (G.h - h) >> 1 : Math.max(0, Math.min(G.h - h, G.f[1] - (h >> 1)))
  for (let b = 0; b < h; b++) for (let a = 0; a < w; a++) { const i = a + ox, j = b + oy, at = j * G.w + i, inside = i >= 0 && j >= 0 && i < G.w && j < G.h; px(x + a, y + b, base + (!inside ? G.sky : U.t[at] < 255 ? U.t[at] : B.t[at] < 255 ? B.t[at] : G.t[at])) }
}
const window_ = (st, race, t, x, y, pw, ph) => { plate(x, y, pw + 24, ph + 45); if (race.open) scene(st, x + 12, y + 12, pw, ph); else { rect(x + 12, y + 12, pw, ph, N); mark('guide', x + 12 + pw / 2, y + 12 + ph / 2, true, {ink: ICE}) } say(race.name, x + 12, y + ph + 24, N); const told = t.state === 'use' ? T.use : t.state === 'own' ? T.own : t.price > st.coins ? T.short(t.price - st.coins) : ''; say(told, x + 12 + pw, y + ph + 24, S, false, 1) }

// ---------------------------------------------------------------- the two screens
const comb = st => {
  const up = L.up, all = races(st), n = all.length, per = n <= 6 ? 3 : up ? 4 : 5, gx = up ? 58 : 54, gy = L.low ? 60 : up ? 68 : 64, list = []
  for (let i = 0; i < n;) { const many = Math.min(n - i, list.length % 2 && n > 6 ? per - 1 : per); list.push(all.slice(i, i + many)); i += many }
  const y0 = up ? L.top + (L.low ? 62 : 96) + (list.length < 3 && !L.low ? 34 : 0) : Math.round((L.h - 36 - (list.length - 1) * gy) / 2) + 6
  sayBig(T.store, L.w / 2, up ? L.top + (L.low ? 12 : 40) : 10, W, .5)
  list.forEach((row, j) => row.forEach((race, k) => house(race, Math.round(L.w / 2 + (k - (row.length - 1) / 2) * gx + (n > 6 ? 0 : (j % 2 - .5) * gx / 2)), y0 + j * gy, race.i === st.at ? 25 : 21, race.i === st.at)))
  beside('map', 'map', T.map)
}
const shop = st => {
  const up = L.up, {race, thing: t} = chosen(st), per = up ? Math.min(4, Math.floor((L.w - 8) / GX)) : L.w < 520 ? 3 : 4
  if (up) { const low = L.h - 90, y = L.top + (L.low ? 34 : 40), ph = Math.round(Math.max(60, Math.min(220, low - combHigh(race, per) - 12 - y - 45))); window_(st, race, t, 14, y, L.w - 52, ph); things(st, race, L.w / 2, y + ph + 45 + 12, per) }
  else { const pw = L.w - 14 - (per * GX - 4) - 12 - 14 - 24, y = 28; window_(st, race, t, 14, y, pw, L.h - y - 12 - 45); things(st, race, L.w - 14, 16, per) }
  beside('back', 'back', T.back, true)
}
/** One picture of the store into P. lang: en, de, ru, ja. */
const draw = (st, lang = 'en') => { T = TEXT[lang]; KEYS = []; space(); head(st); (st.screen === 'comb' ? comb : shop)(st); end(st) }
