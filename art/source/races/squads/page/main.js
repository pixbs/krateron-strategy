// main.js: a small planet with squads of all ranks and sides, in the clothes and the houses of one race, in the colours of one planet. What the address may hold: ../README.md
(() => {
const Planet = globalThis.Planet, canvas = document.getElementById("planet"), ask = new URLSearchParams(location.search), get = f => Planet.data?.[f] ? Promise.resolve(Planet.data[f]) : fetch(f).then(r => r.ok ? r.json() : null).catch(() => null);
Planet.pitch = 50; let engine = null; try { engine = Planet.engine(canvas); } catch (e) { console.warn(e.message); }
if (!engine) { document.body.classList.add("without"); return; }
const still = matchMedia("(prefers-reduced-motion: reduce)"), mesh = new Planet.Mesh(), top = new Planet.Mesh(), still_ = new Planet.Mesh(); let coast = "", ice = null;
let controls = null, last = 0, picture = 0, shown = "", held = false, kit, world, state, marks = {};
const clear = m => m.clear();

/** The whole planet from a state. Gives the milliseconds of each part. */
Planet.setState = next => {
  const times = {}, clock = (name, f) => { const t = performance.now(); f(); times[name] = +(performance.now() - t).toFixed(1); }, begin = performance.now(); state = next;
  clock("world", () => { world = Planet.world(state); Planet.plan(world); clear(mesh); });
  for (const name of ["land", "city", "fields", "net"]) clock(name, () => Planet[name](world, mesh, kit));
  const T = world.tiles, trees = T.filter(t => t.kind === "forest"), beside = new Set(trees.flatMap(t => t.nb)), about = state.n + " " + trees.map(t => t.id) + " " + [...beside].filter(i => T[i].kind === "capital" || T[i].kind === "town" || T[i].level).map(i => i + T[i].kind[0]);
  clock("woods", () => mesh.keep("woods " + about, () => Planet.woods(world, mesh)));
  const now = state.n + state.tiles.map(t => t.land ? 1 : 0).join("");          // water and ice change only with the map
  clock("sea", () => { if (now !== coast) { coast = now; clear(still_); Planet.water(world, still_); Planet.sea(world, still_); ice = world.tiles.map(t => !!t.ice); engine.loadStill(still_, world); } else world.tiles.forEach((t, i) => { t.ice = ice[i]; }); });
  clock("upload", () => engine.load(mesh, world, true)); times.top = Planet.setMarks(marks); times.all = +(performance.now() - begin).toFixed(1); times.triangles = mesh.n/3; return Planet.times = times;
};
/** Units, borders and marks only. */
Planet.setMarks = next => { const t = performance.now(); marks = next || {}; clear(top); Planet.borders(world, top); Planet.marks(world, top, marks); Planet.muster(world); engine.loadSquads(Planet.march(0)); engine.loadTop(top, world); return +(performance.now() - t).toFixed(1); };
Planet.show = ({time, ...view} = {}) => { held = true; engine.moving = false; Object.assign(engine.view, view); if (time !== undefined) engine.time = time; engine.draw(); };
Planet.current = engine; Planet.meshes = {mesh, top, still: still_}; Planet.forget = () => { mesh.kept = new Map(); coast = ""; }; Planet.now = () => ({state, world, marks});
Planet.tap = () => {};
let races = null;
/** Builds base, drill and panels in the way of a race. Basalt has its own builders on this page, the others come as models. */
Planet.settle = race => {
  const built = plan.filter(p => p.what === "base" || p.what === "town" || p.what === "field"), own = race === "basalt"; for (const p of built) state.tiles[p.id].cover = own ? p.what : "none";
  if (!own) engine.loadModels(races[race]); Planet.setState(state); engine.keeps = own ? [] : built.map(p => { const t = world.tiles[p.id]; return {what: p.what, at: Planet.mul(t.c, Planet.R), X: t.X, Y: t.Y, owner: p.owner}; }); engine.dirty = true;
};
/** Who speaks for a race in the game, to see whether the units match. */
const SPEAKERS = {basalt: [["ring", "Ring, the guide"]], keep: [["hood", "Hood"]], saucer: [["lid", "The machine"]], tether: [["cap", "The officer"], ["ticket", "The officer at a counter"]], shell: [["harp", "The lady"]], fortress: [["hat", "The commander"]]};
let settled = ""; Planet.choose = name => { Planet.outfit = name; const {race} = Planet.OUTFITS[name]; if (race !== settled) Planet.settle(settled = race); engine.reform(); document.querySelectorAll("#outfits button").forEach(b => b.setAttribute("aria-pressed", b.dataset.outfit === name)); engine.loadSquads(Planet.march(0)); portraits(); seen("outfits"); };
const seen = id => { const bar = document.getElementById(id), b = bar.querySelector("[aria-pressed=true]"); if (b) bar.scrollLeft = b.offsetLeft - bar.offsetLeft - 40; };
/** The colours of a planet, for all that is seen: sky, ground, buildings, units, portraits. */
Planet.dye = name => { Planet.home = name; engine.dye(name); document.body.style.background = document.documentElement.style.background = Planet.HOMES[name].tones[4]; document.querySelectorAll("#homes button").forEach(b => b.setAttribute("aria-pressed", b.dataset.home === name)); portraits(); seen("homes"); };
const portraits = async () => { const [race, home] = [settled, Planet.home], list = await Promise.all(SPEAKERS[race].map(async ([file, name]) => { const src = "npc-" + file + ".png"; try { const c = Planet.redyed(await createImageBitmap(await (await fetch(src)).blob()), home); c.setAttribute("role", "img"); c.setAttribute("aria-label", name); return c; } catch { return Object.assign(new Image(), {src, alt: name}); } })); if (race === settled && home === Planet.home) document.getElementById("npc").replaceChildren(...list); };
/** Shows one movement with all squads, again and again. */
const SHOWS = {
  idle: () => [], run: s => [["run", s.there], ["wait", .7], ["run", s.base], ["wait", .7]],
};
Planet.play = name => {
  Planet.playing = name === "idle" ? "" : name; document.querySelectorAll("#shows button").forEach(b => b.setAttribute("aria-pressed", b.dataset.show === name)); const T = world.tiles, south = [0, -1, 0], taken = new Set();
  for (const [id, s] of [...Planet.squads].sort((a, b) => T[a[0]].c[1] - T[b[0]].c[1])) {
    s.home(id); s.base = id; const free = T[id].nb.filter(k => T[k].kind === "land" && !taken.has(k)); s.there = free.length ? free.reduce((a, b) => T[b].c[1] < T[a].c[1] ? b : a) : id; taken.add(s.there);
    if (name === "idle") continue; const round = s => s.then(...SHOWS[name](s), ["call", round]); s.then(["wait", Planet.hash(id, 7)*.6], ["call", round]);
  }
};
/** For looking only: the next moment, without the clock. */
Planet.step = dt => { held = true; engine.moving = false; engine.time += dt; engine.loadSquads(Planet.march(dt)); engine.draw(); };

function frame(t) {
  requestAnimationFrame(frame); const dt = Math.min(.1, (t - last)/1000); last = t; if (held || document.hidden) return;
  controls.step(dt); engine.glow = engine.moving = !still.matches; let fresh = engine.step(dt);
  if (engine.glow) { engine.time += dt; const n = Math.floor(engine.time*12); if (n !== picture) { engine.loadSquads(Planet.march(Math.min(3, Math.max(1, n - picture))/12)); picture = n; fresh = true; } }
  else if ([...Planet.squads.values()].some(s => s.busy)) engine.loadSquads(Planet.march(.5));          // less motion: what is done is there at once
  const key = engine.key(); if (fresh || engine.dirty || key !== shown) { engine.dirty = false; shown = key; engine.draw(); }
}
/** A small planet: 92 tiles, four realms side by side. In each stand all three ranks, the great one behind, the voice in front. [longitude, latitude, owner, rank or kind] */
const SMALL = [[-22, 14, 1, 3], [0, 14, 2, 3], [20, 14, 3, 3], [42, 14, 4, 3], [-22, -8, 1, 2], [0, -8, 2, 2], [20, -8, 3, 2], [42, -8, 4, 2], [-22, -30, 1, 1], [0, -30, 2, 1], [20, -30, 3, 1], [42, -30, 4, 1],
  [-46, 14, 1, "base"], [66, 14, 4, "base"], [-6, 38, 2, "base"], [30, 38, 3, "base"], [-46, -8, 1, "field"], [64, -8, 4, "field"], [-36, 40, 2, "field"], [58, 40, 3, "field"], [-48, -30, 1, "town"], [66, -32, 4, "town"], [0, -54, 0, "forest"], [26, -54, 0, "forest"], [-100, 10, 0, "forest"], [120, 0, 0, "forest"], [170, 30, 0, "forest"]];
const plan = [];          // what stands where: {id, what, owner}
function small() {
  const n = 3, T = Planet.sphere(n), seas = [[180, 60, .5], [-130, -50, .5], [100, -75, .3], [110, 40, .3], [-110, 45, .3], [-30, -65, .2]].map(([a, b, r]) => [Planet.direction(a, b), Math.cos(r)]), tiles = T.map(t => ({land: !seas.some(([c, r]) => Planet.dot(c, t.c) > r), cover: "none", owner: 0, unit: 0})), used = new Set();
  for (const [lon, lat, owner, what] of SMALL) { const u = Planet.direction(lon, lat), i = T.map((t, k) => k).filter(k => tiles[k].land && !used.has(k)).reduce((a, b) => Planet.dot(T[b].c, u) > Planet.dot(T[a].c, u) ? b : a); used.add(i); Object.assign(tiles[i], {owner}, typeof what === "number" ? {unit: what} : {cover: what}); plan.push({id: i, what, owner}); }
  return {n, tiles, start: {lon: 0, lat: 0}};
}
function insets() { const css = getComputedStyle(document.documentElement); engine.insets = ["--above", "--below"].map(n => parseFloat(css.getPropertyValue(n)) || 0); }
function go() {
  const redraw = () => { insets(); engine.dirty = true; }; controls = Planet.controls(engine, canvas, {home: {...engine.view}});
  addEventListener("resize", redraw); new ResizeObserver(redraw).observe(canvas); requestAnimationFrame(t => { last = t; frame(t); });
}
(async () => {
  kit = await get("../../../../planet-js/kit.json");
  Planet.kit = kit; const first = small(); Planet.setState(first); races = await get("bases.json"); Planet.choose(ask.get("outfit") in Planet.OUTFITS ? ask.get("outfit") : Planet.outfit); Planet.dye(ask.get("home") in Planet.HOMES ? ask.get("home") : Planet.home); Planet.setMarks({}); const v = {lon: 10, lat: -10, zoom: .8}; for (const k of ["lon", "lat", "zoom"]) if (ask.has(k)) v[k] = +ask.get(k); Object.assign(engine.view, v); insets(); engine.draw(); go(); Planet.ready = true;
  if (ask.has("pitch")) { Planet.pitch = +ask.get("pitch"); engine.dirty = true; }
  document.querySelectorAll("#outfits button").forEach(b => b.addEventListener("click", () => Planet.choose(b.dataset.outfit)));
  document.querySelectorAll("#homes button").forEach(b => b.addEventListener("click", () => Planet.dye(b.dataset.home)));
  document.querySelectorAll("#shows button").forEach(b => b.addEventListener("click", () => { Planet.setMarks({}); Planet.play(b.dataset.show); })); if (ask.get("show") in SHOWS) Planet.play(ask.get("show"));
})();
})();
