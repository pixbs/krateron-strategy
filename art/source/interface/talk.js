// The talk: a white sheet from edge to edge with large letters, above it who speaks, close up.
// The figures are carved at this size from the solids of the game, source/large. One pixel of them is one pixel of the planet.
/** What one sees through a figure is sky, never the planet: gaps inside of it get the tone of the sky, and a line of sky runs around it. 254: that line. */
const solid = (t, w, h) => {
  const o = t.slice(), out = new Uint8Array(w * h), todo = []; const add = i => { if (!out[i] && t[i] === 255) { out[i] = 1; todo.push(i) } }
  for (let x = 0; x < w; x++) add(x); for (let y = 0; y < h; y++) { add(y * w); add(y * w + w - 1) }
  while (todo.length) { const i = todo.pop(), x = i % w; if (x) add(i - 1); if (x < w - 1) add(i + 1); if (i >= w) add(i - w); if (i < w * h - w) add(i + w) }
  for (let i = 0; i < o.length; i++) if (t[i] === 255) { if (!out[i]) o[i] = ICE; else { const x = i % w; for (const [u, v] of [[1, 0], [-1, 0], [0, 1], [0, -1], [2, 0], [-2, 0], [0, 2], [0, -2], [1, 1], [-1, 1], [1, -1], [-1, -1]]) { const k = i + u + v * w; if (x + u >= 0 && x + u < w && k >= 0 && k < o.length && t[k] !== 255) { o[i] = 254; break } } } }
  return o
}
const whole = new Map()
/** Its upper left corner at x, y. Rows from low on are hidden, for it stands behind the sheet. */
const actor = (who, x, y, low, {mood = 0, text = '', since = -1} = {}, flip = false) => {
  const t = face(who, mood, text, since); let q = whole.get(who); if (!q || q.from !== t) { q = {from: t, t: solid(t, FW, FH)}; whole.set(who, q) }
  x = Math.round(x); y = Math.round(y); for (let v = 0; v < FH && y + v < low; v++) for (let u = 0; u < FW; u++) { const c = q.t[v * FW + u]; if (c !== 255) px(x + (flip ? FW - 1 - u : u), y + v, c === 254 ? ICE : c) }
}
/** Rows of large letters. */
const bigRows = (s, room) => { const out = []; for (const word of s.split(' ')) { const next = out.length ? out[out.length - 1] + ' ' + word : word; if (out.length && wide(next, true) <= room) out[out.length - 1] = next; else out.push(word) } return out }
/** Letters come one after the other, in place. */
const typed = (lines, n, x, y, step, c, big) => { let left = n; lines.forEach((l, i) => { if (left > 0) say(l.slice(0, left), x, y + i * step, c, big); left -= l.length + 1 }) }
const sheet = ({up, side, who, say1, n, line, come}) => {
  const room = up ? L.w - 32 : L.w - 150, large = bigRows(line, room), low = !up && large.length > 3, lines = low ? rows(line, room) : large, step = low ? 14 : 23, h = up ? 118 + Math.max(3, lines.length) * step + 34 : 107, y = L.h - h
  actor(who, (side ? L.w - FW + (up ? 10 : 0) : up ? -10 : 0) + (side ? 1 : -1) * come * 1.6, up ? y - 226 : 30, y, say1, side === 1)
  rect(0, y, L.w, h, W); rect(0, y, L.w, 1, N); say(WHO[who][0], 16, y + 14, S); typed(lines, n, 16, y + (up ? 34 : 32), step, N, !low)
}
