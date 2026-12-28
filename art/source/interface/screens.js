// The screens beside match, end and map: guide, skills, free play and title. The same star, hexagons and plate as everywhere.
const SCREENS = (() => {
/** A small scene of the game that plays what the words say. */
let shot = {at: -1}
const scene = (what, x, y, w, h) => { const beat = Math.floor(G.t * 12), key = [what, w, h].join(); if (shot.key !== key || shot.beat !== beat) shot = {key, beat, t: grab(X.shown(what, w, h, shot.key === key ? Math.min(.2, G.t - shot.at) : 0)), at: G.t}; for (let v = 0; v < h; v++) for (let u = 0; u < w; u++) px(x + u, y + v, shot.t[v * w + u]) }
const dark = () => { stars(N, S, ICE) }

// ---------------------------------------------------------------- guide: a page for each thing one has met, and one for each thing a planet gave
/** Pages of the towers come with the first of them. What was asked for is there too. */
const pages = () => BOOK.map((b, i) => i).filter(i => i < 8 || i === G.page || ALL.some(p => p.gives === BOOK[i].key && G.best[p.id]))
const turn = by => { const all = pages(), k = all.indexOf(G.page); G.page = all[(k + by + all.length) % all.length]; sfx(by > 0 ? 'step' : 'tap'); return true }
const guide1 = {
  keys: seat => seat({id: 'before', icon: 'before', word: 'Before', act: () => turn(-1)}, {id: 'next', icon: 'play', word: 'Next', act: () => turn(1)}, {id: 'leave', word: 'Back', main: true, lit: true, act: () => act('leave')}),
  swipe: turn,
  draw() {
    dark(); const all = pages(), b = BOOK[G.page], PAD = 12, up = L.up, w = up ? L.w - 24 : L.w - 124, x = 12, room = w - 2 * PAD, most = Math.max(...BOOK.map(b => rows(b.text, room).length)), y = up ? L.top + 34 : 12
    const words = 9 + 14 * most + 2 * PAD, h = up ? Math.min(L.h - 108 - y, Math.round(w * 1.2) + words) : L.h - 24, sh = h - words - 5, text = rows(b.text, room)
    if (up) say('Guide', L.w / 2, L.top + 9, W, true, .5)
    plate(x, y, w, h); scene(b.scene, x + 5, y + 5, w - 10, sh); const ty = y + sh + 5 + PAD
    say(b.name, x + PAD, ty, N); say(`${all.indexOf(G.page) + 1} of ${all.length}`, x + w - PAD, ty, S, false, 1); text.forEach((l, i) => say(l, x + PAD, ty + 14 + i * 14, S))
  },
}

// ---------------------------------------------------------------- skills: the tree is a constellation. What is learnt shines, and light has climbed to it
let tree = []
const CHAIN = [[0, 1], [2, 3, 4], [5, 6, 7], [8, 9]]
const spot1 = i => { const c = CHAIN.findIndex(q => q.includes(i)), t = CHAIN[c].indexOf(i), up = L.up, room = up ? L.w - 24 : 232, x = 12 + room * (c + .5) / 4 + [0, 3, -3][t], low = up ? L.top + 236 : L.h - 52, step = up ? 72 : 82; return [Math.round(x), low - t * step] }
const load = () => { tree = JSON.parse(txt(X.skills())) }
const skills1 = {
  enter() { load(); const i = tree.findIndex(k => k.how === 'open'); G.skill = i < 0 ? 0 : i; G.climbs = null },
  keys(seat, out) {
    if (!tree.length) load(); const q = tree[G.skill]
    tree.forEach((k, i) => { const [x, y] = spot1(i); out.push({id: 's' + i, bare: true, slot: 'n' + i, x: x - 24, y: y - 20, w: 48, h: 54, act: () => { G.skill = i; sfx('choose') }}) })
    return seat({id: 'leave', icon: 'back', word: 'Back', act: () => act('leave')}, ...(q.how === 'open' ? [{id: 'learn', word: 'Learn', main: true, lit: true, act: () => { if (X.learn(G.skill)) { heardThere(); sfx('rank'); refresh(); load(); G.climbs = {i: G.skill, at: G.t} } }}] : []))
  },
  draw(dt, g) {
    dark(); const up = L.up, q = tree[G.skill], I = G.info
    say('Skills', up ? L.w - 12 : 240, L.top + (up ? 9 : 6), W, true, up ? 1 : 1); if (I.ore !== undefined) { const s = icon('ore', L.big), x = sayDark(I.ore, 14 + s.w, L.top + 14, W); sprite(s, 10, L.top + 18 - s.h / 2); if (I.dore) sayDark((I.dore > 0 ? '+' : '') + I.dore, x + 2, L.top + 14, ICE) }
    tree.forEach((k, i) => { if (k.before < 0) return; const [x, y] = spot1(i), [u, v] = spot1(k.before), t = G.climbs?.i === i ? clamp((G.t - G.climbs.at) / .5) : 1; line(u, v, x, y, S, 1, 2); if (k.how === 'learnt') { line(u, v, lerp(u, x, t), lerp(v, y, t), W); line(u + 1, v, lerp(u, x, t) + 1, lerp(v, y, t), W) } })
    tree.forEach((k, i) => {
      const [x, y] = spot1(i), on = i === G.skill, learnt = k.how === 'learnt', open = k.how === 'open', missing = k.how === 'missing', r = 17
      const face = learnt ? W : open ? S : N, big = on ? 4 : 0; poly(on || learnt ? W : S, HEX(x, y, r + 2 + big)); if (!learnt) poly(face, HEX(x, y, r + .4 + big)); if (!on && learnt) poly(W, HEX(x, y, r))
      mark(missing ? 'guide' : GIFT[SKILL[i]][0], x, y, true, {ink: learnt ? N : open ? W : missing ? S : ICE}); sayDark(k.name, x, y + r + 9, on ? W : ICE, .5)
    })
    const PAD = 12, w = up ? L.w - 24 : 130, x = up ? 12 : 252, y = up ? L.top + 280 : 34, sw = up ? 96 : w - 10, sh = up ? 76 : 92, tx = up ? x + sw + 5 + PAD : x + PAD, room = up ? w - sw - 5 - 2 * PAD : w - 2 * PAD, text = rows(q.line, room), why = q.how === 'learnt' ? ['Learnt.'] : q.how === 'open' ? [] : rows(q.why, room), price = q.how === 'open' || q.how === 'dear'
    const lines = 9 + 14 * (text.length + why.length) + (price ? 14 : 0), h = up ? Math.max(sh + 10, lines + 2 * PAD) : sh + 5 + lines + 2 * PAD, ty = up ? y + PAD : y + 5 + sh + PAD
    plate(x, y, w, h); scene(100 + G.skill, x + 5, y + 5, sw, up ? h - 10 : sh); say(q.name, tx, ty, N); let v = ty + 14; for (const l of text) { say(l, tx, v, S); v += 14 } if (price) { const e = say(q.price, tx, v, N); sprite(small.ore, e + 3, v - 2); v += 14 } for (const l of why) { say(l, tx, v, N); v += 14 }
  },
}

// ---------------------------------------------------------------- free play: a planet from a number. The same number is always the same planet
const other = () => { G.free.planet = Math.floor(rnd(G.free.planet + G.t) * 10000); make1(); sfx('step') }
const make1 = () => { const f = G.free; if (f.size === 4 && f.rivals > 2) f.rivals = 1; X.free(f.size, f.rivals, f.sharp, f.planet); fresh() }
const steps = (key, from, to) => { G.free[key] = G.free[key] >= to ? from : G.free[key] + 1; make1(); sfx('choose') }
const digits = () => { const t = G.free.typed, n = t.length; return n === 0 ? [4, 6] : n === 1 ? [1, t[0] === 4 ? 2 : 3] : n === 2 ? [1, 3] : [0, 9] }
const free1 = {
  enter() { G.free.typed = null; Object.assign(turning, {lon: 0, lat: 0, vx: 40, vy: 0, held: false, idle: 0, near: 1}); make1() },
  keys(seat, out) {
    const f = G.free, t = f.typed
    if (t) {
      const [a, b] = digits(); for (let i = 0; i < 10; i++) { const n = (i + 1) % 10, row = i < 5 ? 0 : 1, on = n >= a && n <= b, d = L.up ? 46 : 40, cx = (L.up ? L.w / 2 : 118) + (i % 5 - 2 + (row ? .25 : -.25)) * d, cy = (L.up ? L.h - 172 : L.h - 84) + row * d * .87, r = L.up ? 20 : 17; out.push({id: 'd' + n, big: String(n), dear: !on, slot: 'r' + i, r, cx, cy, x: cx - r, y: cy - r, w: 2 * r, h: 2 * r, act: () => { if (!on) { G.shake = G.t; return sfx('no') } t.push(n); sfx('step'); if (t.length === 7) { Object.assign(f, {size: t[0], rivals: t[1], sharp: t[2], planet: +t.slice(3).join(''), typed: null}); make1() } }}) }
      return seat({id: 'nofind', icon: 'back', word: 'Back', act: () => { f.typed = null; sfx('tap') }}, ...(t.length ? [{id: 'undig', icon: 'undo', word: 'Undo', act: () => { t.pop(); sfx('tap') }}] : []))
    }
    seat({id: 'leave', icon: 'map', word: 'Map', act: () => { G.back = {screen: 'map', at: 'all'}; act('leave') }}, {id: 'find', icon: 'next', word: 'Find', act: () => { f.typed = []; sfx('tap') }}, {id: 'playfree', word: 'Play', main: true, lit: true, act: () => act('playfree')})
    ;[['size', f.size, 'Size', () => steps('size', 4, 6)], ['rivals', f.rivals, 'Rivals', () => steps('rivals', 1, f.size === 4 ? 2 : 3)], ['sharp', f.sharp, 'Sharp', () => steps('sharp', 1, 3)], ['other', '', 'New', other]].forEach(([id, n, word, go], i) => { const r = L.up ? 21 : 18, cx = L.up ? L.w / 2 + (i - 1.5) * 56 : 236 + (i % 2) * 56, cy = L.up ? L.h - 150 : L.h - 152 + (i >> 1) * 66; out.push({...beside({id, act: go}, cx, cy), word, big: n === '' ? null : String(n), icon: 'again', slot: 'r' + i, r}) })
    return out
  },
  draw(dt, g) {
    dark(); roll(dt); const p = planet(0), t = G.free.typed, up = L.up, top = L.top + 16, low = up ? L.h - 248 : L.h - 70, R = turning.r = Math.min(up ? L.w * .38 : 92, (low - top) / 2.2); globe(p, up ? L.w / 2 : 112, up ? (top + low) / 2 : t ? 92 : L.h * .42, up ? R : t ? 70 : R, turning.lon, turning.lat)
    const text = t ? [t.length < 3 ? t.join('').padEnd(3, '-') + ' ----' : t.slice(0, 3).join('') + ' ' + t.slice(3).join('').padEnd(4, '-'), ['First its size.', 'Then how many rivals.', 'Then how sharp they are.'][t.length] || 'Then any four digits.'] : [number(), 'This number is always this planet.']
    infoBox('Planet ' + text[0], text[1], up ? L.h - (t ? 206 : 184) : 0)
  },
}

// ---------------------------------------------------------------- title: the next planet, the name, and the star
const title1 = {
  enter() { const n = ALL.find(p => isOpen(p) && !G.best[p.id]) || ALL[0]; G.hand = n.id; G.gal = n.gal; Object.assign(turning, {lon: -40, lat: 0, vx: 60, vy: 0, held: false, idle: 0, near: 1}) },
  keys: seat => seat({id: 'start', word: 'Play', main: true, lit: true, act: () => { sfx('build'); G.at = 'planet'; go('map') }}, {id: 'gp', icon: 'guide', word: 'Guide', act: () => openBook(null)}, {id: 'fp', icon: 'free', word: 'Free play', act: () => act('free')}),
  draw(dt) {
    dark(); roll(dt); const up = L.up, x = up ? L.w / 2 : (L.w - 100) / 2, y = up ? L.h * .56 : L.h * .6, R = Math.min(up ? L.w * .4 : 100, L.h * .3), a = G.t * .06
    // trails around the planet, as in a match
    for (let i = 0; i < 46; i++) { const r = R + 26 + rnd(i) ** .7 * L.h * .5, b = rnd(i + 70) * T2 + a * (.6 + rnd(i + 9) * .6), l = .1 + rnd(i + 30) * .5, n = Math.ceil(l * r); for (let k = 0; k < n; k++) px(x + Math.cos(b - k / r) * r, y + Math.sin(b - k / r) * r, k < n * .12 ? W : k < n * .5 ? ICE : S) }
    globe(planet(G.hand), x, y, R, turning.lon, turning.lat)
    const word = 'KRATERON', k = up ? Math.floor((L.w - 24) / wide(word, true)) : 3, w = wide(word, true) * k, ty = up ? L.h * .13 : 22; let u = Math.round(x - w / 2)
    ;[...word].forEach((c, i) => { const q = glyph(c, true), late = clamp(G.since * 5 - i * .35), dy = Math.round((1 - out3(late)) * -40); for (const [e, t] of [[1, N], [0, W]]) q.rows.forEach((r, v) => [...r].forEach((m, h) => { if (m !== '.') rect(u + h * k - e, ty + dy + v * k - e, k + 2 * e, k + 2 * e, t) })); u += (q.w + 2) * k })
  },
}
return {guide: guide1, skills: skills1, free: free1, title: title1}
})()
