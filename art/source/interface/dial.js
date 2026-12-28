// No panel: planet and space fill the screen, and what can be done floats on it. Every key is a word that says what it does, and stands there only while it can be done.
// Type: big for the one name of the screen, for the score and for the main key. All else is small. Second in rank is a tone, never a size.
D.dial = (() => {
const GAP = 6, PAD = 8
let lift = 0, held = null, over = null, flips = new Map(), printed = 0, lastTap = null
// The planets are one space with three distances: all galaxies, one sun, one planet. A tap goes in, one key goes out.
let level = 'sun', here = 1, cam = null, trip = null
// ---------------------------------------------------------------- measures
/** win: what the keys leave free. Its middle is where the planet stands. */
const geo = () => {
  const map = G.screen === 'map', up = L.up
  if (up) {
    const row = L.low ? 40 : 50, b = L.low ? 34 : 42, w = L.w - 2 * PAD, base = {x: PAD, y: L.h - L.bot - PAD - b, w, h: b}, r = {x: PAD, y: base.y - GAP - row, w, h: row}, show = {x: PAD, y: base.y - GAP - 48, w, h: 48}
    const low = G.screen === 'win' ? base.y - PAD : map ? show.y : SK() ? L.h - (SK().low ?? 130) : r.y, top = map ? L.top + 20 : G.screen === 'win' ? 0 : L.top + (SK() ? SK().top ?? 90 : 54 + soft(lift) * b)
    return {base, row: r, show, win1: {x: PAD, y: L.top + 58, w, h: b - 4}, bar: {x: PAD, y: L.top + 32, w}, win: {x: L.w / 2, y: (top + low) / 2, w: L.w, h: low - top, low}}
  }
  const w = 110, x = L.w - w - 10, b = 38, base = {x, y: L.h - 10 - b, w, h: b}, top = map ? 8 : 24, h = L.h - top - 4, wide = x - 6
  return {base, win1: {x: 10, y: base.y, w, h: b}, row: {x, y: 128, w, h: 118}, show: {x, y: 34, w, h: 88}, bar: {x: 128, y: 9, w: x - 128 - 12}, win: {x: G.screen === 'match' ? Math.min(L.w / 2, wide - Math.min(h, wide) * .47) : wide / 2, y: top + h / 2, w: wide, h, low: L.h}}
}
// ---------------------------------------------------------------- keys: what stands there now
const nextPlanet = () => { const all = GAL[G.gal].orbits.flatMap(o => o.planets); return all.find(p => isOpen(p) && !G.best[p.id]) }
/** One of the looks of the match, or none. */
const SK = () => G.skin && G.screen === 'match' && !G.talk && !G.pause ? SKINS[G.skin] : null
const keys = () => { const all = plain(), k = SK(); return k?.place ? k.place(all, geo()) : all }
const plain = () => {
  const g = geo(), I = G.info, out = [], b = g.base, r = g.row, up = L.up
  /** The main key stands at the right for ever, what else can be done at its left. */
  const base = (...list) => {
    if (!up && G.screen !== 'match') return list.reverse().forEach((k, i) => out.push({...k, slot: 'b' + (9 - i), x: b.x, y: b.y - i * (b.h + GAP), w: b.w, h: b.h}))
    const side = up ? (list.length > 2 ? 60 : 80) : 35, main = b.w - (list.length - 1) * (side + GAP); let x = b.x; list.forEach((k, i) => { const w = k.main ? main : side; out.push({...k, slot: k.main ? 'b9' : 'b' + i, x, y: b.y, w, h: b.h}); x += w + GAP })
  }
  if (G.pause) {
    const list = [...(G.screen === 'match' ? [['map', 'Map', 'map'], ['again', 'Again', 'again']] : []), ['sound', G.sound ? 'Sound on' : 'Sound off', G.sound ? 'sound' : 'sound-off']]
    if (up && G.screen === 'match') { const w = (r.w - GAP * 2) / 3; list.forEach(([id, word, icon], i) => out.push({id, word, icon, tall: up, slot: 'r' + i, act: () => act(id), x: r.x + i * (w + GAP), y: r.y, w, h: r.h})); base({id: 'resume', icon: 'play', word: 'Play', main: true, lit: true, act: () => act('resume')}) }
    else if (up) base(...list.map(([id, word, icon]) => ({id, word, icon, act: () => act(id)})), {id: 'resume', icon: 'map', word: 'Map', main: true, lit: true, act: () => act('resume')})
    else { list.forEach(([id, word, icon], i) => out.push({id, word, icon, tall: up, slot: 'r' + i, act: () => act(id), x: r.x, y: r.y + i * 36, w: r.w, h: 32})); out.push({id: 'resume', icon: G.screen === 'match' ? 'play' : 'map', word: G.screen === 'match' ? 'Play' : 'Map', main: true, lit: true, slot: 'b9', act: () => act('resume'), x: b.x, y: b.y, w: b.w, h: b.h}) }
    return out
  }
  if (G.screen === 'win') { base({id: 'again', icon: 'again', word: 'Again', act: () => act('again')}, ...(G.win.lost ? [] : [{id: 'hard', icon: 'hard', word: 'Hard', act: () => act('hard')}]), {id: 'map', icon: 'map', word: 'Map', main: true, lit: true, act: () => act('map')}); return out }
  if (G.screen === 'map') {
    if (trip) return out
    const p = planet(G.hand), n = nextPlanet()
    if (level === 'all') base({id: 'g' + G.gal, icon: 'map', word: 'Galaxy ' + (G.gal + 1), main: true, lit: true, act: () => into(G.gal)})
    else if (level === 'sun') base(...(n ? [{id: 'all', icon: 'galaxies', word: 'Galaxies', act: outside}, {id: 'n' + n.id, icon: 'next', word: n.name, main: true, lit: true, act: () => visit(n)}] : [{id: 'all', icon: 'galaxies', word: 'Galaxies', main: true, act: outside}]))
    else base({id: 'back', icon: 'back', word: 'Back', act: outside}, ...(G.best[p.id] ? [{id: 'hard', icon: 'hard', word: 'Hard', act: () => act('hard')}] : []), ...(isOpen(p) ? [{id: 'play', icon: 'play', word: 'Play', main: true, lit: true, act: () => act('play')}] : []))
    return out
  }
  if (I.arrives) return out
  if (G.talk) { const q = G.talk, last = q.i === q.lines.length - 1; base(...(last || q.lines.length < 4 ? [] : [{id: 'skip', icon: 'twice', word: 'Skip', act: hush}]), {id: last ? 'go' : 'next', icon: last ? 'play' : 'next', word: last ? 'Play' : 'Next', main: true, lit: true, act: further}); return out }
  if (!I.own) { base({id: 'faster', icon: 'twice', word: 'Faster', main: true, act: () => { sfx('tap'); X.hurry() }}); return out }
  if (I.options.length) I.options.forEach((o, i) => { const n = Math.max(2, I.options.length), w = up ? (r.w - (n - 1) * GAP) / n : r.w, h = up ? r.h : 36; out.push({id: 'o' + o.what, o, icon: THING[o.what][0], word: THING[o.what][1], slot: 'r' + i, dear: !o.on, x: r.x + (up ? i * (w + GAP) : 0), y: r.y + (up ? 0 : i * (h + 4)), w, h, act: () => { if (o.on) X.buy(o.what); else { X.refuse(o.what); G.shake = G.t } }}) })
  else if (I.chosen === undefined) {
    const all = [...I.ready.map((i, k) => ({i, icon: 'rank-' + I.ranks[k], word: 'Rank ' + I.ranks[k]})), ...I.bases.map(i => ({i, icon: 'base', word: 'Base'}))], cols = up ? Math.max(4, all.length) : all.length > 6 ? 4 : 2, w = (r.w - (cols - 1) * GAP) / cols
    all.slice(0, up ? 7 : 12).forEach((q, i) => out.push({id: 'u' + q.i, tile: q.i, icon: q.icon, word: w > 36 ? q.word : '', slot: 'r' + i, x: r.x + (i % cols) * (w + GAP), y: r.y + Math.floor(i / cols) * 40, w, h: up ? r.h : 36, act: () => { X.choose(q.i); sfx('choose') }}))
  }
  const left = I.ready.length + I.bases.length
  // the win is an offer with a place of its own, away from the end of the turn
  if (I.wins) out.push({id: 'win', icon: 'win', word: 'Win', lit: true, slot: 'w0', act: () => act('win'), ...g.win1})
  base(...(I.undo ? [{id: 'undo', icon: 'undo', word: 'Undo', act: () => act('undo')}] : []), {id: 'end', icon: 'end', word: 'End turn', main: true, lit: !left && !I.wins, act: () => act('end')})
  return out
}
const stack = (name, word, cx, y, h, big, c) => { const s = icon(name, big), box = big ? 20 : 10, gap = big ? 5 : 4, top = y + Math.round((h - (word ? box + gap + 9 : box)) / 2); sprite(s, cx - s.w / 2, word ? top + box - s.h : y + (h - s.h) / 2, {ink: c}); if (word) say(word, cx, top + box + gap, c, false, .5) }
const drawKey = k => {
  const down = held?.id === k.id && held.in, hot = over === k.id, big = L.up && !L.low, bright = k.lit || down, face = k.dear ? N : bright ? W : S, ink = k.dear ? ICE : bright ? N : W
  let x = Math.round(k.x), y = Math.round(k.y) + (down ? 2 : 0); const w = Math.round(k.w), h = Math.round(k.h) - 2
  if (G.t - G.shake < .28 && lastTap === k.id) x += [2, -2, 2, -2, 1, -1, 0][Math.floor((G.t - G.shake) / .04)] || 0
  if (!down) { cut(x - 1, y - 1, w + 2, h + 4, N, 3); cut(x, y + 2, w, h, bright ? ICE : N, 2) } else cut(x - 1, y - 1, w + 2, h + 2, N, 3)
  cut(x, y, w, h, face, 2, k.dear ? S : hot ? (bright ? S : ICE) : null)
  if (k.o) {
    const s = icon(k.icon, big), u = x + (big ? 36 : 26); sprite(s, x + (big ? 19 : 14) - s.w / 2, y + (h - s.h) / 2, {ink}); say(k.word, u, y + h / 2 - 12, ink); say(k.o.price, u, y + h / 2 + 4, ink); sprite(small.ore, u + wide(k.o.price) + 3, y + h / 2 + 2); return
  }
  if (k.tile !== undefined || k.tall) { stack(k.icon, k.word, x + w / 2, y, h, big, ink); return }
  // sign and word side by side, as one group in the middle; without room the word alone
  const q = small[k.icon], all = q ? q.w + 5 + wide(k.word) : 999, bare = all + 10 > w, u = x + (w - (bare ? wide(k.word) : all)) / 2; if (!bare) sprite(q, u, y + h / 2 - q.h / 2, {ink}); say(k.word, bare ? u : u + q.w + 5, y + h / 2 - 4, ink)
}
/** A key whose meaning changes flaps over. */
const drawKeys = () => {
  const all = keys(); let n = 0
  for (const k of all) {
    const f = flips.get(k.slot); if (!f || f.id !== k.id) flips.set(k.slot, {id: k.id, at: G.t + (k.slot[0] === 'b' ? 0 : n++ * .035)})
    const t = (G.t - flips.get(k.slot).at) / .16; if (t < 0) continue; if (t >= 1) { drawKey(k); continue }
    const x = Math.max(0, Math.round(k.x) - 1), y = Math.round(k.y) - 1, w = Math.min(P.w - x, Math.round(k.w) + 2), h = Math.round(k.h) + 3, part = Math.max(.12, soft(t)), take = () => Array.from({length: h}, (_, r) => P.t.slice((y + r) * P.w + x, (y + r) * P.w + x + w)), under = take(); drawKey(k); const copy = take()
    for (let r = 0; r < h; r++) { const from = Math.round(h / 2 + (r - h / 2) / part), q = copy[from]; P.t.set(from >= 0 && from < h && q ? q : under[r], (y + r) * P.w + x) }
  }
  for (const s of flips.keys()) if (!all.some(k => k.slot === s)) flips.delete(s)
}
// ---------------------------------------------------------------- the panel
const lamps = g => {
  const I = G.info, b = g.bar; if (!I.land) return
  const s = b.w / I.land, at1 = Math.round(I.need * s); rect(b.x - 1, b.y - 1, b.w + 2, 8, N)
  for (let i = 0; i < I.land; i++) { const u = Math.round(i * s), v = Math.round((i + 1) * s) - 1; rect(b.x + u, b.y, v - u, 6, i < I.red ? RED : i >= I.land - I.blue ? BLUE : W) }
  // the flag, and one lamp for each turn it has to be held
  const f = b.x + at1 - 1; rect(f, b.y - 3, 1, 19, N); cut(f, b.y + 7, 13 + I.hold * 7, 11, N, 0); sprite(small.goal, f + 1, b.y + 8); for (let i = 0; i < I.hold; i++) rect(f + 11 + i * 7, b.y + 10, 5, 5, i < I.held ? RED : S)
}
/** What is there, and what the next turn brings. */
const stock = () => {
  const I = G.info; if (I.ore === undefined) return; let x = 10; const y = L.top + (L.up ? 8 : 4)
  for (const [k, v, d] of [['ore', I.ore, I.dore], ['energy', I.energy, I.denergy]]) { const q = icon(k === 'energy' && v + d < 0 ? 'energy-out' : k, L.big); sprite(q, x, y); x = sayOn(v, x + q.w + 4, y + q.h / 2 - 4); if (d) x = sayOn((d > 0 ? '+' : '') + d, x + 2, y + q.h / 2 - 4, S); x += 10 }
}
/** Who speaks stands in the light, who listens in the shade, both on the plate with the words. Alone, the ring leaves the planet free. */
const chat = g => {
  const q = G.talk, up = L.up, w = up ? g.base.w : q.many ? Math.min(340, g.base.x - 20) : Math.min(196, L.w - 20), x = up ? g.base.x : q.many ? 10 : L.w - 10 - w, {who, text: line} = q.lines[q.i], n = spoken()
  const h = Math.max(...q.lines.map(l => rows(l.text, w - 28).length)) * 14 + 37, y = up || !q.many ? g.base.y - GAP - h : L.h - 10 - h
  q.stage.forEach((name, side) => { if (name && side !== q.last) one(name, side) }); one(who, q.last); plate(x, y, w, h)
  function one(name, side) { const come = Math.round((1 - out3((G.t - q.came[side]) / .22)) * 44), me = side === q.last; guide(name, side || !up && !q.many ? x + w - FW - 4 : x + 4, y - FH + 1 + come, me && n < line.length, {flip: side === 1, dim: !me}) }
  say(GUIDE[who][0], x + 14, y + 12, N); let left = n; rows(line, w - 28).forEach((r, i) => { if (left > 0) say(r.slice(0, left), x + 14, y + 26 + i * 14, S); left -= r.length + 1 })
}
const plate = (x, y, w, h) => { cut(x - 1, y - 1, w + 2, h + 2, N, 3); cut(x, y, w, h, W, 2) }
/** A name, and what it says in the tone behind it: the same everywhere. In space there is no plate. */
const text = (x, y, room, name, body, most, [a, b] = [N, S]) => { say(name, x, y, a); return words(body, x, y + 14, room, b, 0, most) }
const NIGHT = [W, ICE]
const about = g => {
  const s = g.show, up = L.up, told = G.told && G.t - G.told[2] < 3 ? G.told : null, p = planet(G.hand), list = GAL[G.gal].orbits.flatMap(o => o.planets), x = s.x + (up ? 4 : 0), y = s.y + 2, room = s.w - 4
  if (trip) return
  if (told) return text(x, y, room, told[0], told[1], 5, NIGHT)
  if (level === 'all') return text(x, y, room, 'Galaxies', `${wins()} of ${ALL.length} planets are yours. Tap a galaxy.`, 5, NIGHT)
  if (level === 'sun') return text(x, y, room, 'Galaxy ' + (G.gal + 1), `${list.filter(p => G.best[p.id]).length} of ${list.length} planets are yours. Tap a planet.`, 5, NIGHT)
  const gift = GIFT[p.gives], body = isOpen(p) ? p.card.replace('|', ' ') : why(p), get = G.best[p.id] ? 'You have' : 'You get'
  if (up) { stack(gift[0], gift[1], x + 32, s.y, 44, true, W); text(x + 78, y, room - 80, get, body, 2, NIGHT) }
  else { const e = words(body, x, y, room, W, 0, 4); say(get, x, e + 6, ICE); mark(gift[0], x + 5, e + 24, false, {ink: W}); say(gift[1], x + 15, e + 20, W) }
}
/** In a match a plate comes only when there is something to say. */
const message = () => {
  const I = G.info, k = held?.in && held.o || G.hoverO, l = lineNow(); let name, body, o = null
  if (G.pause) [name, body] = [planet(G.id).name, `Hold ${I.need} of ${I.land} tiles for ${I.hold} ${I.hold === 1 ? 'turn' : 'turns'}.`]
  else if (I.arrives) return null
  else if (!I.own) { if (I.winner >= 0) return null; [name, body] = ['Blue', 'He moves now.'] }
  else if (k && I.words?.[0] !== 'Too little energy') { [name, body] = [THING[k.what][1], DOES[k.what]]; o = k }
  else if (l) [name, body] = l
  else if (I.wins && G.offer === undefined) [name, body] = ['You can win', 'Win now, or play on until the whole planet is yours.']
  else return null
  return {name, body, o}
}
const display = g => {
  const q = message(); if (!q) return; const {name, body, o} = q, s = g.show, w = s.w, n = rows(body, w - 20).length, h = 10 + 14 + n * 14 + 5, y = L.up ? (keys().some(k => k.slot[0] === 'r') ? g.row.y : g.base.y) - GAP - h : s.y
  plate(s.x, y, w, h); text(s.x + 10, y + 10, w - 20, name, body, 6); if (o) effect(s.x + 20 + wide(name), y + 10, o)
}
// ---------------------------------------------------------------- the space
const WIDE = 900, lies = i => L.up ? [i % 2 ? 260 : -260, -i * WIDE] : [i * WIDE, i % 2 ? -260 : 260]
const field = () => { const w = geo().win; let rx = w.w / 2 - 28, ry = w.h / 2 - 44; if (ry > rx * 1.4) ry = rx * 1.4; if (rx > ry * 1.45) rx = ry * 1.45; return [rx, ry] }
const part = p => { const n = GAL[p.gal].orbits.length; return n === 1 ? .6 : lerp(n === 4 ? .46 : .52, 1, p.orbit / (n - 1)) }
const spotOf = p => { const [rx, ry] = field(), k = part(p), a = turnOf(p) * 2 * Math.PI; return [Math.cos(a) * rx * k, Math.sin(a) * ry * k] }
const size = p => (L.low || !L.up ? 8 : 10) + p.n, mid = () => { const w = geo().win; return [w.x, w.y] }
const grand = () => { const w = geo().win; return Math.min(w.w * .37, (w.h - 70) * .44) }
/** Where one stands to see all galaxies, a sun, or a planet. */
const stand = (to, gal = G.gal, id = G.hand) => {
  const w = geo().win, [ox, oy] = lies(gal)
  if (to === 'all') { const a = lies(0), b = lies(3); return {x: (a[0] + b[0]) / 2, y: (a[1] + b[1]) / 2 + (L.up ? 180 : 0), z: (L.up ? w.h : w.w) * .72 / (3 * WIDE)} }
  if (to === 'sun') return {x: ox, y: oy, z: 1}
  const p = planet(id), [x, y] = spotOf(p); return {x: ox + x, y: oy + y, z: grand() * turning.near / size(p)}
}
const leave = (to, dur, hop = false) => { trip = {from: {...cam}, to, t: 0, dur, hop}; held = null; over = null }
const into = g => { if (wins() < GAL[g].needs) { G.told = ['Galaxy ' + (g + 1), `Win ${GAL[g].needs} planets. You have ${wins()}.`, G.t]; return sfx('no') } G.gal = here = g; G.told = null; sfx('choose', 1, .8); leave('sun', .9) }
const visit = p => { G.hand = p.id; G.told = null; Object.assign(turning, {lon: spin(p, G.t) * 57.3 % 360, lat: 0, vx: 0, vy: 0, idle: 0, near: 1}); if (turning.lon > 180) turning.lon -= 360; turning.vx = -turning.lon * 3; sfx('choose', 1, .85 + p.orbit * .1); leave('planet', .75) }
const outside = () => { G.told = null; sfx('step'); leave(level === 'planet' ? 'sun' : 'all', level === 'planet' ? .6 : .9) }
const oval = (cx, cy, rx, ry, c, dots = 0) => { const n = Math.ceil(Math.max(rx, ry) * 6.6), da = 2 * Math.PI / n, cs = Math.cos(da), sn = Math.sin(da); let u = 1, v = 0; for (let i = 0; i < n; i++) { if (!dots || i % 9 < dots) px(Math.round(cx + u * rx), Math.round(cy + v * ry), c); const q = u * cs - v * sn; v = u * sn + v * cs; u = q } }
const star = (i, x, y, z) => { const r = [15, 17, 13, 24][i] * z; if (i === 2) { const a = G.t * .25, d = r * 1.7; sun(x + Math.cos(a) * d, y + Math.sin(a) * d, r); sun(x - Math.cos(a) * d, y - Math.sin(a) * d, r * .75) } else sun(x, y, r) }
const tag = (s, x, y, c) => { const w = wide(s); rect(x - w / 2 - 2, y - 2, w + 4, 14, N); say(s, x, y, c, false, .5) }
const map = (g, dt) => {
  const hand = planet(G.hand), w = L.w, h = L.h, [mx, my] = mid()
  if (!cam) cam = stand(level)
  if (trip) {
    trip.t += dt / trip.dur; const t = clamp(trip.t), a = trip.from, b = stand(trip.to)
    if (trip.hop) { // out until all suns are seen, over, and down into the next
      const far = stand('all'), out = t < .36 ? soft(t / .36) : t > .64 ? soft((1 - t) / .36) : 1, go = soft((t - .3) / .4), k = out ** 6
      cam = {x: lerp(lerp(a.x, b.x, go), far.x, k), y: lerp(lerp(a.y, b.y, go), far.y, k), z: (t < .5 ? a.z : b.z) * (far.z / (t < .5 ? a.z : b.z)) ** out}; if (t > .5) here = G.gal
    } else { const e = soft(t), z = a.z * (b.z / a.z) ** e, k = Math.abs(1 / b.z - 1 / a.z) < 1e-6 ? e : (1 / z - 1 / a.z) / (1 / b.z - 1 / a.z); cam = {x: lerp(a.x, b.x, k), y: lerp(a.y, b.y, k), z} }
    if (trip.t >= 1) { level = trip.to; if (trip.hop) sfx('choose', 1, .8); trip = null; cam = stand(level) }
  } else cam = stand(level)
  const z = cam.z, to = (x, y) => [mx + (x - cam.x) * z, my + (y - cam.y) * z], [RX, RY] = field(), far = z < .5
  stars(N, S, ICE, -cam.x * .05, -cam.y * .05); roll(dt)
  for (let i = 0; i < 4; i++) {
    const q = GAL[i], [ox, oy] = lies(i), [sx, sy] = to(ox, oy); q.x = sx; q.y = sy; if (!far && i !== here) continue
    if (i < 3 && z < .8) { const [nx, ny] = to(...lies(i + 1)), open = wins() >= GAL[i + 1].needs; line(sx, sy, nx, ny, open ? ICE : S, open ? 3 : 1, 3) }
    const all = q.orbits.flatMap(o => o.planets), open = wins() >= q.needs; if (far) disc(sx, sy, Math.max(RX, RY) * z + 4, N)
    for (const o of q.orbits) { const k = part(o.planets[0]) * z; if (RX * k > 3 && RX * k < 1600) oval(sx, sy, RX * k, RY * k, S, open ? 0 : 4) }
    if (z < 3) star(i, sx, sy, far ? Math.max(z, .24) : z)
    for (const p of all) {
      const [u, v] = spotOf(p), [x, y] = to(ox + u, oy + v), r = size(p) * z; p.x = x; p.y = y; p.r = r; if (x < -r - 9 || y < -r - 9 || x > w + r + 9 || y > h + r + 9) continue
      if (r < 2.5) { rect(x, y, 2, 2, G.best[p.id] ? W : ICE); continue }
      const lit = isOpen(p); disc(x, y, r + 2, N)
      if (p === hand && r > 15 && lit) { turning.r = r; globe(p, x, y, r, turning.lon, turning.lat) } else { ball(p, x, y, Math.min(r, 96)); circle(x, y, r + 1, lit ? ICE : S) }
      if (level === 'sun' && !trip) { const next = p === nextPlanet(); const best = G.best[p.id], up = v < 0; tag(p.name, x, up ? y - r - 16 - (best ? 0 : 0) : y + r + 7, lit ? W : ICE); if (best) tag(String(best), x, up ? y - r - 29 : y + r + 20, ICE); if (next) { const d = r + 5; for (const [a, b] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) { line(x + a * d, y + b * d, x + a * (d - 4), y + b * d, W); line(x + a * d, y + b * d, x + a * d, y + b * (d - 4), W) } } }
    }
    if (far && (level === 'all' && !trip || trip?.hop)) { const y = sy + RY * z + 9; tag('Galaxy ' + (i + 1), sx, y, i === G.gal ? W : ICE); tag(open ? `${all.filter(p => G.best[p.id]).length} of ${all.length}` : `Win ${q.needs}`, sx, y + 13, ICE) }
  }
  const c = icon('coin', L.big), y = L.top + 4, count = `${coins()} of ${total()}`; rect(6, y - 2, c.w + 14 + wide(count), c.h + 4, N); sprite(c, 8, y); say(count, 14 + c.w, y + c.h / 2 - 4, W)
  const p = icon('pause', L.big); if (!G.pause) sprite(p, L.w - 10 - p.w, L.top + 6, {ink: W})
  if (level === 'planet' && !trip) { const yy = my + grand() * turning.near + (L.up ? 24 : 14), won = G.best[hand.id], cw = coinsOf(hand).length * 13 - 2 + (won ? 4 + wide(won) : 0); const nw = Math.max(wide(hand.name, true), cw); rect(mx - nw / 2 - 4, Math.min(yy, g.win.low - 42) - 4, nw + 8, 44, N); say(hand.name, mx, Math.min(yy, g.win.low - 42), W, true, .5); const f = drawCoins(hand, mx - cw / 2, Math.min(yy, g.win.low - 42) + 24, false, ICE); if (won) say(won, f + 2, Math.min(yy, g.win.low - 42) + 26, W) }
}
// ---------------------------------------------------------------- after a win: the receipt
/** One column of signs, one of words, one of numbers. One line is 14 high, one gap stands between two things. */
const receipt = (g, room, gap) => {
  const w = G.win, X1 = 20, out = []; let y = 0
  const put = (h, draw, skip = gap) => { out.push({y, h, draw}); y += h + skip }
  const row = (sign, name, value, c = N) => (x, y) => { if (sign) mark(sign, x + 6, y + 4.5, false, {ink: N}); say(name, x + (sign ? X1 : 0), y, c); if (value !== undefined) say(value, x + room, y, c, false, 1) }
  const title = w.p.name + (w.lost ? ' is blue' : ' is yours'), fits = wide(title, true) <= room
  put(18, (x, y) => say(title, x, y, N, fits))
  if (w.lost) { const n = rows(w.why, room).length; put(n * 14 - 5, (x, y) => rows(w.why, room).forEach((r, i) => say(r, x, y + i * 14))) }
  else {
    w.rows.forEach(([a, less], i) => put(9, row(null, a, less ? '-' + less : '0'), i < 2 ? 5 : gap))
    put(1, (x, y) => rect(x, y, room, 1, N))
    put(18, (x, y) => { say('Score', x, y + 5); say(w.score, x + room, y, N, true, 1) })
    if (w.coin) put(9, row('coin-flat', 'Coin', `${coins()} of ${total()}`)); else if (w.more) { const r = rows(w.more, room); put(r.length * 14 - 5, (x, y) => r.forEach((s, i) => say(s, x, y + i * 14))) }
    if (w.gift) { const r = rows(w.gift[2], room - X1); put(9 + r.length * 14, (x, y) => { row(w.gift[0], w.gift[1])(x, y); r.forEach((s, i) => say(s, x + X1, y + 14 + i * 14, S)) }) }
    if (w.opens > 0) put(9, row('galaxy', `Galaxy ${w.opens + 1} is open.`))
  }
  if (w.says) { const r = rows(w.says, room - X1); put(r.length * 14 - 5, (x, y) => { mark('face', x + 6, y + 4.5, false, {ink: N}); r.forEach((s, i) => say(s, x + X1, y + i * 14, S)) }) }
  return {out, h: y - gap}
}
const won = (g, dt) => {
  const W0 = L.up ? g.base.w : 216, EDGE = 16, room = W0 - 2 * EDGE, limit = g.win.low - (L.up ? 40 : 10); let gap = 13, s = receipt(g, room, gap); while (s.h + 2 * EDGE > limit && gap > 7) s = receipt(g, room, --gap)
  const w = G.win, t = Math.max(0, G.since - .7); stars(N, S, ICE); roll(dt); const R = turning.r = L.up ? (L.low ? 60 : 96) : 98, free = g.win.low - s.h - 2 * EDGE; globe(w.p, L.up ? L.w / 2 : 104, L.up ? Math.max(R * .62 + 6, Math.min(R + 26, free * .72)) : L.h / 2, R, turning.lon, turning.lat)
  let k = t / .4, out = 0, n = 0; for (const l of s.out) { if (k <= 0) break; n++; out = l.y + l.h * clamp(k * 1.6); k -= l.h < 3 ? .2 : l.h > 30 ? 1.3 : 1 }
  // only what matters is heard: the paper, the score, the coin, what is new
  if (n > printed) { printed = n; const tune = {2: ['step', .5], 6: ['claim-3', .8], 7: ['claim-5', .8], 8: ['rank', .8]}[n]; if (tune) sfx(...tune) }
  const full = t > 0 ? Math.min(limit, EDGE + out + (k > 0 ? EDGE * clamp(k * 2) : 0)) : 0, x = L.up ? Math.round((L.w - W0) / 2) : g.base.x - W0 - 10, y = Math.round(g.win.low - full)
  if (full > 0) { rect(x, y, W0, full, W); for (let i = 0; i < W0; i += 6) rect(x + i, y, 3, 2, N); for (const l of s.out) if (l.y + EDGE < full) l.draw(x + EDGE, y + EDGE + l.y) }
  if (L.up) rect(x, g.win.low - 1, W0, 2, S)
}
// ---------------------------------------------------------------- hands
const hit = p => keys().find(k => p.x >= k.x - 2 && p.x < k.x + k.w + 2 && p.y >= k.y - 2 && p.y < k.y + k.h + 3)
const press = k => { if (held?.o && held.o !== k.o) X.ghost(9); held = {...k, in: true}; if (k.o && !k.dear) X.ghost(k.o.what) }
const nearest = (list, p, most) => { const q = list.map(q => [Math.hypot(q.x - p.x, q.y - p.y) - (q.r || 0), q]).sort((a, b) => a[0] - b[0])[0]; return q && q[0] < most ? q[1] : null }
return {
  room: () => { const g = geo(), w = g.win, c = Math.max(0, Math.round(L.w - 2 * w.x)), top = w.y - w.h / 2, low = L.h - w.y - w.h / 2, slim = Math.max(0, (w.h - w.w) / 2); return {c, above: top + (c ? slim : 0), below: low + (c ? slim : 0)} },
  enter() {
    held = null; over = null; G.hoverO = null; printed = 0; G.told = null; X.ghost(9); X.focus(-1)
    if (G.screen === 'win') Object.assign(turning, {lon: -50, lat: 0, vx: 150, vy: 0, held: false, idle: 0, near: 1})
    if (G.screen !== 'map' || G.pause) return; trip = null; level = 'sun'; const w = G.win
    if (w?.opens > 0 && w.opens === G.gal && !w.seen) { w.seen = true; here = w.p.gal; cam = stand('sun', here); leave('sun', 1.5, true); sfx('build') } else { here = G.gal; cam = null }
  },
  draw(dt) {
    // the planet makes room for the offer
    const was = lift; lift = G.screen === 'match' ? clamp(lift + (G.info.wins || !G.info.own && lift ? dt : -dt) / .3) : 0; if (was !== lift && L.up && G.screen === 'match') room()
    const g = geo(), I = G.info, talks = G.talk && !G.pause
    const look = SK()
    if (look) { drawPlanet(); look.draw({g, dt, keys: keys(), say: message(), down: k => held?.id === k.id && held.in, hot: k => over === k.id}); return }
    if (G.screen === 'match') {
      drawPlanet(); if (!G.talk) signs(); const p = icon('pause', L.big); if (!G.pause) sprite(p, L.w - 10 - p.w, L.top + 6, {ink: N})
      if (!I.own && !I.arrives) { const o = Math.floor(G.t * 12) % 8; for (let x = -o; x < L.w; x += 8) { rect(x, 0, 5, 3, BLUE); rect(x, L.h - 3, 5, 3, BLUE) } }
      stock(); lamps(g); if (talks) chat(g); else display(g)
    } else if (G.screen === 'map') { map(g, dt); about(g) } else won(g, dt)
    drawKeys()
  },
  down(p) {
    if (G.info.wins && G.screen === 'match' && !G.pause) G.offer = false // said once
    if (held?.turn && level === 'planet' && G.screen === 'map') { held.two = {id: p.id, x: p.x, y: p.y}; held.moved = true; return true }
    const g = geo(), k = hit(p); if (k) { press(k); return true }
    if (p.x > L.w - 40 && p.y < L.top + 32 && G.screen !== 'win') { act(G.pause ? 'resume' : 'pause'); return true }
    const b = g.bar; if (G.screen === 'match' && !G.talk && !G.pause && ownTurn() && p.y > b.y - 6 && p.y < b.y + 18 && p.x > b.x && p.x < b.x + b.w) { X.goal(); return true }
    if (G.talk && !G.pause && G.screen === 'match' && p.y > g.base.y - 70) { further(); return true }
    if (G.pause) { act('resume'); return true }
    if (G.screen === 'match') return false
    held = {sky: true, id0: p.id, x: p.x, y: p.y, x0: p.x, y0: p.y, at: performance.now(), in: false}
    if (G.screen === 'win' || level === 'planet' && !trip) { held.turn = true; turning.held = true; turning.vx = turning.vy = 0 } return true
  },
  move(p) {
    if (!held) return
    if (held.two) { const d = () => Math.hypot(held.x - held.two.x, held.y - held.two.y), a = d(), q = p.id === held.two.id ? held.two : held; q.x = p.x; q.y = p.y; turning.near = clamp(turning.near * d() / Math.max(8, a), 1, 2); return }
    if (held.sky) { if (!held.turn) return; const now = performance.now(); if (Math.hypot(p.x - held.x0, p.y - held.y0) > 3) held.moved = true; if (held.moved) grip(p.x - held.x, p.y - held.y, (now - held.at) / 1000); held.x = p.x; held.y = p.y; held.at = now; return }
    const k = hit(p); if (k?.id === held.id) { if (!held.in && held.o && !held.dear) X.ghost(held.o.what); held.in = true } else if (k?.o && held.o) press(k); else if (held.in) { held.in = false; X.ghost(9) }
  },
  up(p) {
    if (!held) return; const h = held; held = null; X.ghost(9); turning.held = false; turning.idle = 0
    if (h.sky) {
      if (h.moved) { if (performance.now() - h.at > 80) turning.vx = turning.vy = 0; return }
      if (G.screen === 'win') { G.since = Math.max(G.since, 9); return }
      if (trip) { trip.t = Math.max(trip.t, .97); return }
      if (level === 'all') { const q = nearest(GAL, p, 46); if (q) into(q.g) } else if (level === 'sun') { const q = nearest(GAL[G.gal].orbits.flatMap(o => o.planets), p, 18); if (q) visit(q) } return
    }
    if (h.in && h.act) { lastTap = h.id; h.act() }
  },
  over(p) { const k = hit(p), o = k?.o && !k.dear ? k.o : null; if ((k?.id || null) !== over) { over = k?.id || null; if (o || G.hoverO) X.ghost(o ? o.what : 9); G.hoverO = k?.o || null } const sky = G.screen !== 'match' && !k; canvas.style.cursor = k ? 'pointer' : sky && !trip && (G.screen === 'win' || level === 'planet') ? 'grab' : sky && !trip && (level === 'all' ? nearest(GAL, p, 46) : nearest(GAL[G.gal].orbits.flatMap(o => o.planets), p, 18)) ? 'pointer' : '' },
  wheel(p, n) { if (G.screen !== 'map' || trip || G.pause) return G.screen !== 'match'; if (level === 'planet' && (n > 0 || turning.near > 1)) turning.near = clamp(turning.near * (n > 0 ? 1.12 : 1 / 1.12), 1, 2); else if (n < 0 && level !== 'all') outside(); else if (n > 0 && level === 'all') { const q = nearest(GAL, p, 90); if (q) into(q.g) } else if (n > 0 && level === 'sun') { const q = nearest(GAL[G.gal].orbits.flatMap(o => o.planets), p, 60); if (q) visit(q) } return true },
  tapped() { over = null; G.hoverO = null; X.focus(-1) },
  key(k) {
    if (G.talk && G.screen === 'match' && !G.pause) { if (k === 'go') further(); return }
    if (G.screen === 'map' && !G.pause) { if (trip) return; if (level === 'planet') { if (k === 'go') { if (isOpen(planet(G.hand))) act('play') } else if (k === 'undo') outside(); else { turning.vx = k === 'left' ? -120 : 120; turning.idle = 0 } } else if (k === 'go') { const m = keys().find(q => q.main); m?.act() } else if (k === 'undo') outside(); return }
    if (G.screen === 'match' && !G.pause) { const I = G.info, l = I.chosen === undefined ? [...I.ready, ...I.bases] : I.stops; if (!l?.length) return; G.at = ((G.at ?? -1) + (k === 'left' ? -1 : k === 'right' ? 1 : 0) + l.length) % l.length; if (k === 'go') { if (I.chosen === undefined) X.choose(l[G.at]); else X.tap(l[G.at]); G.at = -1 } else { X.focus(l[G.at]); sfx('step', .5) } return }
    if (k === 'go') act(G.pause ? 'resume' : 'map')
  },
}
})()
