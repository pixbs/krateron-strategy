// What all three directions share: the engine, sound, the state of the game, planets, and the page around it.
let X = null
const txt = at => new TextDecoder().decode(new Uint8Array(X.memory.buffer, at, X.length()))
/** The call comes first: it may move the memory. */
const grab = at => new Uint8Array(X.memory.buffer, at, X.length()).slice()
const bytes = s => Uint8Array.from(atob(s), c => c.charCodeAt(0))
// ---------------------------------------------------------------- sound: the files of the game, two at once as there
let audio = null; const tape = {}, voices = []
const wake = () => { if (!audio) { try { audio = new AudioContext() } catch { return } for (const [k, v] of Object.entries(SOUNDS)) audio.decodeAudioData(bytes(v).buffer).then(b => { tape[k] = b }, () => {}) } if (audio.state !== 'running') audio.resume() }
for (const k of ['pointerdown', 'pointerup', 'keydown']) addEventListener(k, wake, {capture: true})
const heard = []
/** Small sounds differ a little each time, so that they do not wear out. */
const sfx = (name, loud = 1, rate = /^(tap|step|choose)$/.test(name) ? 1 + (Math.random() - .5) * .1 : 1) => {
  heard.push(name); G.loud.push({name, loud, at: G.t}); if (G.loud.length > 6) G.loud.shift()
  if (!G.sound || !audio || !tape[name]) return
  if (voices.length > 2) { const v = voices.shift(); v.g.gain.linearRampToValueAtTime(0, audio.currentTime + .005); v.s.stop(audio.currentTime + .006) }
  const s = new AudioBufferSourceNode(audio, {buffer: tape[name], playbackRate: rate}), g = new GainNode(audio, {gain: loud}), v = {s, g}
  s.connect(g).connect(audio.destination); s.onended = () => { const i = voices.indexOf(v); if (i >= 0) voices.splice(i, 1) }; voices.push(v); s.start()
}
/** One of the five pitches of the game's tune. */
const note = (i, loud = .6) => sfx('claim-' + (((i % 5) + 5) % 5 + 1), loud)
const heardThere = () => { const s = txt(X.sounds()); if (s) for (const l of s.split('\n')) { const [n, half] = l.split(' '); sfx(n, half ? .5 : 1) } }
// ---------------------------------------------------------------- state
const G = {t: 0, dir: 'dial', screen: 'match', pause: false, sound: true, info: {options: [], shop: [], ready: [], bases: [], stops: [], dark: []}, id: 41, hard: false, hand: 41, gal: 1, talk: null, speak: false, skin: '', ptr: null, loud: [], best: {}, hards: new Set([31, 32]), win: null, since: 0, shake: 0}
const L = {w: 260, h: 563, up: true, big: true, top: 26, bot: 14, k: 3, point: 1.5}
const THING = {0: ['rank-1', 'Unit'], 1: ['rank-2', 'Rank up'], 2: ['rank-3', 'Rank up'], 3: ['panels', 'Panels'], 4: ['drill', 'Drill'], 5: ['tower', 'Tower'], 6: ['high-tower', 'High tower']}
const DOES = {0: 'Takes land, spires and panels.', 1: 'Raise a unit. It takes rank 1, drills and bases.', 2: 'It takes everything, and eats 1 ore a turn.', 3: 'Give 2 energy a turn.', 4: 'Turns 3 energy into 2 ore a turn.', 5: 'Stops rank 1, here and beside it.', 6: 'Stops rank 1 and 2, here and beside it. Eats 1 energy.'}
const GIFT = {rank2: ['rank-2', 'Rank 2', 'Raise a unit. It takes rank 1, drills and bases.'], guard: ['guard', 'Guard', 'No equal enters the land beside your units.'], rank3: ['rank-3', 'Rank 3', 'It takes everything, and eats 1 ore a turn.'], panels: ['panels', 'Panels', 'Build panels. They give 2 energy a turn.'], crossing: ['crossing', 'Crossing', 'Units step over one tile of water.'], again: ['twice', 'Again', 'A unit moves once more for 3 energy.'], drill: ['drill', 'Drill', 'Build drills. They turn 3 energy into 2 ore.'], harvest: ['harvest', 'Harvest', 'Clearing spires pays 2 ore.'], deep: ['deep', 'Deep drill', 'Each drill gives 3 ore instead of 2.'], tower: ['tower', 'Tower', 'Guards its tile and those beside it, like rank 1.'], high: ['high-tower', 'High tower', 'Raise a tower. Only rank 3 walks past it.'], free: ['free', 'Free', 'Planets without a name.'], size6: ['free', 'Size 6', 'Size 6 in free play.'], rivals3: ['rank-3', '3 rivals', 'A third rival in free play.'], sharp3: ['rank-3', 'Sharp', 'The sharpest rivals in free play.'], end: ['free', 'The end', '']}
const REAL = {tower: ['figures', 'tower'], high: ['figures', 'high-tower'], panels: ['tiles', 'panels'], drill: ['tiles', 'drill']}
// One sun for each gate of the game: 3, 7 and 13 planets won. Four systems of today are four orbits here.
let SYS = [], GAL = [], ALL = []
const wins = () => ALL.filter(p => G.best[p.id]).length
const coins = () => ALL.reduce((n, p) => n + (G.best[p.id] ? p.coins : 0) + (G.hards.has(p.id) ? 1 : 0), 0)
const total = () => ALL.reduce((n, p) => n + p.coins + 1, 0)
/** A planet turns, and lingers where its land is seen. */
const spin = (p, t) => { const u = (t / (13 + p.id % 4 * 2) + p.phase * 7) % 1; return u < .75 ? lerp(-.6, .6, u / .75) : lerp(.6, 2 * Math.PI - .6, soft((u - .75) / .25)) }
const planet = id => ALL.find(p => p.id === id)
const isOpen = p => !!G.best[p.id] || (wins() >= p.needs && (!p.after || !!G.best[p.after.id]))
const why = p => wins() < p.needs ? `Win ${p.needs} planets. You have ${wins()}.` : `Win ${p.after.name} first.`
/** A talk: one message at a time, each by one character. A line without a name is the ring's. */
const talk = said => {
  const lines = said?.map(l => typeof l === 'string' ? {who: 'ring', text: l.replace('I am Whin. I stood here when all planets shared one light.', 'All planets once shared one light.')} : {who: l[0], text: l[1]})
  if (lines?.length) { G.talk = {lines, i: 0, at: 0, stage: [null, null], came: [0, 0], last: 0, many: new Set(lines.map(l => l.who)).size > 1}; speak() }
}
/** Two stand there at most: who speaks, and who was spoken to. Somebody new takes the place of the one who spoke longer ago. */
const speak = () => { const q = G.talk, {who} = q.lines[q.i]; let side = q.stage.indexOf(who); if (side < 0) { side = q.stage[0] === null ? 0 : 1 - q.last; q.stage[side] = who; q.came[side] = G.t } q.last = side; q.at = G.t; sfx('claim-1', .5, GUIDE[who][6]) }
const spoken = () => Math.floor((G.t - G.talk.at) * 48), further = () => { const q = G.talk; if (spoken() < q.lines[q.i].text.length) q.at = -99; else if (++q.i < q.lines.length) speak(); else hush() }, hush = () => { G.talk = null; sfx('tap') }
const setUp = () => {
  SYS = JSON.parse(txt(X.planets()))
  GAL = [[0], [1, 2, 3, 4], [5, 6], [7]].map((list, g) => {
    const orbits = g === 0 ? SYS[0].planets.map(p => ({name: '', planets: [p]})) : list.map(i => ({name: SYS[i].name, planets: SYS[i].planets}))
    return {g, needs: SYS[list[0]].needs, title: g === 0 ? 'Tuff' : g === 3 ? 'Krateron' : '', orbits}
  })
  for (const s of SYS) s.planets.forEach((p, i) => { p.needs = s.needs; p.after = s.planets[i - 1]; p.system = s.name })
  for (const g of GAL) g.orbits.forEach((o, i) => o.planets.forEach((p, k) => Object.assign(p, {gal: g.g, orbit: i, phase: .06 + ((g.orbits.length === 4 ? [0, 2, 1, 3][i] : i) + k * g.orbits.length) / g.orbits.reduce((n, o) => n + o.planets.length, 0), speed: 1 / 150})))
  ALL = SYS.flatMap(s => s.planets); for (const p of ALL) if (p.best) G.best[p.id] = p.best
}
/** Where a planet stands on its orbit, in turns. */
const turnOf = p => p.phase + G.t * p.speed
// ---------------------------------------------------------------- planets
const balls = new Map()
const ball = (p, x, y, r, {closed = !isOpen(p), still = false} = {}) => {
  r = Math.max(2, Math.round(r)); const step = still ? 0 : Math.floor(G.t * 12), key = p.id + ':' + r + ':' + closed + still; let b = balls.get(key)
  if (!b || (!closed && b.step !== step)) { if (balls.size > 90) balls.clear(); b = {step, t: grab(X.ball(p.id, r, still ? 0 : spin(p, step / 12), closed))}; balls.set(key, b) }
  put(b.t, 2 * (r + 4) + 1, x, y, 255)
}
const put = (t, side, x, y, none) => { x = Math.round(x - (side - 1) / 2); y = Math.round(y - (side - 1) / 2); for (let r = 0, i = 0; r < side; r++) for (let c = 0; c < side; c++, i++) if (t[i] !== none) px(x + c, y + r, t[i]) }
/** The real planet, whole, turned by so many degrees. Its sky is cut away from the corners inwards. */
let hero = {}
const globe = (p, x, y, r, lon = 0, lat = 0) => {
  const side = Math.round(r * 2.44), u = Math.round(lon), v = Math.round(lat), key = [p.id, side, u, v].join()
  if (hero.key !== key) {
    const t = grab(X.globe(p.id, side, ((u + 180) % 360 + 360) % 360 - 180, v)), todo = [0, side - 1, side * (side - 1), side * side - 1]; for (const i of todo) t[i] = 255
    while (todo.length) { const i = todo.pop(), c = i % side; for (const k of [c > 0 ? i - 1 : -1, c < side - 1 ? i + 1 : -1, i - side, i + side]) if (k >= 0 && k < t.length && t[k] === ICE) { t[k] = 255; todo.push(k) } }
    hero = {key, t, side}
  }
  put(hero.t, side, x, y, 255)
}
/** A planet in the hand: it follows the finger, rolls on, and after a while turns by itself and lingers over its land. */
const turning = {lon: 0, lat: 0, vx: 0, vy: 0, held: false, idle: 9, r: 60, near: 1}
const roll = dt => { const q = turning; if (q.held) return; q.idle += dt; q.lon += q.vx * dt; q.lat = clamp(q.lat + q.vy * dt, -65, 65); const k = Math.exp(-dt * 3); q.vx *= k; q.vy *= k; if (q.idle > 2) { q.lon += dt * 14 * (1 - .8 * Math.cos(q.lon / 57.3)); q.lat *= Math.exp(-dt * .6) } }
const grip = (dx, dy, dt) => { const q = turning, k = 57.3 / q.r; q.lon -= dx * k; q.lat = clamp(q.lat + dy * k, -65, 65); q.vx = q.vx * .6 - dx * k / Math.max(.008, dt) * .4; q.vy = q.vy * .6 + dy * k / Math.max(.008, dt) * .4; q.vx = clamp(q.vx, -400, 400); q.vy = clamp(q.vy, -300, 300); q.idle = 0 }
const STAR = Array.from({length: 150}, (_, i) => { const a = Math.sin(i * 127.1) * 43758.5, b = Math.sin(i * 311.7) * 24634.6; return [a - Math.floor(a), b - Math.floor(b), i % 7] })
const stars = (ground, dim, bright, dx = 0, dy = 0) => { P.t.fill(ground); for (const [a, b, k] of STAR) { const d = k === 0 ? 1 : .5, x = ((a * P.w + dx * d) % P.w + P.w) % P.w, y = ((b * P.h + dy * d) % P.h + P.h) % P.h; px(x, y, k === 0 && Math.floor(G.t * 2 + a * 9) % 5 ? bright : dim) } }
/** Light itself has no side: a snow disc and two flat rings of its glow that breathe slowly. */
const sun = (x, y, r) => { const b = r < 8 ? 0 : Math.round(Math.sin(G.t * 1.2)); if (r >= 3) { disc(x, y, r * 1.5 + b, S); disc(x, y, r * 1.22 + (b > 0 ? 1 : 0), ICE) } disc(x, y, r, W) }
const coinsOf = p => Array.from({length: p.coins + 1}, (_, i) => i < p.coins ? !!G.best[p.id] : G.hards.has(p.id))
const drawCoins = (p, x, y, big, c = N) => { for (const has of coinsOf(p)) { const s = icon('coin', big); if (has) sprite(s, x, y); else { const r = (s.w - 1) / 2; circle(x + r, y + r, r - .5, c) } x += s.w + 2 } return x }
// ---------------------------------------------------------------- the match on the planet
const spot = v => v < 0 ? null : [(v >> 16) - 4096, (v & 65535) - 4096]
const aside = q => q && [q[0] - (L.c || 0), q[1]], topOf = i => aside(spot(X.top(i))), at = (i, h = 0) => aside(spot(X.at(i, h)))
/** The circle the planet makes on the screen now. */
const edgeOf = () => ({x: X.circle(0) - (L.c || 0), y: X.circle(1), r: X.circle(2)})
const drawPlanet = () => { const c = L.c || 0, w = L.w + c, from = X.tones(), t = new Uint8Array(X.memory.buffer, from, w * L.h); if (!c) P.t.set(t); else for (let y = 0; y < L.h; y++) P.t.set(t.subarray(y * w + c, y * w + w), y * P.w) }
/** The signs of the game over its tiles. */
const signs = (big = L.up) => {
  const I = G.info; if (!I.own || I.arrives || I.moving) return
  const over = (i, name, up, o) => { const q = topOf(i); if (q) { const s = icon(name, big); sprite(s, q[0] - s.w / 2, q[1] - 3 - s.h - up, o) } }
  for (const i of I.dark) if (Math.floor(G.t * 12) % 12 !== 3) over(i, 'dark', 0)
  if (I.chosen === undefined) { I.ready.forEach((i, k) => I.dark.includes(i) || over(i, 'lamp', hop(G.t, k))); I.bases.forEach((i, k) => over(i, 'ore', hop(G.t, k + 3))) }
  ;(I.hits || []).forEach((i, k) => over(i, 'target', hop(G.t, k)))
  ;(I.closed || []).forEach((i, k) => { if (I.needs[k] > 1) over(i, 'need-rank-' + I.needs[k], 0) })
}
const ownTurn = () => G.info.own && !G.info.arrives
/** What the line says now. */
const lineNow = () => G.info.note || G.info.words || null
// ---------------------------------------------------------------- going from one place to another
const D = {}
const room = () => { const r = D[G.dir].room(); L.c = r.c || 0; X.room(L.w + L.c, L.h, r.above, r.below, L.point) }
const refresh = () => { G.info = JSON.parse(txt(X.info())) }
const go = (screen, more = {}) => { Object.assign(G, {screen, pause: false, since: 0, talk: null}, more); D[G.dir].enter?.(); shade() }
const begin = (id, hard = false, middle = false, ripe = false) => { G.id = id; G.hard = hard; G.offer = undefined; if (ripe) X.ripe(); else X.open(id, hard, middle); room(); balls.clear(); hero = {}; go('match'); refresh(); G.landing = true }
const finish = () => {
  const s = JSON.parse(txt(X.score())), p = planet(G.id), lost = G.info.winner !== 0
  const before = coins(), gate = GAL.findIndex(g => g.needs > wins())
  const first = !G.best[p.id]
  if (!lost) { X.keep(); balls.clear(); hero = {}; if (G.hard) G.hards.add(p.id); G.best[p.id] = Math.max(G.best[p.id] || 0, s.score) }
  const worst = [['turns', `In ${s.par} turns`], ['bases', 'With no base lost'], ['units', 'With no unit lost']].reduce((a, b) => s[b[0]][1] > s[a[0]][1] ? b : a)
  G.win = {p, lost, rows: [[(G.info.turn > s.turns[0] ? `Goal in turn ${s.turns[0]}` : `Turns ${s.turns[0]}`) + `, good is ${s.par}`, s.turns[1]], [`Units lost ${s.units[0]}`, s.units[1]], [`Bases lost ${s.bases[0]}`, s.bases[1]]], score: s.score, coin: coins() - before, gift: first && !lost ? GIFT[p.gives] : null, gives: p.gives, more: s.score < 100 ? worst[1] + ' it is worth more.' : '', opens: gate > 0 && wins() >= GAL[gate].needs ? gate : -1,
    why: G.info.his >= G.info.hold ? `Blue held ${G.info.need} of ${G.info.land} tiles for ${G.info.hold} ${G.info.hold === 1 ? 'turn' : 'turns'}.` : 'Rank 2 took your last base. No free tile was left for a new one.', says: lost ? 'He was faster. Look at the small planet and take the empty side first.' : first ? p.win : ''}
  G.hand = p.id; G.gal = p.gal; sfx(lost ? 'loss' : 'win'); go('win')
}
/** Everything that is a word on a button. False: it cannot be done. */
const act = id => {
  const p = planet(G.hand)
  const no = () => { sfx('no'); G.shake = G.t; return false }
  if (id === 'pause') { sfx('tap'); G.pause = true; D[G.dir].enter?.() }
  else if (id === 'resume') { sfx('tap'); G.pause = false; D[G.dir].enter?.() }
  else if (id === 'sound') { G.sound = !G.sound; sfx('choose') }
  else if (id === 'win') X.win()
  else if (id === 'end') { if (!ownTurn()) return X.hurry(); X.end() }
  else if (id === 'undo') { if (!G.info.undo) return no(); X.undo() }
  else if (id === 'map') { sfx('tap'); if (G.win?.opens > 0 && G.screen === 'win') { G.gal = G.win.opens; G.hand = GAL[G.gal].orbits[0].planets[0].id } go('map') }
  else if (id === 'again') { sfx('build'); if (G.screen === 'win' && G.id === 41 && !G.hard) { delete G.best[41]; begin(41, false, true) } else begin(G.id, G.hard) }
  else if (id === 'hard') { if (!G.best[G.screen === 'win' ? G.id : p.id]) return no(); sfx('build'); begin(G.screen === 'win' ? G.id : p.id, true) }
  else if (id === 'play') { if (!isOpen(p)) return no(); sfx('build'); G.speak = true; begin(p.id, false, p.id === 41 && !G.best[41]) }
  else if (id === 'free') { G.info.note = null; return no() }
  else if (id === 'next' || id === 'prev') { const g = G.gal + (id === 'next' ? 1 : -1); if (!GAL[g]) return no(); G.gal = g; const list = GAL[g].orbits.flatMap(o => o.planets); G.hand = (list.find(p => isOpen(p) && !G.best[p.id]) || list[0]).id; sfx('rank') }
  return true
}
// ---------------------------------------------------------------- the page around it
const canvas = document.querySelector('canvas'), show = canvas.getContext('2d'), store = document.createElement('canvas'), pen = store.getContext('2d')
let image = null, buffer = null, phone = false
const fit = () => {
  const box = document.querySelector('main').getBoundingClientRect(), dpr = Math.max(1, devicePixelRatio || 1); let w = box.width, h = box.height, W0, H0
  const framed = phone && w > 480, native = w <= 480
  if (framed) { h = Math.min(844, h - 16); w = h * 390 / 844; W0 = 780; H0 = 1688 }
  else { if (!native) h = Math.min(h, w / 1.35); W0 = Math.round(w * dpr); H0 = Math.round(h * dpr) }
  L.up = H0 > W0
  if (L.up) { L.k = Math.max(1, Math.min(Math.floor(W0 / 260), Math.floor(H0 / 370))); L.w = Math.ceil(W0 / L.k); L.h = Math.ceil(H0 / L.k); L.point = framed ? 1.5 : L.k / dpr }
  // lying: about 300 high. Where a screen is too small for whole pixels, the browser makes it smaller
  else { const k = Math.floor(H0 / 300); L.k = Math.max(3, k); L.h = k >= 2 ? Math.ceil(H0 / k) : 300; if (L.h > 350) L.h = 300; L.w = Math.round(L.h * W0 / H0); L.point = h / L.h }
  L.big = L.up && L.point < 2.2; L.top = framed ? 24 : 6; L.bot = framed ? 12 : 4; L.css = w / L.w; L.low = L.up && L.h < 480
  P.w = store.width = L.w; P.h = store.height = L.h; P.t = new Uint8Array(L.w * L.h); image = pen.createImageData(L.w, L.h); buffer = new Uint32Array(image.data.buffer)
  canvas.width = L.w * L.k; canvas.height = L.h * L.k; canvas.style.width = L.w * L.css + 'px'; canvas.style.height = L.h * L.css + 'px'; canvas.className = framed ? 'framed' : ''
  if (X) { room(); D[G.dir].enter?.() }
}
let last = 0, ended = 0
const tick = now => {
  const dt = Math.min(.1, Math.max(0, (now - last) / 1000)); last = now; G.t += dt; G.since += dt
  if (G.screen === 'match' && !G.pause) { X.step(dt); heardThere(); refresh(); if (G.info.winner >= 0 && !G.info.moving) { ended += dt; if (ended > 1.1) { ended = 0; finish() } } else ended = 0 }
  if (!G.info.arrives && G.landing) { G.landing = false; if (G.speak) { talk(planet(G.id).start); G.speak = false } }
  if (G.t > .4 && !G.info.arrives && !G.info.moving) { const p = [...GAL[G.gal].orbits.flatMap(o => o.planets), ...ALL].find(p => !p.warm); if (p) { p.warm = true; X.globe(p.id, 60, 0, 0) } }
  D[G.dir].draw(dt)
  for (let i = 0; i < P.t.length; i++) buffer[i] = RGBA[P.t[i]]
  pen.putImageData(image, 0, 0); show.imageSmoothingEnabled = false; show.drawImage(store, 0, 0, canvas.width, canvas.height)
}
let told = ''
const loop = now => { tick(now); const now1 = !!G.talk + ':' + !!G.info.wins + G.screen; if (told !== now1) { told = now1; shade() } requestAnimationFrame(loop) }
const where = e => { const b = canvas.getBoundingClientRect(); return {x: (e.clientX - b.left) / L.css, y: (e.clientY - b.top) / L.css, id: e.pointerId & 65535} }
let own = null
/** What the direction does not take is for the planet. */
canvas.addEventListener('pointerdown', e => { try { canvas.setPointerCapture(e.pointerId) } catch {} const p = where(e); own = D[G.dir].down(p) ? 'ui' : G.screen === 'match' && !G.pause ? 'planet' : null; if (own === 'planet') X.pointer(0, p.id, p.x + L.c, p.y) })
canvas.addEventListener('pointerleave', () => { G.ptr = null })
canvas.addEventListener('pointermove', e => { const p = where(e); G.ptr = p; if (own === 'ui') D[G.dir].move(p); else if (own === 'planet') X.pointer(1, p.id, p.x + L.c, p.y); else D[G.dir].over?.(p) })
const lift = e => { const p = where(e); if (own === 'ui') D[G.dir].up(p); else if (own === 'planet') { X.pointer(1, p.id, p.x + L.c, p.y); const i = X.pointer(e.type === 'pointercancel' ? 3 : 2, p.id, p.x + L.c, p.y); if (i !== -1) { if (G.talk) further(); else { D[G.dir].tapped?.(i); X.tap(i) } } } own = null }
canvas.addEventListener('pointerup', lift); canvas.addEventListener('pointercancel', lift)
canvas.addEventListener('wheel', e => { e.preventDefault(); const p = where(e), n = e.deltaY > 0 ? -1 : 1; if (D[G.dir].wheel?.(p, n)) return; if (G.screen === 'match') X.wheel(p.x + L.c, p.y, n) }, {passive: false})
addEventListener('keydown', e => { if (e.target.closest?.('nav')) return; const k = {ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'left', ArrowDown: 'right', Enter: 'go', ' ': 'end', Backspace: 'undo', Escape: 'pause'}[e.key]; if (!k) return; e.preventDefault(); if (k === 'pause') act(G.pause ? 'resume' : 'pause'); else if (G.screen === 'match' && !G.pause && (k === 'end' || k === 'undo')) act(k); else D[G.dir].key?.(k) })
/** The buttons of the page show where one is. */
const shade = () => { for (const b of document.querySelectorAll('nav button')) b.setAttribute('aria-pressed', String({dir: G.dir, skin: G.skin, view: G.talk ? 'talk' : G.screen === 'match' && G.info.wins ? 'goal' : G.screen, size: phone ? 'phone' : 'wide'}[b.dataset.kind] === b.dataset.to)); const row = document.querySelector('.skins'), on = G.screen === 'match' && !G.talk; if (row && row.hidden === on) { row.hidden = !on; fit() } }
document.querySelector('nav').addEventListener('click', e => {
  const b = e.target.closest('button'); if (!b || !X) return; const {kind, to} = b.dataset
  if (kind === 'size') { phone = to === 'phone'; fit() }
  if (kind === 'view') { if (to === 'match') begin(41, false, true); if (to === 'goal') begin(41, false, false, true); if (to === 'map') { sfx('tap'); go('map') } if (to === 'win') { delete G.best[41]; X.open(41, false, true); X.finish(); refresh(); G.id = 41; G.hard = false; finish() } }
  if (kind === 'skin') { G.skin = to; sfx('choose'); room() }
  shade(); b.blur()
})
addEventListener('resize', fit)
const start = async () => {
  X = (await WebAssembly.instantiate(bytes(WASM))).instance.exports; X.step(0); setUp()
  fit(); begin(41, false, false, true); shade()
  tick(performance.now()); requestAnimationFrame(loop)
  let seen = 0; setInterval(() => { if (last === seen) tick(performance.now()); seen = last }, 250)
}
