// node sprites.mjs: makes the files that follow from others: letters-big, signs-big, tiles and title in crates/kit/sprites. letters.txt and signs.txt are drawn by hand, units.txt follows the striders of art/planet-js.
import fs from "node:fs"; import path from "node:path"; import zlib from "node:zlib"; import {fileURLToPath} from "node:url";
const ART = path.resolve(path.dirname(fileURLToPath(import.meta.url)), ".."), OUT = path.resolve(ART, "../crates/kit/sprites"), RANK = ".wgsno";
export const parse = text => text.replaceAll("\r", "").trim().split("\n\n").map(b => { const [head, ...rows] = b.split("\n"), [name, w, h] = head.split(" "); if (rows.length !== +h || rows.some(r => r.length !== +w)) throw Error("size of " + name); return {name, rows}; });
export const print = list => list.map(({name, rows}) => `${name} ${rows[0].length} ${rows.length}\n${rows.join("\n")}\n`).join("\n");
const read = f => parse(fs.readFileSync(path.join(OUT, f), "utf8")), write = (f, list) => { fs.writeFileSync(path.join(OUT, f), print(list)); console.log(f, list.length); };
/** Twice as large. A stair of two becomes a stair of one, a square corner stays square. */
const twice = rows => { const at = (x, y) => rows[y]?.[x] ?? "."; return rows.flatMap((r, y) => [-1, 1].map(dy => [...r].map((c, x) => [-1, 1].map(dx => { const v = at(x, y + dy), h = at(x + dx, y); return v === h && RANK.indexOf(v) < RANK.indexOf(c) && (at(x - dx, y + dy) === c || at(x + dx, y - dy) === c) ? v : c; }).join("")).join(""))); };

/** The approved picture of a tile, 80 x 80 px, the sky left out. */
const picture = f => {
  const b = fs.readFileSync(path.join(ART, "sets/13-basalt-organ/tiles", f + ".png")); let p = 8, w, h, z = []; while (p < b.length) { const n = b.readUInt32BE(p), t = b.toString("latin1", p + 4, p + 8), d = b.subarray(p + 8, p + 8 + n); if (t === "IHDR") { w = d.readUInt32BE(0); h = d.readUInt32BE(4); } if (t === "IDAT") z.push(d); p += n + 12; }
  const r = zlib.inflateSync(Buffer.concat(z)), S = w*3, o = Buffer.alloc(h*S); for (let y = 0; y < h; y++) for (let i = 0; i < S; i++) { const k = r[y*(S + 1)], a = i > 2 ? o[y*S + i - 3] : 0, u = y ? o[(y - 1)*S + i] : 0, c = y && i > 2 ? o[(y - 1)*S + i - 3] : 0, q = a + u - c, pa = Math.abs(q - a), pb = Math.abs(q - u), pc = Math.abs(q - c); o[y*S + i] = r[y*(S + 1) + 1 + i] + [0, a, u, (a + u) >> 1, pa <= pb && pa <= pc ? a : pb <= pc ? u : c][k]; }
  const TONE = {"0c0a1e": "n", "363a82": "s", "5f98a8": "g", "eff9f7": "w", "ff3b3b": "o"}, k = w/80, a = Array.from({length: 80}, (_, y) => Array.from({length: 80}, (_, x) => { const i = (Math.floor((y + .5)*k)*w + Math.floor((x + .5)*k))*3; return TONE[o.subarray(i, i + 3).toString("hex")]; }));
  const go = []; for (let i = 0; i < 80; i++) go.push([i, 0], [i, 79], [0, i], [79, i]); while (go.length) { const [x, y] = go.pop(); if (a[y]?.[x] !== "g") continue; a[y][x] = "."; go.push([x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]); } return a;
};
/** 52 px wide. The front corner of the top lies in the row before the last; the last row is the side and goes on downwards for ever. */
const tile = (name, f, plain) => {
  const a = picture(f), cut = a.slice(0, 67).map((r, y) => r.slice(14, 66).map((c, x) => { const d = Math.abs(x - 25.5); return plain && y < 32 + (d - .5)/3 ? "." : plain && c !== "." && y <= 57 + (26 - d)/3 ? "w" : c; }).join(""));
  const side = Array.from({length: 52}, (_, x) => { let y = 79; while (a[y][x + 14] === ".") y--; return a[Math.min(y, 70)][x + 14]; }).join(""), first = cut.findIndex(r => /[^.]/.test(r)); return {name, rows: [...cut.slice(first), side]};
};
/** A letter of the name: a slab of snow, 24 x 36 px, 3 thick, and its feet are pipes that go on downwards. */
const pillar = ({name, rows}) => {
  const face = twice(twice(rows.slice(2, 11).map(r => r.replaceAll("n", "w")))), W = face[0].length, out = Array.from({length: 40}, (_, y) => [...(face[y] || ".".repeat(W))]), pipe = r => [...r].map((c, x) => { if (c === ".") return c; let a = x; while (r[a - 1] && r[a - 1] !== ".") a--; return (x - a) % 8 < 4 ? "n" : "s"; });
  for (let y = 0; y < 36; y++) { const under = pipe(face[y]); for (let x = 0; x < W; x++) if (face[y][x] !== "." && (y === 35 || face[y + 1][x] === ".")) for (let k = 1; k <= (y === 35 ? 4 : 3); k++) if (y === 35 || !face[y + k] || face[y + k][x] === ".") out[y + k][x] = under[x]; }
  return {name, rows: out.map(r => r.join(""))};
};
/** The striders of art/planet-js, each on a plain tile. */
export const units = () => {
  const plain = read("tiles.txt").find(t => t.name === "plain").rows, kit = JSON.parse(fs.readFileSync(path.join(ART, "planet-js/units-b-striders.json"), "utf8"));
  write("units.txt", kit.near.map((u, i) => { const {x, y, rows} = u.ready[0], middle = plain.length - 2 - 17, over = Math.max(0, y - middle), all = [...Array(over).fill(".".repeat(52)), ...plain].map(r => [...r]); rows.forEach((r, j) => [...r].forEach((c, k) => { if (c !== ".") all[middle + over - y + j][26 + x + k] = {"~": "n", b: "s", g: "g", "#": "w", o: "o"}[c]; })); return {name: "unit-" + (i + 1), rows: all.map(r => r.join(""))}; }));
};
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const letters = read("letters.txt"); write("letters-big.txt", letters.map(l => ({...l, rows: twice(l.rows)}))); write("signs-big.txt", read("signs.txt").map(s => ({...s, rows: twice(s.rows)})));
  write("tiles.txt", [tile("plain", "land-0", true), tile("land", "land-0"), tile("base", "capital-0"), tile("panels", "field-0"), tile("drill", "town-0"), tile("spires", "forest-0"), {name: "side-dark", rows: [tile("plain", "land-0", true).rows.at(-1).replace(/n(?=s)/g, "S").replaceAll("s", "n").replaceAll("S", "s")]}]);
  write("title.txt", [..."KRATEON"].map(c => pillar(letters.find(l => l.name === c)))); units();
}
