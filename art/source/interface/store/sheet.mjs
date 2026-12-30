// Draws the three ways of the store on one sheet: node sheet.mjs [out.png]
// The planets come from the game itself: `git apply art/source/interface/store/dump.diff` and `cargo build -p x` first. Nothing of that is committed.
import fs from 'fs'
import zlib from 'zlib'
import crypto from 'crypto'
import {execFileSync} from 'child_process'
const here = import.meta.dirname, root = here + '/../../../..', store = root + '/target/store'
fs.mkdirSync(store, {recursive: true})
const SPRITES = Object.fromEntries(['letters', 'letters-big', 'signs', 'signs-big'].map(n => [n, fs.readFileSync(`${root}/crates/kit/sprites/${n}.txt`, 'utf8')]))
const code = fs.readFileSync(here + '/../kit.js', 'utf8') + '\n' + fs.readFileSync(here + '/store.js', 'utf8') + '\nreturn {P, L, PAL, N, S, ICE, W, say, rect, wide, stock, way1, way2, way2sky, way3, way3comb, mixed}'
const K = new Function('SPRITES', code)(SPRITES)

// ---------------------------------------------------------------- pictures of the game
const PALS = [K.PAL.flat().join()], jobs = new Map()
let dry = true
const shot = o => { const q = {level: 38, home: 'ice', race: 'basalt', units: 1, mode: 'full', w: 150, h: 150, above: 0, below: 0, zoom: 0, dlon: 0, dlat: -14, ...o}, key = JSON.stringify(q), file = `${store}/${crypto.createHash('md5').update(key).digest('hex').slice(0, 12)}.raw`
  if (!fs.existsSync(file)) { jobs.set(key, [file, q.level, q.home, q.race, q.units, q.mode, q.w, q.h, q.above, q.below, q.zoom, q.dlon, q.dlat].join(' ')); if (dry) return {w: q.w, h: q.h, sky: 2, t: new Uint8Array(q.w * q.h).fill(130), at: [q.w >> 1, q.h >> 1], ring: Array(6).fill([q.w >> 1, q.h >> 1]), base: 0} }
  const b = fs.readFileSync(file), n = b.indexOf(10), v = b.subarray(0, n).toString().split(' ').map(Number), pal = v.slice(-36).join(); let block = PALS.indexOf(pal); if (block < 0) block = PALS.push(pal) - 1
  return {w: v[0], h: v[1], sky: v[2], at: [v[3], v[4]], ring: [0, 1, 2, 3, 4, 5].map(i => [v[5 + i * 2], v[6 + i * 2]]), t: b.subarray(n + 1), base: block * 12, cut: o.cut} }
const frame = up => up ? {w: 260, h: 562} : {w: 236, h: 300}
/** What the screens ask for. wear: the planet, the houses and the units that are worn or tried on. */
const shots = wear => ({
  home: wear.home,
  near: (look, home) => shot({home, race: look, w: 240, h: 240, zoom: 1, dlat: -16}),
  house: look => shot({race: look, units: 0, mode: 'lone', w: 260, h: 260, zoom: .12, dlat: -16}),
  squad: (look, home) => shot({home, race: look, w: 260, h: 260, zoom: 1.7, dlat: -16}),
  small: home => shot({home, units: 0, mode: 'bare', w: 64, h: 64, dlat: -10}),
  own: up => { const f = {...frame(up), home: wear.home, ...(up ? {above: 60, below: 310} : {above: 30, below: 30})}; return K.mixed(shot({...f, race: wear.houses, units: 0}), shot({...f, race: wear.units}), shot({...f, race: wear.units, units: 0})) },
  visit: (look, home, up) => shot({...frame(up), home, race: look, ...(up ? {above: 50, below: 262} : {above: 14, below: 14})}),
  scene: (look, kind, skin, w, h) => shot(kind === 'planet' ? {home: HOME[look], units: 0, mode: 'bare', w, h, zoom: .25} : {race: look, w, h, zoom: kind === 'units' ? 2.2 : 1.5, dlat: kind === 'units' ? -30 : -22, dlon: kind === 'units' ? 5 : 0}),
})
const HOME = {basalt: 'ice', keep: 'lava', saucer: 'moss', tether: 'moor', shell: 'pearl', fortress: 'sand'}

