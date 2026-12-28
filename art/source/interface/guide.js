// The ring who guides. Its picture is that of art/source/characters, unchanged; here only the voice moves: the white wave.
// For each: its name, where its wave stands (from, to, middle, half its height, upright), and how high it speaks.
const GUIDE = {ring: ['Ring', 28, 72, 45, 20, false, 1]}
const FW = 104, FH = 128, TONE = {0: N, 2: S, 4: ICE, 7: W}
const body = {}
for (const [name, [, from, to, mid, half, upright]] of Object.entries(GUIDE)) {
  const raw = atob(GUIDES[name]), t = Array.from(raw, c => c.charCodeAt(0)), at = (a, b) => upright ? a * FW + b : b * FW + a, wave = []
  for (let a = from; a < to; a++) { if (t[at(a, mid)] !== 7) continue; let u = 0, d = 0; while (u < half && t[at(a, mid - u - 1)] === 7) u++; while (d < half && t[at(a, mid + d + 1)] === 7) d++; wave.push([a, u, d]) }
  // what lies behind the wave: the tone most of it ends at
  const ends = wave.flatMap(([a, u, d]) => [t[at(a, mid - u - 1)], t[at(a, mid + d + 1)]]).filter(v => v !== 7), most = [...new Set(ends)].sort((a, b) => ends.filter(v => v === b).length - ends.filter(v => v === a).length)[0]
  for (const [a, u, d] of wave) { const end = t[at(a, mid - u - 1)], ground = end === 7 ? most : end; for (let k = -u; k <= d; k++) t[at(a, mid + k)] = ground }
  const edge = []; for (let y = 0; y < FH; y++) for (let x = 0; x < FW; x++) if (t[y * FW + x] === 255 && [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([u, v]) => x + u >= 0 && x + u < FW && y + v >= 0 && y + v < FH && t[(y + v) * FW + x + u] !== 255)) edge.push([x, y])
  body[name] = {t, wave, mid, upright, edge}
}
/** Who listens stands in the shade. */
const SHADED = {0: N, 2: N, 4: S, 7: S}
/** Stands with the left upper corner at x, y, looks to the right, or to the left if `flip`. `loud`: this one speaks. A line of sky keeps it off the planet. */
const guide = (name, x, y, loud, {flip = false, dim = false} = {}) => {
  const {t, wave, mid, upright, edge} = body[name], put = (u, v, c) => px(x + (flip ? FW - 1 - u : u), y + v, c), tone = dim ? SHADED : TONE
  for (const [u, v] of edge) put(u, v, ICE); for (let i = 0; i < t.length; i++) if (t[i] !== 255) put(i % FW, i / FW | 0, tone[t[i]] ?? S)
  const s = Math.floor(G.t * 14), c = dim ? ICE : W; for (const [a, u, d] of wave) { const f = loud ? .25 + .75 * Math.abs(Math.sin(s * 1.7 + a * .9) * Math.sin(s * .61 + a * .23)) : .12, p = Math.round(u * f), q = Math.round(d * f); for (let k = -p; k <= q; k++) upright ? put(mid + k, a, c) : put(a, mid + k, c) }
}
