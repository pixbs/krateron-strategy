// look.js: makes the pictures of ../look and ../figure.json. Start `python -I serve.py`, open the page, then in the console: s = document.createElement("script"); s.src = "look.js"; document.head.append(s); await looks()
(() => {
const Planet = globalThis.Planet, P = 1/12, tiles = () => Planet.now().world.tiles;
const post = (name, body) => fetch("../" + name, {method: "POST", body}), save = async (name, c) => post("look/" + name + ".png", await new Promise(r => c.toBlob(r, "image/png")));
const sheet = (w, h) => { const c = document.createElement("canvas"), x = Object.assign(c, {width: w, height: h}).getContext("2d"); x.imageSmoothingEnabled = false; return x; };
/** One squad alone on an open tile while it does something: a picture at each of the times. o: rank, owner, turned (degrees), does (squad => ...), size (art pixels), k (enlarged), down (art pixels). */
function film(times, {rank = 2, owner = 1, turned = 0, does = () => {}, size = 72, k = 4, down = 0} = {}) {
  const e = Planet.current, g = e.gl, id = tiles().find(t => t.unit === 1 && t.owner === 2).id, l = Planet.lonlat(tiles()[id].c); Planet.show({lon: l[0], lat: l[1] - (Planet.pitch ? 6 : 14), zoom: 1}); Planet.play("idle");
  const s = Planet.squads.get(id); for (const [i, q] of Planet.squads) { q.home(i); if (q !== s) q.then(["gone"], ["wait", 99]); } const a = turned*Math.PI/180, was = s.owner, {add, mul, cross, sub, dot} = Planet;
  s.rank = rank; s.owner = owner; s.phase = .3; s.ahead = add(mul(s.ahead, Math.cos(a)), mul(cross(s.at, s.ahead), Math.sin(a))); does(s); let now = 0; e.time = 100; const out = [], px = e.scale().px*devicePixelRatio;
  const c = Planet.camera(e.view, Math.ceil(g.canvas.width/px), Math.ceil(g.canvas.height/px), {at: [e.view.lon, e.view.lat]}, true, [0, 0]);
  for (const t of times) { while (now < t - 1e-6) { Planet.step(P); now += P; } const w = sub(mul(s.at, Planet.R), c.eye.slice(0, 3)), d = -dot(c.toward, w), X = Math.round(c.focal*dot(c.right, w)/d + c.w/2), Y = Math.round(c.h/2 - c.focal*dot(c.up, w)/d - c.shift) + down, x = sheet(size*k, size*k); x.drawImage(g.canvas, (X - size/2)*px, (Y - size*.68)*px, size*px, size*px, 0, 0, size*k, size*k); out.push(x.canvas); }
  s.owner = was; return out;
}
const grid = (list, cols) => { const w = list[0].width, x = sheet((w + 8)*cols - 8, (w + 8)*Math.ceil(list.length/cols) - 8); x.fillStyle = "#0c0a1e"; x.fillRect(0, 0, x.canvas.width, x.canvas.height); list.forEach((c, i) => x.drawImage(c, (i % cols)*(w + 8), Math.floor(i/cols)*(w + 8))); return x.canvas; };
Planet.looking = {film, grid, save};
const down = document.getElementById("bars");
/** name -> [what the squad does, rank, seconds of the pictures] */
globalThis.STRIPS = {
  idle: [() => {}, 2, [.5, 1.5, 5.6, 6.1, 6.4, 6.8, 7.2, 7.6]], run: [s => s.then(["run", s.south]), 2, [1/12, 2/12, 3/12, 4/12, 5/12, 6/12, 7/12, 9/12]], strike: [s => s.then(["strike"]), 2, [.09, .26, .34, .42, .51, .67, .84, 1.09]],
  "rank-up": [s => { s.next = 2; s.then(["rise"]); }, 1, [.09, .26, .34, .42, .51, .59, .76, 1.01]], bought: [s => s.then(["arrive"]), 1, [.09, .26, .42, .51, .59, .76, .92, 1.34]], lost: [s => s.then(["fall"], ["gone"]), 3, [.17, .42, .59, .76, .92, 1.26, 1.92, 2.34]], done: [s => s.then(["rest"], ["wait", 1.4], ["wake"]), 3, [.09, .26, .42, .59, 1.2, 1.51, 1.67, 1.92]],
};
globalThis.looks = async () => {
  down.style.visibility = "hidden"; const south = () => { const s = [...Planet.squads.values()].find(s => tiles()[s.tile]?.unit === 1 && s.owner === 2) || null; return s; };
  await save("ranks", grid([1, 2, 3, 4].flatMap(owner => [1, 2, 3].map(rank => film([.2], {rank, owner})[0])), 6)); await save("sides", grid([1, 2, 3].flatMap(rank => [0, 60, 120, 180, 240, 300].map(turned => film([.2], {rank, turned})[0])), 6));
  for (const [name, [does, rank, times]] of Object.entries(STRIPS)) await save(name, grid(film(times, {rank, does: s => { const t = tiles()[s.tile], free = t.nb.filter(k => tiles()[k].kind === "land"); s.south = free.reduce((a, b) => tiles()[b].c[1] < tiles()[a].c[1] ? b : a); does(s); }}), 8));
  Planet.pitch = 62; await save("steep", grid([1, 2, 3].flatMap(rank => [film([.2], {rank})[0], film([.2], {rank, turned: 180})[0]]), 6)); Planet.pitch = undefined;
  Planet.play("idle"); Planet.setMarks({}); for (const [name, view, pitch] of [["planet-near", {lon: 10, lat: -10, zoom: 1}, 62], ["planet-far", {lon: 10, lat: -2, zoom: 0}]]) { Planet.pitch = pitch; Planet.show(view); const g = Planet.current.gl.canvas, x = sheet(g.width, g.height); x.drawImage(g, 0, 0); await save(name, x.canvas); } Planet.pitch = undefined;
  Planet.figure(); await post("figure.json", JSON.stringify({about: "The figure of a squad, all three ranks. points: pixels of the main picture forward, to his left, up; a pixel is .375 units on the ground and .4593 in height. Counter-clockwise from outside.", places: Planet.PLACES, collar: 15.2, faces: Planet.figure.polygons}, null, 0).replaceAll('{"tone"', '\n{"tone"'));
  down.style.visibility = ""; return Planet.figure.polygons.length;
};
})();