// ---------------------------------------------------------------- the screens
const NOW = {open: 3, have: ['1 0 0', '1 2 0'], use: ['1 0 0', '0 1 0', '0 2 0']}, FULL = {open: 9, have: ['1 0 0', '1 2 0', '3 1 0', '5 2 0', '7 0 1', '7 0 2', '2 1 0', '7 1 0'], use: ['7 0 1', '3 1 0', '5 2 0']}
const worn = {now: {home: 'ice', houses: 'basalt', units: 'keep'}, full: {home: 'sand', houses: 'tether', units: 'fortress'}}
const STATES = {
  buy: [false, {...NOW, coins: 12, at: 2, kind: 1}, {...worn.now, houses: 'saucer'}],
  own: [false, {...NOW, coins: 12, at: 0, kind: 0}, {...worn.now, units: 'basalt'}],
  closed: [false, {...NOW, coins: 12, at: 5, kind: 0}, worn.now],
  use: [true, {...FULL, coins: 9, at: 7, kind: 0, skin: 2}, worn.full],
  dear: [true, {...FULL, coins: 8, at: 8, kind: 1, skin: 0}, worn.full],
  far: [true, {...FULL, coins: 9, at: 7, kind: 0, skin: 1}, worn.full],
}
const screen = (way, state, up) => { const [full, o, wear] = STATES[state], w = up ? 260 : 480, h = up ? 562 : 300; Object.assign(K.L, {w, h, up, top: up ? 32 : 0}); Object.assign(K.P, {w, h, t: new Uint8Array(w * h)}); K[way](shots(wear), K.stock(full, o)); return {w, h, t: K.P.t} }
const ROWS = [
  ['1  Fitting room', 'Your own planet wears it. The races stand on a wheel around it, their things below.', [['way1', 'own', 1, 'phone, now: basalt'], ['way1', 'buy', 1, 'phone, now: for sale'], ['way1', 'use', 1, 'phone, full: bought'], ['way1', 'closed', 0, 'desktop, now: not won yet'], ['way1', 'dear', 0, 'desktop, full: too dear']]],
  ['2  Journey', 'The galaxies are the shelves. Each race shows its things at home, in its own light.', [['way2sky', 'far', 1, 'phone, full: first step'], ['way2', 'buy', 1, 'phone, now: for sale'], ['way2', 'use', 1, 'phone, full: bought'], ['way2', 'closed', 0, 'desktop, now: not won yet'], ['way2', 'dear', 0, 'desktop, full: too dear']]],
  ['3  Window', 'A comb of races, then one thing a page, in a window that plays.', [['way3comb', 'far', 1, 'phone, full: first step'], ['way3', 'buy', 1, 'phone, now: for sale'], ['way3', 'use', 1, 'phone, full: bought'], ['way3comb', 'closed', 0, 'desktop, now: not won yet'], ['way3', 'dear', 0, 'desktop, full: too dear']]],
]
const all = () => ROWS.map(([, , list]) => list.map(([way, state, up]) => screen(way, state, !!up)))
all(); dry = false
if (jobs.size) { fs.writeFileSync(store + '/jobs.txt', [...jobs.values()].join('\n') + '\n'); execFileSync(root + '/target/debug/x', ['look', 'store-raw', 'phone'], {cwd: root, env: {...process.env, STORE_JOBS: store + '/jobs.txt'}, stdio: 'ignore'}) }
const drawn = all()

// ---------------------------------------------------------------- the sheet, two pixels for one
const Z = 2, PAD = 20, GAP = 16, HEAD = 46, LABEL = 16, rowH = HEAD + 562 + LABEL + 2 * 300 + 3 * GAP + LABEL - 300 - LABEL
const SW = PAD * 2 + 3 * 260 + 480 + 3 * GAP, RH = HEAD + Math.max(562, 2 * 300 + GAP + LABEL) + LABEL + PAD, SH = PAD + ROWS.length * RH
Object.assign(K.P, {w: SW, h: SH, t: new Uint8Array(SW * SH).fill(K.ICE)}); const sheet = K.P.t
const blit = (pic, x, y) => { for (let b = 0; b < pic.h; b++) sheet.set(pic.t.subarray(b * pic.w, (b + 1) * pic.w), (y + b) * SW + x) }
ROWS.forEach(([name, line, list], r) => { const y0 = PAD + r * RH; K.say(name, PAD, y0 + 4, K.N, true); K.say(line, PAD, y0 + 30, K.N)
  list.forEach(([, , up, label], i) => { const pic = drawn[r][i], x = up ? PAD + i * (260 + GAP) : PAD + 3 * (260 + GAP), y = y0 + HEAD + (up ? 0 : (i - 3) * (300 + GAP + LABEL)); K.rect(x - 1, y - 1, pic.w + 2, pic.h + 2, K.N); blit(pic, x, y); K.say(label, x, y + pic.h + 5, K.N) }) })
const pal = PALS.flatMap(p => p.split(',').map(Number)), rgba = new Uint8Array(SW * Z * SH * Z * 4)
for (let y = 0; y < SH * Z; y++) for (let x = 0; x < SW * Z; x++) { const k = sheet[(y / Z | 0) * SW + (x / Z | 0)] * 3, i = (y * SW * Z + x) * 4; rgba[i] = pal[k]; rgba[i + 1] = pal[k + 1]; rgba[i + 2] = pal[k + 2]; rgba[i + 3] = 255 }
const crcT = new Uint32Array(256).map((_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0 }), crc = b => { let c = ~0; for (const x of b) c = crcT[(c ^ x) & 255] ^ (c >>> 8); return ~c >>> 0 }
const chunk = (t, d) => { const l = Buffer.alloc(4); l.writeUInt32BE(d.length); const b = Buffer.concat([Buffer.from(t), d]), c = Buffer.alloc(4); c.writeUInt32BE(crc(b)); return Buffer.concat([l, b, c]) }
const W2 = SW * Z, H2 = SH * Z, lines = Buffer.alloc((W2 * 4 + 1) * H2); for (let y = 0; y < H2; y++) Buffer.from(rgba.buffer, y * W2 * 4, W2 * 4).copy(lines, y * (W2 * 4 + 1) + 1)
const ih = Buffer.alloc(13); ih.writeUInt32BE(W2, 0); ih.writeUInt32BE(H2, 4); ih[8] = 8; ih[9] = 6
const out = process.argv[2] || here + '/look/ways.png'; fs.mkdirSync(here + '/look', {recursive: true})
fs.writeFileSync(out, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('IDAT', zlib.deflateSync(lines, {level: 9})), chunk('IEND', Buffer.alloc(0))]))
console.log(out, W2, H2, 'planets asked of the game:', jobs.size)
