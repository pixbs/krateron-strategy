// Makes data.js: the planets, houses and units of the store as the game draws them, and its letters and signs. node build.mjs
// Before it: git apply art/source/interface/store/dump.diff, cargo build -p x. After it: git apply -R the same. The scene is never committed.
import fs from 'fs'
import zlib from 'zlib'
import crypto from 'crypto'
import {execFileSync} from 'child_process'
const here = import.meta.dirname, root = here + '/../../../..', store = root + '/target/store'
fs.mkdirSync(store, {recursive: true})
const LOOKS = ['basalt', 'keep', 'saucer', 'tether', 'shell', 'fortress'], HOMES = ['ice', 'lava', 'moss', 'moor', 'pearl', 'sand']
const VIEWS = {units: {w: 320, h: 224, zoom: 2.2, dlat: -30, dlon: 5}, buildings: {w: 320, h: 224, zoom: 1.5, dlat: -22}, planet: {w: 176, h: 176, zoom: 0, dlat: -14}}
const jobs = []
const file = o => { const q = {level: 38, home: 'ice', race: 'basalt', units: 0, mode: 'full', w: 150, h: 150, above: 0, below: 0, zoom: 0, dlon: 0, dlat: -14, ...o}, name = `${store}/${crypto.createHash('md5').update(JSON.stringify(q)).digest('hex').slice(0, 12)}.raw`; if (!fs.existsSync(name)) jobs.push([name, q.level, q.home, q.race, q.units, q.mode, q.w, q.h, q.above, q.below, q.zoom, q.dlon, q.dlat].join(' ')); return name }
const read = name => { const b = fs.readFileSync(name), n = b.indexOf(10), v = b.subarray(0, n).toString().split(' ').map(Number); return {w: v[0], h: v[1], sky: v[2], at: [v[3], v[4]], ring: [0, 1, 2, 3, 4, 5].map(i => [v[5 + i * 2], v[6 + i * 2]]), pal: v.slice(-36), t: b.subarray(n + 1).map(c => c & 127)} }
const want = []
for (const [view, v] of Object.entries(VIEWS)) {
  for (const home of HOMES) { want.push([`g-${home}-${view}`, file({...v, home, mode: 'none'}), null, view]); for (const race of LOOKS) want.push([`h-${race}-${home}-${view}`, file({...v, home, race}), `g-${home}-${view}`]) }
  for (const race of LOOKS) want.push([`u-${race}-${view}`, file({...v, race, units: 1, mode: 'none'}), `g-ice-${view}`])
}
for (const race of LOOKS) want.push(['house-' + race, file({race, mode: 'lone', w: 260, h: 260, zoom: .12, dlat: -16}), null, 'house'])
if (jobs.length) { fs.writeFileSync(store + '/jobs.txt', jobs.join('\n') + '\n'); execFileSync(root + '/target/debug/x', ['look', 'store-raw', 'phone'], {cwd: root, env: {...process.env, STORE_JOBS: store + '/jobs.txt'}, stdio: 'ignore'}) }
const raws = {}, pics = {}, parts = []; let at = 0
for (const [name, from, under, view] of want) {
  let r = raws[name] = read(from), t = r.t, f = [r.w >> 1, r.h >> 1]
  if (under) t = t.map((c, i) => c === raws[under].t[i] ? 255 : c)
  if (view === 'units') { const seen = r.ring.slice(3).filter(([x]) => x >= 0); f = [0, 1].map(k => Math.round(seen.reduce((sum, p) => sum + p[k], 0) / seen.length)); f[1] -= 14 }
  if (view === 'buildings') f = [r.at[0], r.at[1] - 12]
  if (view === 'house') { const w = 52, h = 60, cut = new Uint8Array(w * h); for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) cut[y * w + x] = t[(r.at[1] - 5 - 30 + y) * r.w + r.at[0] - 26 + x]; t = cut; r = {...r, w, h}; f = [26, 30] }
  pics[name] = [r.w, r.h, r.sky, ...f, at]; parts.push(Buffer.from(t)); at += t.length
}
const pal = HOMES.flatMap(home => raws[`g-${home}-planet`].pal), text = n => fs.readFileSync(`${root}/crates/kit/sprites/${n}.txt`, 'utf8')
const SPRITES = {letters: text('letters') + '\n' + ['letters-ja', ...fs.readdirSync(root + '/crates/kit/sprites/letters-ja').map(n => 'letters-ja/' + n.slice(0, -4))].map(text).join('\n'), 'letters-big': text('letters-big'), signs: text('signs'), 'signs-big': text('signs-big')}
const z = zlib.deflateRawSync(Buffer.concat(parts), {level: 9}).toString('base64')
fs.writeFileSync(here + '/data.js', `// Made by build.mjs.\nconst SPRITES = ${JSON.stringify(SPRITES)}\nconst DATA = ${JSON.stringify({pal, pics, z})}\n`)
console.log('data.js', Math.round(fs.statSync(here + '/data.js').size / 1024), 'KB,', want.length, 'pictures,', jobs.length, 'asked of the game')
