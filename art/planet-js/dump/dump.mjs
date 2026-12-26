// Takes scenes from the original for the tests of crates/planet:
//   node art/planet-js/dump/dump.mjs crates/planet/tests/scenes [names...]
// n.state holds what stands on the tiles of a planet, n.mesh its tiles, borders, materials and meshes, n-name.view a view of it and its picture.
// Without units: they are drawings, not meshes. Needs Node 22 and Edge or Chrome. Draws a copy of the original that lets us look inside, in the folder planet here.
import fs from "node:fs"; import path from "node:path"; import {fileURLToPath} from "node:url";
const here = path.dirname(fileURLToPath(import.meta.url)), copy = path.join(here, "planet");
fs.mkdirSync(copy, {recursive: true}); for (const f of fs.readdirSync(path.join(here, ".."))) if (/\.(js|json|html)$/.test(f)) fs.copyFileSync(path.join(here, "..", f), path.join(copy, f));
const f = path.join(copy, "engine.js"); let s = fs.readFileSync(f, "utf8").replaceAll("\r\n", "\n");
const put = (a, b) => { if (!s.includes(a)) throw Error("gone: " + a); s = s.replace(a, () => b); };
put('matchMedia("(pointer: coarse)").matches ? 2048 : 4096', '+new URLSearchParams(location.search).get("shadow") || 4096');
put("let last; const look = () =>", "let last; engine.fresh = () => { last = undefined; }; engine.inside = () => ({look1, isNear, wave, small, edges: engine.edges}); const look = () =>");
put("if (!fixed) last = c;", "if (!fixed) last = c; engine.seen = c;");
put("engine.counts.edges = edges.length;", "engine.counts.edges = edges.length; engine.edges = edges;");
put("const gone = wave", "const gone = engine.gone = wave");
fs.writeFileSync(f, s); const {open} = await import("./page.mjs");
const [,, out, ...only] = process.argv, shadow = "4096"; fs.mkdirSync(out, {recursive: true});
const PHONE = [260, 563], DESK = [480, 300], S = {2: [6, 27], 3: [2, 24], 4: [6, 20], 6: null};
const SCENES = [[2, "whole", DESK, {zoom: 0}], [2, "close", PHONE, {zoom: 1}], [3, "whole", PHONE, {zoom: 0}], [3, "close", DESK, {zoom: 1}, {glow: false}], [4, "whole", DESK, {zoom: 0}], [4, "close", PHONE, {zoom: 1}], [6, "whole", PHONE, {zoom: 0}], [6, "close", DESK, {zoom: 1}], [6, "wide", DESK, {zoom: 0}], [6, "change", PHONE, {zoom: .5}, {from: 0, step: .3}]];
const inside = fs.readFileSync(path.join(here, "inpage.js"), "utf8");
for (const n of [2, 3, 4, 6]) { const mine = SCENES.filter(s => s[0] === n && (!only.length || only.includes(n + "-" + s[1]))); if (!mine.length) continue;
  const b = await open(600, 600, `?demo=${n}&shadow=${shadow}`); try { await b.evaluate(inside); const start = await b.evaluate("Planet.now().world.start"); console.log(n, start);
  const WORDS = {none: "empty", base: "base", field: "panels", town: "drill", forest: "spires"}, tiles = await b.evaluate("(() => { const {state, world} = Planet.now(); return state.tiles.map((t, i) => ({...t, gates: world.tiles[i].gates.map(k => world.tiles[i].nb[k])})); })()");
  fs.writeFileSync(`${out}/${n}.state`, "# One line for each tile, by id: sea, or cover, side (0 nobody, 1 red, 2 yellow, 3 green, 4 blue), rank of the unit (0 none),\n# then the neighbours to which a wire leaves, in the order of the original.\n" + tiles.map(t => t.land ? [WORDS[t.cover], t.owner, t.unit, ...t.gates].join(" ") : "sea").join("\n") + "\n");
  fs.writeFileSync(`${out}/${n}.mesh`, Buffer.from(await b.evaluate("Planet.dumpMesh()"), "base64"));
  for (const [, name, [w, h], view, more = {}] of mine) { const v = {...start, ...view}; fs.writeFileSync(`${out}/${n}-${name}.view`, Buffer.from(await b.evaluate(`Planet.dumpView(${JSON.stringify({w, h, view: v, ...more})})`), "base64")); }
  if (b.errors.length) console.log(b.errors.slice(0, 3)); } finally { await b.close(); } }
