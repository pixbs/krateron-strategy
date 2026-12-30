// Pictures of the store in look/, one pixel each, and three times as large in docs/interface. node look.mjs
import fs from 'fs'
import zlib from 'zlib'
const here = import.meta.dirname, src = n => fs.readFileSync(here + '/' + n, 'utf8')
const K = new Function(src('data.js') + src('../kit.js') + src('store.js') + '\nreturn {P, L, DATA, PAL, unpack, start, draw, press}')()
K.unpack(zlib.inflateRawSync(Buffer.from(K.DATA.z, 'base64')))
const crcT = new Uint32Array(256).map((_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0 }), crc = b => { let c = ~0; for (const x of b) c = crcT[(c ^ x) & 255] ^ (c >>> 8); return ~c >>> 0 }
const chunk = (t, d) => { const l = Buffer.alloc(4); l.writeUInt32BE(d.length); const b = Buffer.concat([Buffer.from(t), d]), c = Buffer.alloc(4); c.writeUInt32BE(crc(b)); return Buffer.concat([l, b, c]) }
/** A file with a palette: the twelve tones of each planet. */
const png = (file, w, h, t, z) => { const lines = Buffer.alloc((w * z + 1) * h * z); for (let y = 0; y < h * z; y++) for (let x = 0; x < w * z; x++) lines[y * (w * z + 1) + 1 + x] = t[(y / z | 0) * w + (x / z | 0)]; const ih = Buffer.alloc(13); ih.writeUInt32BE(w * z, 0); ih.writeUInt32BE(h * z, 4); ih[8] = 8; ih[9] = 3
  fs.writeFileSync(file, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ih), chunk('PLTE', Buffer.from(K.DATA.pal)), chunk('IDAT', zlib.deflateSync(lines, {level: 9})), chunk('IEND', Buffer.alloc(0))])) }
const SIZES = {phone: [260, 562, 32], lying: [563, 260, 0], tablet: [274, 394, 0], desktop: [480, 300, 0]}
const STATES = {
  races: [false, {at: 2}], 'races-closed': [false, {at: 5}], 'races-many': [true, {at: 7}],
  buy: [false, {screen: 'race', at: 2, kind: 1}], planet: [false, {screen: 'race', at: 1, kind: 2}], basalt: [false, {screen: 'race', at: 0, kind: 0}],
  many: [true, {screen: 'race', at: 7, kind: 0, skin: 2}], dear: [true, {screen: 'race', at: 8, kind: 1, coins: 8}],
}
const shot = (state, size, lang = 'en') => { const [full, o] = STATES[state], [w, h, top] = SIZES[size]; Object.assign(K.L, {w, h, top, up: h > w, low: h > w && h < 430}); Object.assign(K.P, {w, h, t: new Uint8Array(w * h)}); K.draw({...K.start(full), ...o}, lang); return {w, h, t: K.P.t} }
fs.mkdirSync(here + '/look', {recursive: true})
const LIST = [...Object.keys(STATES).flatMap(s => ['phone', 'desktop'].map(z => [s, z])), ...['races-many', 'many', 'buy'].flatMap(s => ['lying', 'tablet'].map(z => [s, z])), ...['de', 'ru', 'ja'].flatMap(l => [['many', 'phone', l], ['dear', 'desktop', l], ['races-closed', 'phone', l]])]
for (const [state, size, lang] of LIST) { const p = shot(state, size, lang); png(`${here}/look/${state}-${size}${lang ? '-' + lang : ''}.png`, p.w, p.h, p.t, 1) }
for (const [name, state, size] of [['store-phone', 'buy', 'phone'], ['store-desktop', 'buy', 'desktop'], ['store-many-phone', 'many', 'phone'], ['store-many-desktop', 'many', 'desktop'], ['store-races-phone', 'races-many', 'phone'], ['store-races-desktop', 'races-many', 'desktop'], ['store-dear-phone', 'dear', 'phone'], ['store-tablet', 'many', 'tablet']]) { const p = shot(state, size); png(`${here}/../../../../docs/interface/${name}.png`, p.w, p.h, p.t, 3) }
console.log(LIST.length, 'pictures in look')
