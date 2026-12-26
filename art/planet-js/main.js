// main.js: SPIKE. Draws a state and draws it again whenever it changes. ?demo=2..12 &family=e-stacks &zoom=0..1 &lon= &lat=
(() => {
const Planet = globalThis.Planet, canvas = document.getElementById("planet"), ask = new URLSearchParams(location.search), get = f => Planet.data?.[f] ? Promise.resolve(Planet.data[f]) : fetch(f).then(r => r.ok ? r.json() : null).catch(() => null);
let engine = null; try { engine = Planet.engine(canvas); } catch (e) { console.warn(e.message); }
if (!engine) { document.body.classList.add("without"); return; }
const still = matchMedia("(prefers-reduced-motion: reduce)"), mesh = new Planet.Mesh(), top = new Planet.Mesh(), still_ = new Planet.Mesh(); let coast = "", ice = null;
let controls = null, last = 0, picture = 0, shown = "", held = false, kit, family, world, state, marks = {};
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
Planet.setMarks = next => { const t = performance.now(); marks = next || {}; clear(top); Planet.borders(world, top); Planet.marks(world, top, marks); Planet.units(world, top, family); engine.loadTop(top, world); return +(performance.now() - t).toFixed(1); };
Planet.show = ({time, ...view} = {}) => { held = true; engine.moving = false; Object.assign(engine.view, view); if (time !== undefined) engine.time = time; engine.draw(); };
Planet.current = engine; Planet.meshes = {mesh, top, still: still_}; Planet.forget = () => { mesh.kept = new Map(); coast = ""; }; Planet.now = () => ({state, world, marks});
/** A tap on a tile: with a unit it is chosen, on a tile in reach the unit goes there and takes it. */
Planet.tap = id => {
  const t = world.tiles[id]; if (marks.chosen >= 0 && marks.reach.includes(id)) {
    const from = state.tiles[marks.chosen], to = state.tiles[id]; Object.assign(to, {owner: from.owner, unit: from.unit, cover: to.cover === "forest" ? "none" : to.cover}); from.unit = 0; marks = {}; return Planet.setState(state);
  }
  Planet.setMarks(t.unit ? {chosen: id, reach: Planet.reachable(world, id)} : t.level ? {} : {chosen: id});
};

function frame(t) {
  requestAnimationFrame(frame); const dt = Math.min(.1, (t - last)/1000); last = t; if (held || document.hidden) return;
  controls.step(dt); engine.glow = engine.moving = !still.matches; let fresh = engine.step(dt);
  if (engine.glow) { engine.time += dt; const n = Math.floor(engine.time*12); if (n !== picture) { picture = n; fresh = true; } }
  const key = engine.key(); if (fresh || engine.dirty || key !== shown) { engine.dirty = false; shown = key; engine.draw(); }
}
function insets() { const css = getComputedStyle(document.documentElement); engine.insets = ["--above", "--below"].map(n => parseFloat(css.getPropertyValue(n)) || 0); }
function go() {
  const redraw = () => { insets(); engine.dirty = true; }; controls = Planet.controls(engine, canvas, {home: {...engine.view}});
  addEventListener("resize", redraw); new ResizeObserver(redraw).observe(canvas); requestAnimationFrame(t => { last = t; frame(t); });
}
(async () => {
  [kit, family] = await Promise.all([get("kit.json"), get("units-" + (ask.get("family") || "e-stacks") + ".json")]);
  Planet.kit = kit; Planet.setState(Planet.demo(+ask.get("demo") || 2)); const v = {...world.start, zoom: 0}; for (const k of ["lon", "lat", "zoom"]) if (ask.has(k)) v[k] = +ask.get(k); Object.assign(engine.view, v); insets(); engine.draw(); go(); Planet.ready = true;
})();
})();
