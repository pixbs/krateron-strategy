// No panel: planet and space fill the screen, and what can be done floats on it. Every key is a word that says what it does, and stands there only while it can be done.
// Type: big for the one name of the screen, for the score and for the main key. All else is small. Second in rank is a tone, never a size.
D.dial = (() => {
let held = null, over = null, printed = 0, lastTap = null
// The planets are one space with three distances: all galaxies, one sun, one planet. A tap goes in, one key goes out.
let level = 'sun', here = 1, cam = null, trip = null
// ---------------------------------------------------------------- measures
/** win: what the keys leave free. Its middle is where the planet stands. */
const geo = () => {
  const map = G.screen === 'map', up = L.up, look = SK()
  // the star with its word; what lies above it is free
  const base = up ? {x: 12, y: L.h - 88, w: L.w - 24, h: 88} : {x: L.w - 108, y: L.h - 84, w: 108, h: 84}
  if (up) { const top = map ? L.top + 20 : G.screen === 'win' ? L.top + 8 : L.top + (look?.top ?? 88), low = map ? base.y - 8 - 75 : G.screen === 'win' ? base.y - 8 : L.h - (look?.low ?? 190); return {base, win: {x: L.w / 2, y: (top + low) / 2, w: L.w, h: low - top, low}} }
  const x = L.w - 120, top = map ? 8 : 34, h = L.h - top - 4, wide = x - 6; return {base, win: {x: G.screen === 'match' ? Math.min(L.w / 2, wide - Math.min(h, wide) * .47) : wide / 2, y: top + h / 2, w: wide, h, low: L.h}}
}
// ---------------------------------------------------------------- keys: what stands there now
const nextPlanet = () => { const all = GAL[G.gal].orbits.flatMap(o => o.planets); return all.find(p => isOpen(p) && !G.best[p.id]) }
/** One of the looks of the match, or none. */
const SK = () => G.screen === 'match' ? SKINS[G.skin] : null
const keys = () => { const all = plain(), k = SK(); return k && !G.talk && !G.pause ? k.place(all) : all }
const plain = () => {
  const I = G.info, out = []
  /** The next step is the star. What else can be done stands beside it, or above it where there is no room. */
  const seat = (...list) => {
    const rest = list.filter(k => !k.main); list.filter(k => k.main).forEach(k => { const b = geo().base; out.push({...k, star: true, slot: 'b9', x: b.x + (L.up ? 62 : 0), y: b.y, w: b.w - (L.up ? 124 : 0), h: b.h}) })
    // upright: one at each side of the star, more of them as a comb above it. Lying: one above the other, more of them as a comb
    rest.forEach((k, i) => {
      if (rest.length < 3) return out.push({...beside(k, L.up ? i ? L.w - 34 : 34 : L.w - 54, L.up ? L.h - 62 : L.h - 104 - i * 60), slot: 'b' + i})
      if (L.up) { const first = Math.ceil(rest.length / 2), row = i < first ? 0 : 1, n = row ? rest.length - first : first; return out.push({...beside(k, L.w / 2 + ((row ? i - first : i) - (n - 1) / 2) * 56, L.h - 206 + row * 66), slot: 'r' + i}) }
      const n = Math.ceil(rest.length / 2), row = Math.floor(i / 2), alone = rest.length % 2 && i === rest.length - 1; out.push({...beside(k, L.w - (alone ? 54 : i % 2 ? 28 : 82), L.h - 104 - (n - 1 - row) * 54), slot: 'b' + i})
    })
    return out
  }
  if (SCREENS[G.screen]) return SCREENS[G.screen].keys(seat, out)
  if (G.pause) {
    const match = G.screen === 'match', key = (id, icon, word, off = false) => ({id, icon, word, off, act: () => act(id)})
    return seat(key('sound', G.sound ? 'sound' : 'sound-off', 'Sound', !G.sound), key('music', G.music ? 'music' : 'music-off', 'Music', !G.music), key('motion', G.still ? 'motion-off' : 'motion', 'Motion', G.still), key('speed', 'fast-' + G.speed, 'Speed ' + G.speed), key('guide', 'guide', 'Guide'), ...(match ? [key('again', 'again', 'Again'), key('map', 'map', 'Map')] : []), {id: 'resume', word: match ? 'Play' : 'Map', main: true, lit: true, act: () => act('resume')})
  }
  if (G.screen === 'win') { if (G.how && G.win.gift) out.push({id: 'how', bare: true, slot: 'h', ...G.how, act: () => openBook(G.win.gives)}); seat({id: 'again', icon: 'again', word: 'Again', act: () => act('again')}, ...(G.win.lost ? [] : [{id: 'hard', icon: 'hard', word: 'Hard', act: () => act('hard')}]), {id: 'map', word: 'Map', main: true, lit: true, act: () => act('map')}); return out }
  if (G.screen === 'map') {
    if (trip) return out
    const p = planet(G.hand), n = nextPlanet()
    if (level === 'all') seat(...(G.best[49] ? [{id: 'free', icon: 'free', word: 'Free play', act: () => act('free')}] : []), {id: 'g' + G.gal, word: GAL[G.gal].name, main: true, lit: true, act: () => into(G.gal)})
    else if (level === 'sun') seat({id: 'all', icon: 'galaxies', word: 'Galaxies', act: outside}, ...(n ? [{id: 'n' + n.id, word: n.name, main: true, lit: true, act: () => visit(n)}] : []))
    else { const c = giftCard(); if (c) out.push({id: 'how', bare: true, slot: 'h', ...c, act: () => openBook(p.gives)}) }
    if (level === 'planet') seat({id: 'back', icon: 'back', word: 'Back', act: outside}, ...(G.best[p.id] ? [{id: 'hard', icon: 'hard', word: 'Hard', act: () => act('hard')}] : []), ...(isOpen(p) ? [{id: 'play', word: 'Play', main: true, lit: true, act: () => act('play')}] : []))
    return out
  }
  if (I.arrives) return out
  if (G.talk) { const q = G.talk, last = q.i === q.lines.length - 1; if (!last) out.push({id: 'skip', bare: true, slot: 'h', x: L.w - 74, y: L.top, w: 32, h: 32, act: hush}); seat({id: last ? 'go' : 'next', icon: last ? 'play' : 'next', word: last ? 'Play' : 'Next', main: true, lit: true, act: further}); return out }
  // in the match the look gives every key its place
  const add = (slot, k) => out.push({...k, slot, x: 0, y: 0, w: 0, h: 0})
  if (!I.own) { add('b9', {id: 'faster', word: 'Faster', main: true, act: () => { sfx('tap'); X.hurry() }}); return out }
  if (I.options.length) I.options.forEach((o, i) => add('r' + i, {id: 'o' + o.what, o, icon: THING[o.what][0], word: THING[o.what][1], dear: !o.on, act: () => { if (o.on && o.what === 7) X.again(); else if (o.on) X.buy(o.what); else { X.refuse(o.what); G.shake = G.t } }}))
  else if (I.chosen === undefined) {
    const all = [...I.ready.map((i, k) => ({id: 'u' + i, tile: i, icon: 'key-rank-' + I.ranks[k], act: () => { X.choose(i); sfx('choose') }})), ...I.bases.map(i => ({id: 'u' + i, tile: i, icon: 'base', act: () => { X.choose(i); sfx('choose') }})), ...(I.skills ? [{id: 'skills', icon: 'skills', sign: true, act: () => act('skills')}] : [])]
    // too many: the units that have no key are chosen on the planet
    const most = L.up ? 6 : 5, rest = all.length - I.ready.length, units = Math.max(1, most - rest); [...all.slice(0, Math.min(units, I.ready.length)), ...all.slice(I.ready.length)].slice(0, 7).forEach((k, i) => add('r' + i, {word: '', ...k}))
  }
  const left = I.ready.length + I.bases.length
  // the win is an offer with a place of its own, away from the end of the turn
  if (I.wins) add('w0', {id: 'win', icon: 'win', word: 'Win', lit: true, act: () => act('win')})
  // a key does something: what is chosen is let go first, only then a move is taken back
  if (I.chosen !== undefined) add('b0', {id: 'undo', icon: 'close', word: 'Close', act: () => { X.tap(-1); refresh() }})
  else if (I.undo) add('b0', {id: 'undo', icon: 'undo', word: 'Undo', act: () => act('undo')})
  add('b9', {id: 'end', icon: 'end', word: 'End turn', main: true, lit: !left && !I.wins, act: () => act('end')})
  return out
}
// ---------------------------------------------------------------- words on plates
/** Two or more talk, one message at a time. come: how far a new speaker still has to go, 60 to 0. */
const chat = () => {
  const q = G.talk, {who, mood, text: line} = q.lines[q.i], n = spoken(), side = q.last, talks = n < line.length
  while (q.heard < n) voiced(who, mood, line, q.heard++)
  const same = q.i > 0 && q.lines[q.i - 1].who === who, come = same || G.still ? 0 : (1 - out3((G.t - q.at) / .28)) * 60
  sheet({up: L.up, side, who, line, n, come, say1: {mood, text: line, since: talks || !q.all ? G.t - q.at : -1}})
  if (q.i < q.lines.length - 1) { const s = icon('twice', L.big); sprite(s, L.w - 44 - s.w, L.top + (L.up ? 6 : 7), {ink: N}) }
}
/** Where the card of a gift lies on the screen of a planet, if there is one. */
const giftCard = () => { const p = planet(G.hand); if (!GIFT[p.gives]) return null; const w = L.up ? L.w - 24 : 156, lines = rows(p.does, w - (L.up ? 88 : 24)).length, h = L.up ? Math.max(76, 47 + lines * 14) : 78 + lines * 14; return {x: L.up ? 12 : 236, y: L.up ? L.h - 100 - h : Math.round((L.h - h) / 2) - 8, w, h, lines} }
/** The thing itself looks out of a hexagon, beside it its name and what it does. A tap opens its page in the guide. */
const drawGift = (p, c, hot) => {
  const [, sheet, name] = GIFT[p.gives], has = !!G.best[p.id], art = SHEET[sheet][name], up = L.up, r = 30, cx = c.x + 12 + 26, cy = c.y + 12 + 26, tx = up ? c.x + 76 : c.x + 72, linked = BOOK.some(b => b.key === p.gives)
  plate(c.x, c.y, c.w, c.h); poly(N, HEX(cx, cy, r)); poly(has ? ICE : S, HEX(cx, cy, r - 1.5)); clipped(HEX(cx, cy, r - 1.5), cy, () => sprite(art, cx - 26, cy + 20 - art.h, {side: RED}))
  say(has ? 'You have' : 'You get', tx, c.y + 12, S); say(p.gift, tx, c.y + 26, N); const text = rows(p.does, c.w - (up ? 88 : 24)); text.forEach((l, i) => say(l, up ? tx : c.x + 12, (up ? c.y + 40 : c.y + 72) + i * 14, S))
  if (linked) howSign(c.x + c.w - 16, c.y + 16, hot)
}
/** Leads to the page of the guide. */
const howSign = (x, y, hot) => { poly(N, HEX(x, y, 10)); poly(hot ? ICE : S, HEX(x, y, 8.5)); mark('guide', x, y, false, {ink: hot ? N : W}) }
/** Draws, but below the middle only inside of a shape. */
const clipped = (shape, mid, draw) => { const back = P.t.slice(); draw(); const now = P.t.slice(); P.t.set(back); const keep = new Uint8Array(P.w * P.h), t = P.t; P.t = keep; poly(1, shape); P.t = t; for (let y = 0; y < P.h; y++) for (let x = 0; x < P.w; x++) { const i = y * P.w + x; if (keep[i] || y < mid) P.t[i] = now[i] } }
const about = g => {
  if (trip) return
  const low = g.base.y - 8, told = G.told && G.t - G.told[2] < 3 ? G.told : null, p = planet(G.hand), list = GAL[G.gal].orbits.flatMap(o => o.planets)
  if (told) return infoBox(told[0], told[1], low)
  if (level === 'all') return infoBox('Galaxies', `${wins()} of ${ALL.length} planets are yours. Tap a galaxy.`, low)
  if (level === 'sun') return infoBox(GAL[G.gal].name, `${list.filter(p => G.best[p.id]).length} of ${list.length} planets are yours. Tap a planet.`, low)
  // what waits there stands straight on the night, what one gets lies on a card
  const c = giftCard(), z = near1(); z.lines.forEach((l, i) => say(l, z.x, z.text + i * 14, ICE, false, .5)); if (c) drawGift(p, c, over === 'how')
}
/** What a rival took since the last own turn, in words. Gone with the first own move. */
const lostNow = () => { const all = ['unit', 'tile', 'base'].map((word, k) => [G.info.lost?.[k]?.length || 0, word]).filter(q => q[0]).map(([n, word]) => `${n} ${word}${n > 1 ? 's' : ''}`); return all.length ? (all.length > 1 ? all.slice(0, -1).join(', ') + ' and ' : '') + all[all.length - 1] + '.' : '' }
/** In a match a plate comes only when there is something to say. */
const message = () => {
  const I = G.info, k = held?.in && held.o || G.hoverO, l = lineNow(); let name, body, o = null
  if (G.pause) [name, body] = [planet(G.id).name, I.goal === 'land' || !I.goal ? `Hold ${I.need} of ${I.land} tiles for ${I.hold} ${I.hold === 1 ? 'turn' : 'turns'}. You hold ${I.red}.` : `Make ${I.need} ${I.goal} a turn. You make ${I.goal === 'ore' ? I.dore : I.denergy}.`]
  else if (I.arrives) return null
  else if (!I.own) { if (I.winner >= 0) return null; [name, body] = ['Blue', 'They move now.'] }
  else if (k && I.words?.[0] !== 'Too little energy') { [name, body] = [THING[k.what][1], DOES[k.what]]; o = k }
  else if (l) [name, body] = l
  else if (lostNow()) [name, body] = ['You lost', lostNow()]
  else if (I.wins && G.offer === undefined) [name, body] = ['You can win', 'Win now, or play on until the whole planet is yours.']
  else return null
  return {name, body, o}
}
// ---------------------------------------------------------------- the space
const WIDE = 900
/** Galaxies that open later lie farther on, upright from below to above, lying from left to right. Those of the same step lie side by side. */
const lies = i => { const q = GAL[i], w = geo().win, z = (L.up ? w.h : w.w) * .7 / (3 * WIDE); return L.up ? [q.side * w.w * .33 / z, -q.depth * WIDE] : [q.depth * WIDE, q.side * w.h * .33 / z] }
const field = () => { const w = geo().win; let rx = w.w / 2 - 28, ry = w.h / 2 - 44; if (ry > rx * 1.4) ry = rx * 1.4; if (rx > ry * 1.45) rx = ry * 1.45; return [rx, ry] }
const part = p => { const n = GAL[p.gal].orbits.length; return n === 1 ? .8 : lerp(p.gal % 3 === 1 ? .62 : .52, 1, p.orbit / (n - 1)) }
const spotOf = p => { const [rx, ry] = field(), k = part(p), a = turnOf(p) * 2 * Math.PI; return [Math.cos(a) * rx * k, Math.sin(a) * ry * k] }
const size = p => (L.low || !L.up ? 8 : 10) + p.n, mid = () => { const w = geo().win; return [w.x, w.y] }
/** A planet that is near: its middle, how large it is, where its name, coins and words stand. */
const near1 = () => {
  const p = planet(G.hand), c = giftCard(), lines = isOpen(p) ? p.card.split('|') : rows(why(p), L.up ? L.w - 30 : 200)
  if (!L.up) { const y = Math.round(L.h * .4), r = Math.min(92, (L.h - 100) * .45); return {x: 118, y, r, name: Math.round(y + r * 1.1 + 10), text: Math.round(y + r * 1.1 + 52), lines} }
  const text = (c ? c.y : L.h - 104) - 10 - lines.length * 14, name = text - 52, top = L.top + 34, r = Math.min(L.w * .37, (name - 16 - top) / 2.2); return {x: L.w / 2, y: Math.round((top + name - 16) / 2), r, name, text, lines}
}
const stand = (to, gal = G.gal, id = G.hand) => {
  const w = geo().win, [ox, oy] = lies(gal), [mx, my] = mid()
  if (to === 'all') { const a = GAL.map((_, i) => lies(i)), of = k => a.map(q => q[k]), z = (L.up ? w.h : w.w) * .7 / (3 * WIDE); return {x: (Math.min(...of(0)) + Math.max(...of(0))) / 2, y: (Math.min(...of(1)) + Math.max(...of(1))) / 2 + 12 / z, z} }
  if (to === 'sun') return {x: ox, y: oy, z: 1}
  const p = planet(id), [x, y] = spotOf(p), n = near1(), z = n.r * turning.near / size(p); return {x: ox + x - (n.x - mx) / z, y: oy + y - (n.y - my) / z, z}
}
const leave = (to, dur, hop = false) => { trip = {from: {...cam}, to, t: 0, dur, hop}; held = null; over = null }
const into = g => { if (!openG(g)) { G.told = [GAL[g].name, needs(g), G.t]; return sfx('no') } G.gal = here = g; G.told = null; sfx('choose', 1, .8); leave('sun', .9) }
const visit = p => { G.hand = p.id; G.told = null; Object.assign(turning, {lon: spin(p, G.t) * 57.3 % 360, lat: 0, vx: 0, vy: 0, idle: 0, near: 1}); if (turning.lon > 180) turning.lon -= 360; turning.vx = -turning.lon * 3; sfx('choose', 1, .85 + p.orbit * .1); leave('planet', .75) }
const outside = () => { G.told = null; sfx('step'); leave(level === 'planet' ? 'sun' : 'all', level === 'planet' ? .6 : .9) }
const oval = (cx, cy, rx, ry, c, dots = 0) => { const n = Math.ceil(Math.max(rx, ry) * 6.6), da = 2 * Math.PI / n, cs = Math.cos(da), sn = Math.sin(da); let u = 1, v = 0; for (let i = 0; i < n; i++) { if (!dots || i % 9 < dots) px(Math.round(cx + u * rx), Math.round(cy + v * ry), c); const q = u * cs - v * sn; v = u * sn + v * cs; u = q } }
/** Waves around a middle: each band has its tone and ends at a part of the radius. */
const waves = (x, y, r0, r1, ends, tones, much, speed) => band(x, y, r0, r1, (a, r) => { const u = (r - r0) / (r1 - r0) + (Math.sin(a * 2 * Math.PI * 9 + G.t * speed) + Math.sin(a * 2 * Math.PI * 14 - G.t * speed * 1.6) * .7) * much; for (let i = 0; i < ends.length; i++) if (u < ends[i]) return tones[i]; return tones[ends.length] ?? null })
const banded = (x, y, r) => { sun(x, y, r); if (r >= 6) waves(x, y, r * .3, r * .98, [.2, .36, .56, .7, .86], [W, ICE, W, S, W, ICE], .035, .8) }
/** Nothing in the middle, and all light runs around it. */
const hole = (x, y, r) => {
  if (r < 5) { disc(x, y, r * 1.5, W); return disc(x, y, r * .8, N) }
  waves(x, y, r, r * 2, [.13, .24, .42, .54, .72, .84], [W, N, ICE, W, S, ICE, null], .04, 1.3); circle(x, y, r, W); disc(x, y, r - 1, N)
  for (let i = 0; i < 5; i++) circle(x, y, r * (2.08 + i * .13), a => { const q = (a * (3 + i % 3) + G.t * (.22 - i * .025) + i * .37) % 1; return q < .62 - i * .06 ? i % 2 ? ICE : i ? S : W : null })
}
const star = (i, x, y, z) => { const r = [15, 16, 13, 17, 15, 21][i] * z; if (i % 3 === 1) return hole(x, y, r); if (i === 2) { const a = G.t * .25, d = r * 1.7; banded(x + Math.cos(a) * d, y + Math.sin(a) * d, r); banded(x - Math.cos(a) * d, y - Math.sin(a) * d, r * .75) } else banded(x, y, r) }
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
  // from a galaxy to each one it helps to open
  if (z < .8) for (const q of GAL) for (const a of q.after) line(...to(...lies(a)), ...to(...lies(q.g)), wonG(a) ? ICE : S, wonG(a) ? 3 : 1, 3)
  for (let i = 0; i < GAL.length; i++) {
    const q = GAL[i], [ox, oy] = lies(i), [sx, sy] = to(ox, oy); q.x = sx; q.y = sy; if (!far && i !== here) continue
    const all = q.orbits.flatMap(o => o.planets), open = openG(i); if (far) disc(sx, sy, Math.max(RX, RY) * z + 4, N)
    for (const o of q.orbits) { const k = part(o.planets[0]) * z; if (RX * k > 3 && RX * k < 1600) oval(sx, sy, RX * k, RY * k, S, open ? 0 : 4) }
    if (z < 3) star(i, sx, sy, far ? Math.max(z, .24) : z)
    for (const p of all) {
      const [u, v] = spotOf(p), [x, y] = to(ox + u, oy + v), r = size(p) * z; p.x = x; p.y = y; p.r = r; if (x < -r - 9 || y < -r - 9 || x > w + r + 9 || y > h + r + 9) continue
      if (r < 2.5) { rect(x, y, 2, 2, G.best[p.id] ? W : ICE); continue }
      const lit = isOpen(p); disc(x, y, r + 2, N)
      if (p === hand && r > 15 && lit) { turning.r = r; globe(p, x, y, r, turning.lon, turning.lat) } else { ball(p, x, y, Math.min(r, 96)); circle(x, y, r + 1, lit ? ICE : S) }
      if (p.last && z < 3) circle(x, y, r + 5, a => a * 24 % 1 < .6 ? lit ? ICE : S : null)
      if (level === 'sun' && !trip) { const next = p === nextPlanet(); const best = G.best[p.id], up = v < 0; const lines = wide(p.name) > 70 ? rows(p.name, 70) : [p.name], g1 = p.last ? 4 : 0, y1 = up ? y - r - 3 - g1 - lines.length * 13 : y + r + 7 + g1; lines.forEach((l, i) => tag(l, clamp(x, wide(l) / 2 + 4, w - wide(l) / 2 - 4), y1 + i * 13, lit ? W : ICE)); if (best) tag(String(best), x, up ? y1 - 13 : y1 + lines.length * 13, ICE); if (next) { const d = r + 5; for (const [a, b] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) { line(x + a * d, y + b * d, x + a * (d - 4), y + b * d, W); line(x + a * d, y + b * d, x + a * d, y + b * (d - 4), W) } } }
    }
    if (far && (level === 'all' && !trip || trip?.hop)) { const y = sy + RY * z + 9; tag(q.name, sx, y, i === G.gal ? W : ICE); tag(open ? `${all.filter(p => G.best[p.id]).length} of ${all.length}` : q.needs < q.after.length ? `Win ${q.needs} of ${q.after.length}` : `Win ${GAL[q.after[0]].name}`, sx, y + 13, ICE) }
  }
  const c = icon('coin', L.big), y = L.top + 4, count = `${coins()} of ${total()}`; rect(6, y - 2, c.w + 14 + wide(count), c.h + 4, N); sprite(c, 8, y); say(count, 14 + c.w, y + c.h / 2 - 4, W)
  const p = icon('pause', L.big); if (!G.pause) sprite(p, L.w - 10 - p.w, L.top + 6, {ink: W})
  if (level === 'planet' && !trip) { const n = near1(), won = G.best[hand.id], cw = coinsOf(hand).length * (c.w + 2) - 2 + (won ? 5 + wide(won) : 0), fits = wide(hand.name, true) < (L.up ? L.w - 16 : 226); say(hand.name, n.x, n.name + (fits ? 0 : 5), W, fits, .5); const f = drawCoins(hand, n.x - cw / 2, n.name + 24, L.big, ICE); if (won) say(won, f + 3, n.name + 24 + c.h / 2 - 5, W) }
}
// ---------------------------------------------------------------- after a win: the receipt
/** One column of signs, one of words, one of numbers. One line is 14 high, one gap stands between two things. */
const receipt = (g, room, gap) => {
  const w = G.win, X1 = 20, out = []; let y = 0
  const put = (h, draw, skip = gap) => { out.push({y, h, draw}); y += h + skip }
  const row = (sign, name, value, c = N) => (x, y) => { if (sign) mark(sign, x + 6, y + 4.5, false, {ink: N}); say(name, x + (sign ? X1 : 0), y, c); if (value !== undefined) say(value, x + room, y, c, false, 1) }
  // a long name takes two rows, always in big letters
  const end = w.lost ? 'is blue' : 'is yours', title = w.p.name + ' ' + end, big = []; for (const word of title.split(' ')) { const next = big.length ? big[big.length - 1] + ' ' + word : word; if (big.length && wide(next, true) <= room) big[big.length - 1] = next; else big.push(word) }
  put(18 + (big.length - 1) * 24, (x, y) => big.forEach((l, i) => say(l, x, y + i * 24, N, true)))
  if (w.lost) { const n = rows(w.why, room).length; put(n * 14 - 5, (x, y) => rows(w.why, room).forEach((r, i) => say(r, x, y + i * 14))) }
  else {
    w.rows.forEach(([a, less], i) => put(9, row(null, a, less ? '-' + less : '0'), i < 2 ? 5 : gap))
    put(1, (x, y) => rect(x, y, room, 1, N))
    put(18, (x, y) => { say('Score', x, y + 5); say(w.score, x + room, y, N, true, 1) })
    if (w.coin) put(9, row('coin-flat', 'Coin', `${coins()} of ${total()}`)); else if (w.more) { const r = rows(w.more, room); put(r.length * 14 - 5, (x, y) => r.forEach((s, i) => say(s, x, y + i * 14))) }
    if (w.gift) { const r = rows(w.gift[2], room - X1); put(9 + r.length * 14, (x, y) => { row(w.gift[0], w.gift[1])(x, y); r.forEach((s, i) => say(s, x + X1, y + 14 + i * 14, S)); if (BOOK.some(b => b.key === w.gives)) { howSign(x + room - 8, y + 5, over === 'how'); G.how = {x: x - 4, y: y - 6, w: room + 8, h: 22 + r.length * 14} } }) }
    if (w.opens > 0) put(9, row('galaxy', `${GAL[w.opens].name} is open.`))
  }
  if (w.says) { const r = rows(w.says, room - X1); put(r.length * 14 - 5, (x, y) => { mark('face', x + 6, y + 4.5, false, {ink: N}); r.forEach((s, i) => say(s, x + X1, y + i * 14, S)) }) }
  return {out, h: y - gap}
}
const won = (g, dt) => {
  const EDGE = 16, ROOM = 14, up = L.up, W0 = up ? g.base.w : 216, room = W0 - 2 * EDGE, all = g.win.low - (up ? L.top + 8 : 10), w = G.win, t = Math.max(0, G.since - .7)
  let gap = 13, s = receipt(g, room, gap); const tall = () => s.h + 2 * EDGE, wider = by => { gap += by; s = receipt(g, room, gap) }
  // its air stands around the planet too
  const AIR = 1.09; let limit; const R = turning.r = up ? Math.round(clamp((all - ROOM - tall()) / 2 / AIR, Math.min(58, L.w * .3), L.w * .4)) : 98; limit = up ? Math.round(all - ROOM - 2 * R * AIR) : all
  while (tall() > limit && gap > 8) wider(-1); while (up && gap < 24) { wider(1); if (tall() > limit) { wider(-1); break } }
  // little to say: the paper stays short, and the planet comes down to it
  if (up && limit - tall() > 24) limit = tall()
  // a very low window: every line stays, the paper goes over the foot of the planet
  if (tall() > limit) limit = tall()
  stars(N, S, ICE); roll(dt); globe(w.p, up ? L.w / 2 : 104, up ? Math.max(L.top + 8 + R * AIR, g.win.low - limit - ROOM - R * AIR) : L.h / 2, R, turning.lon, turning.lat)
  let k = t / .4, out = 0, n = 0; for (const l of s.out) { if (k <= 0) break; n++; out = l.y + l.h * clamp(k * 1.6); k -= l.h < 3 ? .2 : l.h > 30 ? 1.3 : 1 }
  // only what matters is heard: the paper, the score, the coin, what is new
  if (n > printed) { printed = n; const tune = {2: ['step', .5], 6: ['claim-3', .8], 7: ['claim-5', .8], 8: ['rank', .8]}[n]; if (tune) sfx(...tune) }
  const full = t > 0 ? Math.min(limit, EDGE + out + (k > 0 ? (up ? Math.max(EDGE, limit - s.h - EDGE) : EDGE) * clamp(k * 2) : 0)) : 0, x = L.up ? Math.round((L.w - W0) / 2) : g.base.x - W0 - 10, y = Math.round(g.win.low - full)
  if (full > 0) { rect(x, y, W0, full, W); for (let i = 0; i < W0; i += 6) rect(x + i, y, 3, 2, N); for (const l of s.out) if (l.y + EDGE < full) l.draw(x + EDGE, y + EDGE + l.y) }
  if (L.up) rect(x, g.win.low - 1, W0, 2, S)
}
// ---------------------------------------------------------------- hands
const hit = p => keys().find(k => p.x >= k.x - 2 && p.x < k.x + k.w + 2 && p.y >= k.y - 2 && p.y < k.y + k.h + 3)
const press = k => { if (held?.o && held.o !== k.o) X.ghost(9); held = {...k, in: true}; if (k.o && !k.dear) X.ghost(k.o.what) }
const nearest = (list, p, most) => { const q = list.map(q => [Math.hypot(q.x - p.x, q.y - p.y) - (q.r || 0), q]).sort((a, b) => a[0] - b[0])[0]; return q && q[0] < most ? q[1] : null }
return {
  keys: () => keys(),
  level: () => level,
  room: () => { const g = geo(), w = g.win, c = Math.max(0, Math.round(L.w - 2 * w.x)), top = w.y - w.h / 2, low = L.h - w.y - w.h / 2, slim = Math.max(0, (w.h - w.w) / 2); return {c, above: top + (c ? slim : 0), below: low + (c ? slim : 0)} },
  enter() {
    held = null; over = null; G.hoverO = null; printed = 0; G.how = null; SCREENS[G.screen]?.enter?.(); G.told = null; X.ghost(9); X.focus(-1)
    if (G.screen === 'win') Object.assign(turning, {lon: -50, lat: 0, vx: 150, vy: 0, held: false, idle: 0, near: 1})
    if (G.screen !== 'map' || G.pause) return; trip = null; level = 'sun'; const w = G.win; if (G.at) { level = G.at; G.at = null; here = G.gal; cam = null; return }
    if (w?.opens > 0 && w.opens === G.gal && !w.seen) { w.seen = true; here = w.p.gal; cam = stand('sun', here); leave('sun', 1.5, true); sfx('build') } else { here = G.gal; cam = null }
  },
  draw(dt) {
    const g = geo(), look = SK(), said = {dt, keys: keys(), down: k => held?.id === k.id && held.in, hot: k => over === k.id}
    if (look && G.talk && !G.pause) { drawPlanet(); look.draw({g, ...said, keys: [], say: null, quiet: true}); chat(); return spaceKeys({...said, dark: false, white: true}) }
    if (look) { const quiet = G.pause || !!G.talk; drawPlanet(); look.draw({g, ...said, say: G.talk && !G.pause ? null : message(), quiet}); return }
    if (SCREENS[G.screen]) SCREENS[G.screen].draw(dt, g, said); else if (G.screen === 'map') { map(g, dt); if (!G.pause) about(g) } else won(g, dt)
    spaceKeys(said)
  },
  down(p) {
    if (G.info.wins && G.screen === 'match' && !G.pause) G.offer = false // said once
    if (held?.turn && level === 'planet' && G.screen === 'map') { held.two = {id: p.id, x: p.x, y: p.y}; held.moved = true; return true }
    const g = geo(), k = hit(p); if (k) { press(k); return true }
    if (p.x > L.w - 40 && p.y < L.top + 32 && (G.screen === 'match' || G.screen === 'map')) { act(G.pause ? 'resume' : 'pause'); return true }
    if (G.screen === 'match' && !G.talk && !G.pause && ownTurn()) { const b = barOf(), dx = p.x - b.x, dy = p.y - b.y; if (dy < 0 && Math.abs(Math.atan2(dx, -dy)) < SPAN / 2 && Math.hypot(dx, dy) > b.r - 9 && Math.hypot(dx, dy) < b.r + 22) { X.goal(); return true } }
    if (G.talk && !G.pause && G.screen === 'match' && p.y > g.base.y - 70) { further(); return true }
    if (G.pause) { act('resume'); return true }
    if (G.screen === 'match') return false
    held = {sky: true, id0: p.id, x: p.x, y: p.y, x0: p.x, y0: p.y, at: performance.now(), in: false}
    if (G.screen === 'win' || G.screen === 'free' || G.screen === 'map' && level === 'planet' && !trip) { held.turn = true; turning.held = true; turning.vx = turning.vy = 0 } return true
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
      if (SCREENS[G.screen]?.swipe && Math.abs(p.x - h.x0) > 24) return SCREENS[G.screen].swipe(p.x < h.x0 ? 1 : -1)
      if (h.moved) { if (performance.now() - h.at > 80) turning.vx = turning.vy = 0; return }
      if (G.screen === 'win') { G.since = Math.max(G.since, 9); return }
      if (SCREENS[G.screen]) { SCREENS[G.screen].tap?.(p, h); return }
      if (trip) { trip.t = Math.max(trip.t, .97); return }
      if (level === 'all') { const q = nearest(GAL, p, 46); if (q) into(q.g) } else if (level === 'sun') { const q = nearest(GAL[G.gal].orbits.flatMap(o => o.planets), p, 18); if (q) visit(q) } return
    }
    if (h.in && h.act) { lastTap = h.id; h.act() }
  },
  over(p) { const k = hit(p), o = k?.o && !k.dear ? k.o : null; if ((k?.id || null) !== over) { over = k?.id || null; if (o || G.hoverO) X.ghost(o ? o.what : 9); G.hoverO = k?.o || null } const sky = (G.screen === 'map' || G.screen === 'win') && !k; canvas.style.cursor = k ? 'pointer' : sky && !trip && (G.screen === 'win' || level === 'planet') ? 'grab' : sky && !trip && (level === 'all' ? nearest(GAL, p, 46) : nearest(GAL[G.gal].orbits.flatMap(o => o.planets), p, 18)) ? 'pointer' : '' },
  wheel(p, n) { if (G.screen !== 'map' || trip || G.pause) return G.screen !== 'match'; if (level === 'planet' && (n > 0 || turning.near > 1)) turning.near = clamp(turning.near * (n > 0 ? 1.12 : 1 / 1.12), 1, 2); else if (n < 0 && level !== 'all') outside(); else if (n > 0 && level === 'all') { const q = nearest(GAL, p, 90); if (q) into(q.g) } else if (n > 0 && level === 'sun') { const q = nearest(GAL[G.gal].orbits.flatMap(o => o.planets), p, 60); if (q) visit(q) } return true },
  tapped() { over = null; G.hoverO = null; X.focus(-1) },
  key(k) {
    if (G.talk && G.screen === 'match' && !G.pause) { if (k === 'go') further(); return }
    if (G.screen === 'map' && !G.pause) { if (trip) return; if (level === 'planet') { if (k === 'go') { if (isOpen(planet(G.hand))) act('play') } else if (k === 'undo') outside(); else { turning.vx = k === 'left' ? -120 : 120; turning.idle = 0 } } else if (k === 'go') { const m = keys().find(q => q.main); m?.act() } else if (k === 'undo') outside(); return }
    if (G.screen === 'match' && !G.pause) { const I = G.info, l = I.chosen === undefined ? [...I.ready, ...I.bases] : I.stops; if (!l?.length) return; G.at = ((G.at ?? -1) + (k === 'left' ? -1 : k === 'right' ? 1 : 0) + l.length) % l.length; if (k === 'go') { if (I.chosen === undefined) X.choose(l[G.at]); else X.tap(l[G.at]); G.at = -1 } else { X.focus(l[G.at]); sfx('step', .5) } return }
    if (SCREENS[G.screen]) { const all = keys(); return (k === 'go' ? all.find(q => q.star) : k === 'left' || k === 'right' ? null : all.find(q => q.id === 'leave'))?.act?.() || SCREENS[G.screen].swipe?.(k === 'left' ? -1 : 1) }
    if (k === 'go') act(G.pause ? 'resume' : 'map')
  },
}
})()
