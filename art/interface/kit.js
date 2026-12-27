// The parts, drawn into one small picture of eight tones. No canvas, no colours, no fractions: this is what the Rust code has to do.
(() => {
const TONES = "nsgw", S = {}, SETS = {};
for (const f of ["letters", "letters-big", "signs", "signs-big", "tiles", "title", "units"]) { SETS[f] = {}; for (const b of (globalThis.SPRITES[f] || "").replaceAll("\r", "").trim().split("\n\n")) { const [head, ...rows] = b.split("\n"), [name, w, h] = head.split(" "); if (name) SETS[f][name] = {w: +w, h: +h, rows}; } }
const OUT = {n: "s", s: "s", g: "g", w: "w", o: "s"}, DARK = {w: "s", s: "n", g: "n", n: "n", o: "n"}, OFF = {n: "s", s: "s", g: "g", w: "g", o: "s"};
/** Tones: 0 night, 1 shade, 2 glacier, 3 snow, 4 to 7 the sides. */
class Picture {
  constructor(w, h, tone = 2) { this.w = w; this.h = h; this.t = new Uint8Array(w*h).fill(tone); }
  set(x, y, tone) { if (x >= 0 && y >= 0 && x < this.w && y < this.h) this.t[y*this.w + x] = tone; }
  fill(x, y, w, h, tone) { for (let j = y; j < y + h; j++) for (let i = x; i < x + w; i++) this.set(i, j, tone); }
  frame(x, y, w, h, tone) { this.fill(x, y, w, 1, tone); this.fill(x, y + h - 1, w, 1, tone); this.fill(x, y, 1, h, tone); this.fill(x + w - 1, y, 1, h, tone); }
}
/** side: 1 to 4. ink: one tone for all pixels. map: other tones. down: repeats the last row until there. */
const draw = (p, s, x, y, {side = 1, ink = null, map = null, down = 0} = {}) => { const end = Math.max(s.h, down - y); for (let j = 0; j < end; j++) { const r = s.rows[Math.min(j, s.h - 1)]; for (let i = 0; i < s.w; i++) { let c = r[i]; if (c === ".") continue; if (map) c = map[c]; p.set(x + i, y + j, ink ?? (c === "o" ? 3 + side : TONES.indexOf(c))); } } };
const sign = (name, big) => SETS[big ? "signs-big" : "signs"][name], letter = (c, big) => SETS[big ? "letters-big" : "letters"][c === " " ? "space" : c];
const width = (str, big) => [...str].reduce((w, c) => w + letter(c, big).w + (big ? 2 : 1), big ? -2 : -1);
/** y: the top of the capitals. align: 0 left, .5 middle, 1 right. */
const text = (p, str, x, y, {big = false, tone = 0, align = 0} = {}) => { x -= Math.round(width(str, big)*align); for (const c of str) { const g = letter(c, big); draw(p, g, x, y - (big ? 4 : 2), {ink: tone}); x += g.w + (big ? 2 : 1); } };
/** Numbers and signs in one line. A part is a text, or {sign, big, gap}. */
const row = (p, parts, x, y, h, {big = false, tone = 0, align = 0, map = null, side = 1, paint = true} = {}) => {
  const gap = big ? 4 : 3, size = parts.map(q => typeof q === "string" ? width(q, big) : q.str ? width(q.str, q.big ?? big) : sign(q.sign, q.big).w), all = size.reduce((a, b) => a + b, 0) + parts.slice(1).reduce((a, q) => a + (q.gap ?? gap), 0); x -= Math.round(all*align); if (!paint) return all;
  parts.forEach((q, i) => { if (i) x += q.gap ?? gap; if (typeof q === "string") text(p, q, x, y + Math.floor((h - (big ? 18 : 9))/2), {big, tone}); else if (q.str) text(p, q.str, x, y + Math.floor((h - (q.big ?? big ? 18 : 9))/2), {big: q.big ?? big, tone: q.tone ?? tone}); else { const s = sign(q.sign, q.big); draw(p, s, x, y + Math.floor((h - s.h)/2), {side, map, ink: q.ink}); } x += size[i]; }); return all;
};
const PLATE = {rest: [3, 0, null], hover: [1, 3, null], pressed: [0, 3, 3], off: [2, 1, null]};
/** A control: [plate, sign, inner rim] of its state. */
const plate = (p, x, y, w, h, state = "rest") => { const [ground, , rim] = PLATE[state]; p.fill(x, y, w, h, ground); p.frame(x, y, w, h, 0); if (rim !== null) p.frame(x + 1, y + 1, w - 2, h - 2, rim); };
/** What stands on the front of a column: what it costs on ice, what it changes each turn on night. */
const tag = (p, mid, y, m, {price, change, state = "rest", side = 1, w = m.tagW}) => { const off = state === "off", x = mid - w/2; plate(p, x, y, w, m.tagH, state); row(p, price, mid, y, m.tagH, {big: m.big, tone: PLATE[state][1], align: .5, map: off ? OFF : null, side}); if (!change) return; const top = y + m.tagH; p.fill(x, top, w, m.changeH, 0); row(p, change, mid, top - 1, m.changeH, {tone: off ? 1 : 3, align: .5, map: off ? {n: "n", s: "n", g: "s", w: "s", o: "s"} : null}); };
/** What is chosen has two rings of night on its top. What waits for a tap has the thick ring of the planet, in the colour of the side. */
const rings = (p, x, front, tone = 0, at = [3, 5]) => { for (const k of at) for (let i = 0; i < 52; i++) { const d = Math.abs(i - 25.5); if (d > 26 - k) continue; const e = Math.floor((d - .5)/3), top = front - 34 + e + Math.round(k*.7), low = front - 1 - e - Math.round(k*.7); p.set(x + i, top, tone); p.set(x + i, low, tone); if (d > 25 - k) p.fill(x + i, top, 1, low - top, tone); } };
/** A line of sky around what stands on a column, so that it never melts into the planet behind it. */
const halo = (p, s, x, y) => s.rows.forEach((r, j) => { for (let i = 0; i < s.w; i++) if (r[i] !== ".") for (const [a, b] of [[0, -1], [-1, 0], [1, 0]]) if (i + a > 0 && i + a < s.w - 1) p.set(x + i + a, y + j + b, 2); });
/** A column, 52 px wide. lift: how high the front corner of its top stands above the lower edge. top: a sign on the ice. light: so many pixels of the light of `side` burn in its front, from below. */
const column = (p, x, lift, name, m, {top, topTone = 0, tags, dark = false, gone = false, chosen = false, ring = false, light = 0, side = 1} = {}) => {
  const s = SETS.tiles[name] || SETS.units[name], front = p.h - lift; halo(p, s, x, front - s.h + 2); draw(p, s, x, front - s.h + 2, {side, down: p.h});
  if (dark || gone) { draw(p, s, x, front - s.h + 2, {map: dark ? DARK : OUT, side}); const {rows} = SETS.tiles.plain, r = SETS.tiles["side-dark"].rows[0]; for (let i = 0; i < 52; i++) { let y = rows.length - 2; while (rows[y][i] !== "w") y--; p.fill(x + i, front - rows.length + 3 + y, 1, p.h, "ns".indexOf(dark ? r[i] : rows.at(-1)[i])); } }
  if (light) p.fill(x + 25, Math.max(front + 1, p.h - light), 2, light, 3 + side);
  if (chosen) rings(p, x, front); if (ring) rings(p, x, front, 3 + side, [3, 4, 5]); if (top) { const g = sign(top, true); draw(p, g, x + 26 - Math.ceil(g.w/2), front - 17 - Math.floor(g.h/2), {ink: topTone, side}); }
  if (tags) tag(p, x + 26, front + 3, m, {state: dark ? "off" : "rest", side, ...tags}); return {x, front};
};
/** A slim column, w wide and h high: one level. lit: whose light burns in it. dark: nobody has been there. */
const slim = (p, x, w, h, {dark = false, lit = 0, light = 1} = {}) => { const mid = w/2, y = p.h - h, rise = Math.floor((mid - .5)/3), deep = Math.max(3, Math.round(w*.3)); for (let i = 0; i < w; i++) { const d = Math.floor(Math.abs(i + .5 - mid)/3), low = 2*rise + deep - d; p.fill(x + i, y + d, 1, low - d, dark ? 1 : 3); p.fill(x + i, y + low, 1, h, dark ? 0 : i < mid ? 0 : 1); } if (dark) p.fill(x + w - 1, y + 2*rise + deep, 1, h, 1); if (lit) { const top = y + 2*rise + deep + 2, long = p.h - top, on = Math.round(long*light); p.fill(x + Math.floor(mid) - 1, p.h - on, 2, on, 3 + lit); } };
/** The sign of a side: so many cuts in every line and every stone. red 0, yellow 1, green 2, blue 3, as their turns follow. */
const cuts = side => side - 1;
/** The bar of land: a stone for every tile (or every 2, 3 ...). parts: [side, tiles] with the player first. turn: whose stones stand up. */
const land = (p, mid, y, wide, total, parts, {turn = 1, goal = 0, turns = 0, held = 0} = {}) => {
  const per = Math.ceil(total*3/(wide - 1)), n = Math.ceil(total/per), step = Math.floor((wide - 1)/n), w = n*step + 1, x = mid - Math.floor(w/2);
  const stone = (i, side, up) => { const h = up ? 13 : 9, a = x + i*step, b = y + 13 - h; p.frame(a, b, step + 1, h, 0); p.fill(a + 1, b + 1, step - 1, h - 2, side ? 3 + side : 3); if (!side) return; const c = cuts(side), one = (h - 2 - c)/(c + 1); for (let k = 1; k <= c; k++) p.fill(a + 1, b + 1 + Math.round(k*one) + k - 1, step - 1, 1, 0); };
  const count = parts.map(([, k]) => k ? Math.max(1, Math.floor(k/per)) : 0), [mine, ...others] = count, from = n - others.reduce((a, b) => a + b, 0); for (let i = mine; i < from; i++) stone(i, 0, false);
  const list = []; let at = from; others.forEach((k, j) => { for (let i = 0; i < k; i++) list.push([at++, parts[j + 1][0]]); }); for (let i = 0; i < mine; i++) list.push([i, parts[0][0]]); list.sort((a, b) => (a[1] === turn) - (b[1] === turn)).forEach(([i, side]) => stone(i, side, side === turn));
  if (goal) { const g = x + Math.ceil(Math.ceil(goal*total)/per)*step; draw(p, sign("goal"), g - 3, y + 13); for (let k = 0; k < turns; k++) draw(p, sign(k < held ? "turn-held" : "turn"), g + 7 + k*11, y + 14); } return {x, w};
};
/** The goal of income: a stone for each piece, lit by what comes in. */
const income = (p, mid, y, kind, want, have) => { const s = sign(kind), x = mid - Math.floor((want*19 + 1)/2); for (let i = 0; i < want; i++) { plate(p, x + i*19, y, 20, 17, i < have ? "rest" : "off"); draw(p, s, x + i*19 + 10 - Math.floor(s.w/2), y + 3, {map: i < have ? null : OFF}); } draw(p, sign("goal"), x + want*19 - 3, y + 17); };
Object.assign(globalThis, {Kit: {Picture, SETS, draw, sign, letter, width, text, row, plate, tag, column, slim, cuts, land, income, rings, DARK, OFF, OUT}});
})();
