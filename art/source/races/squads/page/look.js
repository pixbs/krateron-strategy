// look.js: makes ../look and ../figure.json. Start `python -I serve.py`, open the page, then in the console: s = document.createElement("script"); s.src = "look.js"; document.head.append(s); await guide()
(() => {
const Planet = globalThis.Planet, tiles = () => Planet.now().world.tiles;
const save = async (name, c) => fetch("../look/" + name + ".png", {method: "POST", body: await new Promise(r => c.toBlob(r, "image/png"))});
const sheet = (w, h) => { const c = document.createElement("canvas"), x = Object.assign(c, {width: w, height: h}).getContext("2d"); x.imageSmoothingEnabled = false; return x; };
function shot(rank, owner, turned = 0, {size = 76, k = 4, steps = 4, run = false, act = ""} = {}) {
  const e = Planet.current, g = e.gl, id = tiles().find(t => t.unit === 1 && t.owner === 2).id, l = Planet.lonlat(tiles()[id].c); Planet.show({lon: l[0], lat: l[1] - 4, zoom: 1}); Planet.play("idle"); const s = Planet.squads.get(id); for (const [i, q] of Planet.squads) { q.home(i); if (q !== s) q.then(["gone"], ["wait", 99]); }
  const a = turned*Math.PI/180, was = s.owner, {add, mul, cross, sub, dot} = Planet; s.rank = rank; s.owner = owner; s.phase = .3; s.ahead = add(mul(s.ahead, Math.cos(a)), mul(cross(s.at, s.ahead), Math.sin(a))); if (run) { const f = tiles()[id].nb.filter(k => tiles()[k].kind === "land"); s.then(["run", f.reduce((a, b) => tiles()[b].c[1] < tiles()[a].c[1] ? b : a)]); }
  if (act === "run") { const f = tiles()[id].nb.filter(k => tiles()[k].kind === "land"); s.then(["run", f.reduce((a, b) => tiles()[b].c[1] < tiles()[a].c[1] ? b : a)]); } else if (act) { if (act === "rise") { s.next = rank; } s.then([act]); } e.time = 100; for (let i = 0; i <= steps; i++) Planet.step(1/12); const px = e.scale().px*devicePixelRatio, c = Planet.camera(e.view, Math.ceil(g.canvas.width/px), Math.ceil(g.canvas.height/px), {at: [e.view.lon, e.view.lat]}, true, [0, 0]), w = sub(mul(s.at, Planet.R), c.eye.slice(0, 3)), d = -dot(c.toward, w), X = Math.round(c.focal*dot(c.right, w)/d + c.w/2), Y = Math.round(c.h/2 - c.focal*dot(c.up, w)/d - c.shift), x = sheet(size*k, size*k);
  x.drawImage(g.canvas, (X - size/2)*px, (Y - size*.66)*px, size*px, size*px, 0, 0, size*k, size*k); s.owner = was; return x.canvas;
}
const grid = (list, cols) => { const w = list[0].width, x = sheet((w + 8)*cols - 8, (w + 8)*Math.ceil(list.length/cols) - 8); x.fillStyle = "#0c0a1e"; x.fillRect(0, 0, x.canvas.width, x.canvas.height); list.forEach((c, i) => x.drawImage(c, (i % cols)*(w + 8), Math.floor(i/cols)*(w + 8))); return x.canvas; };
/** How much of the picture a squad takes, in art pixels, without its shadow: all of it, the dark part, its width and height; the mean of six directions. */
globalThis.weigh = (pitch = 62) => {
  Planet.pitch = pitch; Planet.unshadowed = true; const e = Planet.current, out = {}, bars = document.getElementById("bars");
  for (const n of Object.keys(Planet.OUTFITS)) for (const rank of [1, 2, 3]) { Planet.choose(n); const sum = [0, 0, 0, 0];
    for (let a = 0; a < 360; a += 60) { shot(rank, 1, a); const full = e.art(), s = [...Planet.squads.values()].find(q => q.rank === rank && q.act !== Planet.DO.gone); for (const q of Planet.squads.values()) q.stop().then(["gone"], ["wait", 99]); Planet.step(1/12); const bare = e.art(); let x0 = 1e9, x1 = 0, y0 = 1e9, y1 = 0;
      full.data.forEach((v, i) => { if (v === bare.data[i]) return; const x = i % full.w, y = Math.floor(i/full.w); sum[0]++; if ([0, 1, 8].includes(v & 15)) sum[1]++; x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); }); sum[2] += x1 - x0 + 1; sum[3] += y1 - y0 + 1; }
    out[n + " " + rank] = sum.map(v => Math.round(v/6)).join(" / "); }
  Planet.unshadowed = false; return out;
};
/** One squad at six moments, a quarter of a second apart; and one outfit in the colours of every planet. */
globalThis.film = async (names, pitch = 50) => { const bars = document.getElementById("bars"); bars.style.visibility = "hidden"; Planet.pitch = pitch; const rows = []; for (const [n, rank] of names) { Planet.choose(n); for (let i = 0; i < 6; i++) rows.push(shot(rank, 1, 0, {steps: 4 + i*3})); } await save("film", grid(rows, 6)); bars.style.visibility = ""; };
globalThis.dyed = async (file, names, pitch = 50) => { const bars = document.getElementById("bars"); bars.style.visibility = "hidden"; Planet.pitch = pitch; const rows = []; for (const n of names) { Planet.choose(n[0]); for (const h of Object.keys(Planet.HOMES)) { Planet.dye(h); rows.push(shot(n[1], n[2] || 1)); } } await save(file, grid(rows, 6)); bars.style.visibility = ""; };
const RACES = ["shell", "saucer", "keep", "sand", "tether"], hush = async f => { const bars = document.getElementById("bars"); bars.style.visibility = "hidden"; await f(); bars.style.visibility = ""; };
/** All that the README beside this page shows, on the camera of a match: ranks.png, back.png, homes.png, moves.png; and figure.json, every face of every race. */
globalThis.guide = async () => { await hush(async () => {
  Planet.pitch = 62; Planet.dye("ice"); for (const [file, turned] of [["ranks", 0], ["back", 180]]) await save(file, grid(RACES.flatMap(n => { Planet.choose(n); return [1, 2, 3].map(r => shot(r, 1, turned)); }), 3));
  await dyed("homes", RACES.map(n => [n, 3]), 62); Planet.dye("ice"); const T = () => tiles(), rows = [];
  for (const n of RACES) { Planet.choose(n); for (const [what, dt] of [["run", 3], ["strike", 6], ["arrive", 8], ["rise", 5], ["rest", 12], ["fall", 10]]) rows.push(shot(3, 1, 0, {steps: dt, act: what})); } await save("moves", grid(rows, 6)); });
  const out = {}, table = {}; for (const n of RACES) { Planet.choose(n); const faces = Planet.figure.polygons; out[Planet.OUTFITS[n].race] = faces; table[Planet.OUTFITS[n].race] = [1, 2, 3].map(r => { const f = faces.filter(q => q.ranks.includes(r)), all = f.flatMap(q => q.points); return {faces: f.length, high: +Math.max(...all.map(q => q[2])).toFixed(1), reach: +Math.max(...all.map(q => Math.hypot(q[0], q[1]))).toFixed(1)}; }); }
  await fetch("../figure.json", {method: "POST", body: JSON.stringify(out)}); return table; };
/** The three ranks from the front, then from behind and the side, into outfits-<pitch>.png. */
globalThis.looks = async (pitch = 50, names = RACES) => {
  const bars = document.getElementById("bars"); bars.style.visibility = "hidden"; Planet.pitch = pitch; const rows = [];
  for (const n of names) { Planet.choose(n); rows.push(shot(1, 1), shot(2, 1), shot(3, 1), shot(1, 4, 180), shot(2, 4, 180), shot(3, 4, 120)); }
  await save("outfits-" + pitch, grid(rows, 6)); bars.style.visibility = ""; return Planet.current.gl.getError();
};
})();
