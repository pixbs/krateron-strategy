// world.js: turns a state of the game into the world that all builders read. SPIKE: replaces the map laid out by hand.
// state: { n, tiles: [{ land, cover: "none" | "base" | "town" | "field" | "forest", owner: 0..4, unit: 0..3 }] }, tiles in the order of sphere(n)
(() => {
const Planet = globalThis.Planet, {add, norm, dot, hash, frame, sphere} = Planet;
const KIND = {none: "land", base: "capital", town: "town", field: "field", forest: "forest"}, TOWNS = 11;

/** Gives the tiles of one kind n variants, so that equal ones do not meet: one after the other takes the variant that is rarest around it so far. */
function vary(tiles, kind, n) {
  const pick = new Int8Array(tiles.length).fill(-1), near = new Float64Array(n);
  for (const t of tiles) if (t.kind === kind) {
    for (let v = 0; v < n; v++) near[v] = hash(t.id, v, n);
    for (const k of t.nb) { if (pick[k] >= 0) near[pick[k]] += 6; for (const j of tiles[k].nb) if (pick[j] >= 0) near[pick[j]]++; }
    t.variant = pick[t.id] = near.indexOf(Math.min(...near));
  }
}
/** The own tiles that touch each other, from one of them outwards. */
Planet.realm = (tiles, id) => { const all = new Set([id]), owner = tiles[id].owner; for (const i of all) for (const k of tiles[i].nb) if (!tiles[k].level && tiles[k].owner === owner) all.add(k); return all; };

/** Groups of tiles of one kind and owner that touch. A wood may be as large as it likes. A field is one flat honeycomb around its middle, so it must not go too far around the planet: a long one is cut into patches of a tile and its neighbours. */
function zones(tiles) {
  const out = [], put = (kind, owner, ids) => { for (const i of ids) tiles[i].zone = out.length; out.push({kind, owner, tiles: ids, ...frame(norm(ids.map(i => tiles[i].c).reduce(add)))}); };
  const seen = new Set(), REACH = 26;
  for (const t of tiles) if ((t.kind === "field" || t.kind === "forest") && !seen.has(t.id)) {
    const ids = [t.id]; seen.add(t.id); for (const i of ids) for (const j of tiles[i].nb) if (!seen.has(j) && tiles[j].kind === t.kind && tiles[j].owner === t.owner) { seen.add(j); ids.push(j); }
    if (t.kind === "forest") { put(t.kind, t.owner, ids); continue; }
    const mid = norm(ids.map(i => tiles[i].c).reduce(add)), free = new Set(ids);
    if (ids.every(i => Math.acos(Math.min(1, dot(tiles[i].c, mid)))*Planet.R < REACH)) { put(t.kind, t.owner, ids); continue; }
    while (free.size) { const near = i => tiles[i].nb.filter(k => free.has(k)), best = [...free].reduce((a, b) => near(b).length > near(a).length ? b : a), patch = [best, ...near(best)]; patch.forEach(i => free.delete(i)); put(t.kind, t.owner, patch); }
  }
  return out;
}

Planet.world = state => {
  const {n} = state; Planet.R = Planet.radius(n); const tiles = sphere(n);
  tiles.forEach((t, i) => { const s = state.tiles[i]; Object.assign(t, {level: s.land ? 0 : -1, kind: s.land ? KIND[s.cover || "none"] : "sea", owner: s.land && s.owner || 0, unit: s.unit || 0, variant: 0, zone: -1, aside: 0, spot: [0, 0], size: Math.max(.8, Math.min(1, t.room/9.4))}); });
  vary(tiles, "town", TOWNS);
  return {n, tiles, zones: zones(tiles), capitals: tiles.filter(t => t.kind === "capital").map(t => t.id), start: state.start || {lon: 0, lat: 0}};
};
})();
