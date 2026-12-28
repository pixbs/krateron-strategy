// The picture: tones on one grid of pixels, and what draws into it. Eight tones, no blends.
const N = 0, S = 1, ICE = 2, W = 3, RED = 4, BLUE = 7
const PAL = [[12, 10, 30], [54, 58, 130], [95, 152, 168], [239, 249, 247], [255, 59, 59], [255, 194, 46], [53, 207, 110], [31, 125, 255]]
const RGBA = new Uint32Array(PAL.map(([r, g, b]) => (255 << 24 | b << 16 | g << 8 | r) >>> 0))
const P = {w: 0, h: 0, t: new Uint8Array(0)}
const px = (x, y, c) => { x |= 0; y |= 0; if (x >= 0 && y >= 0 && x < P.w && y < P.h) P.t[y * P.w + x] = c }
const rect = (x, y, w, h, c) => { x = Math.round(x); y = Math.round(y); w = Math.round(w); h = Math.round(h); const a = Math.max(0, x), b = Math.min(P.w, x + w); if (b > a) for (let r = Math.max(0, y); r < Math.min(P.h, y + h); r++) P.t.fill(c, r * P.w + a, r * P.w + b) }
const frame = (x, y, w, h, c) => { rect(x, y, w, 1, c); rect(x, y + h - 1, w, 1, c); rect(x, y, 1, h, c); rect(x + w - 1, y, 1, h, c) }
/** A plate whose corners are cut by so many pixels. */
const cut = (x, y, w, h, c, n = 2, edge = null) => {
  x = Math.round(x); y = Math.round(y); w = Math.round(w); h = Math.round(h)
  for (let r = 0; r < h; r++) { const d = Math.max(0, n - r, n - (h - 1 - r)); if (c !== null) rect(x + d, y + r, w - 2 * d, 1, c); if (edge !== null) { if (r === 0 || r === h - 1) rect(x + d, y + r, w - 2 * d, 1, edge); else { px(x + d, y + r, edge); px(x + w - 1 - d, y + r, edge) } } }
}
/** on, off: a dotted line, moved on by `run`. */
const line = (x0, y0, x1, y1, c, on = 1, off = 0, run = 0) => {
  x0 = Math.round(x0); y0 = Math.round(y0); x1 = Math.round(x1); y1 = Math.round(y1)
  const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0)) || 1, all = on + off
  for (let i = 0; i <= n; i++) if ((((i - (run | 0)) % all) + all) % all < on) px(Math.round(x0 + (x1 - x0) * i / n), Math.round(y0 + (y1 - y0) * i / n), c)
}
const disc = (cx, cy, r, c) => { cx = Math.round(cx); cy = Math.round(cy); for (let y = -Math.ceil(r); y <= r; y++) { const w = Math.floor(Math.sqrt(Math.max(0, r * r + r * .8 - y * y))); if (y * y <= r * r + r * .8) rect(cx - w, cy + y, 2 * w + 1, 1, c) } }
/** Every pixel between two radii goes through `tone(angle, radius)`: angle in turns, 0 at the top, clockwise. */
const band = (cx, cy, r0, r1, tone) => {
  cx = Math.round(cx); cy = Math.round(cy)
  const a0 = r0 * r0, a1 = r1 * r1
  for (let y = Math.max(-Math.ceil(r1), -cy); y <= r1 && cy + y < P.h; y++) {
    if (y * y > a1) continue
    const out = Math.floor(Math.sqrt(a1 - y * y)), inn = y * y < a0 ? Math.ceil(Math.sqrt(a0 - y * y)) : 0
    const put = x => { const X = cx + x; if (X < 0 || X >= P.w) return; let a = Math.atan2(x, -y) / (2 * Math.PI); if (a < 0) a++; const c = typeof tone === 'function' ? tone(a, Math.sqrt(x * x + y * y)) : tone; if (c !== null) P.t[(cy + y) * P.w + X] = c }
    for (let x = inn; x <= out; x++) { put(x); if (x) put(-x) }
  }
}
/** One pixel wide. */
const circle = (cx, cy, r, c) => { r = Math.round(r); cx = Math.round(cx); cy = Math.round(cy); const f = typeof c === 'function' ? c : null, put = (x, y) => { if (f) { const X = cx + x, Y = cy + y; if (X < 0 || Y < 0 || X >= P.w || Y >= P.h) return; let a = Math.atan2(x, -y) / (2 * Math.PI); if (a < 0) a++; const t = f(a); if (t !== null) px(X, Y, t) } else px(cx + x, cy + y, c) }; let x = r, y = 0, e = 1 - r; while (x >= y) { for (const [a, b] of [[x, y], [y, x]]) { put(a, b); put(-a, b); put(a, -b); put(-a, -b) } y++; if (e < 0) e += 2 * y + 1; else { x--; e += 2 * (y - x) + 1 } } }
// ---------------------------------------------------------------- sprites
const read = text => { const out = {}, L = text.split(/\r?\n/); for (let i = 0; i < L.length;) { const [name, w, h] = L[i].split(' '); if (!h) { i++; continue } out[name] = {w: +w, h: +h, rows: L.slice(i + 1, i + 1 + +h)}; i += +h + 2 } return out }
const SHEET = Object.fromEntries(Object.entries(SPRITES).map(([k, v]) => [k, read(v)]))
const small = SHEET.signs, large = SHEET['signs-big']
const CODE = {n: N, s: S, g: ICE, w: W}
/** Twice as large, with round stairs. */
const twice = s => { const at = (x, y) => (s.rows[y] || '')[x] || '.', rows = []; for (let y = 0; y < s.h; y++) { let a = '', b = ''; for (let x = 0; x < s.w; x++) { const c = at(x, y), u = at(x, y - 1), d = at(x, y + 1), l = at(x - 1, y), r = at(x + 1, y); a += (l === u && l !== d && u !== r ? u : c) + (u === r && u !== l && r !== d ? r : c); b += (d === l && d !== r && l !== u ? l : c) + (r === d && r !== u && d !== l ? d : c) } rows.push(a, b) } return {w: s.w * 2, h: s.h * 2, rows} }
/** ink: one tone for all that is there. look: other tones by letter. */
const sprite = (s, x, y, {ink = null, look = null, side = RED} = {}) => { if (!s) return; x = Math.round(x); y = Math.round(y); for (let r = 0; r < s.h; r++) for (let i = 0; i < s.w; i++) { const k = s.rows[r][i]; if (k !== '.') px(x + i, y + r, ink ?? look?.[k] ?? CODE[k] ?? side) } }
const icon = (name, big) => (big ? large : small)[name]
/** With its middle at x, y. */
const mark = (name, x, y, big, o) => { const s = icon(name, big); if (s) sprite(s, x - s.w / 2, y - s.h / 2, o) }
// ---------------------------------------------------------------- words
const glyph = (c, big) => { const L = SHEET[big ? 'letters-big' : 'letters']; return L[c === ' ' ? 'space' : c] || L['?'] }
const wide = (s, big) => { let w = 0; for (const c of String(s)) w += glyph(c, big).w + (big ? 2 : 1); return w - (big ? 2 : 1) }
/** y: the upper edge of the capitals, which are 9 or 18 high. align: 0 left, .5 middle, 1 right. */
const say = (s, x, y, c = N, big = false, align = 0) => { s = String(s); x = Math.round(x - wide(s, big) * align); y = Math.round(y) - (big ? 4 : 2); for (const k of s) { const g = glyph(k, big); sprite(g, x, y, {ink: c}); x += g.w + (big ? 2 : 1) } return x }
/** Straight on the planet or the sky: a line of sky around the letters keeps them readable over anything. */
const sayOn = (s, x, y, c = N) => { for (const [u, v] of [[-1, 0], [1, 0], [0, -1], [0, 1]]) say(s, x + u, y + v, ICE); return say(s, x, y, c) }
const rows = (s, room) => { const out = []; for (const part of String(s).split('|')) { let row = ''; for (const word of part.split(' ')) { const next = row ? row + ' ' + word : word; if (row && wide(next) > room) { out.push(row); row = word } else row = next } out.push(row) } return out }
const words = (s, x, y, room, c = N, align = 0, most = 9) => { const all = rows(s, room).slice(0, most); all.forEach((r, i) => say(r, x, y + i * 14, c, false, align)); return y + all.length * 14 }
/** What a thing changes each turn, with the same two signs as the store. Gives its end. */
const effect = (x, y, o, c = N) => { for (const [v, k] of [[o.dore, 'ore'], [o.denergy, 'energy']]) if (v) { x = say((v > 0 ? '+' : '') + v, x, y, c) + 1; const s = small[k]; sprite(s, x, y + 4 - s.h / 2); x += s.w + 4 } return x }
// ---------------------------------------------------------------- time
const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v)), lerp = (a, b, t) => a + (b - a) * t
const out3 = t => 1 - (1 - clamp(t)) ** 3, soft = t => { t = clamp(t); return t * t * (3 - 2 * t) }
/** Overshoots once, for what a finger let go. */
const spring = t => { t = clamp(t); return 1 - Math.cos(t * Math.PI * 1.5) * (1 - t) ** 2 }
const hop = (t, n = 0) => { const k = Math.floor(t * 12 + n * 5) % 12; return [1, 2, 2, 1][k] || 0 }
