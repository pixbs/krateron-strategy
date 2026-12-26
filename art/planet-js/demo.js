// demo.js: states made up for the pictures. SPIKE only.
(() => {
const Planet = globalThis.Planet, {dot, direction, mulberry32, hash} = Planet;
const DEMOS = {
  2: {start: {lon: 6, lat: 27}, land: [[5, 5, 12]], base: [[5, 28, 1]], field: [[-15, -5, 1], [25, -5, 1], [5, -30, 1]], forest: [[45, 30]], own: [[-30, 30, 1], [5, 0, 1]], unit: [[-30, 30, 1], [5, 0, 2]]},
  3: {start: {lon: 2, lat: 24}, land: [[0, 0, 34]], base: [[-32, 22, 1], [30, -12, 4]], field: [[-20, 0, 1], [-40, 0, 1], [10, -28, 4], [30, -34, 4]], town: [[-8, 24, 1]], forest: [[8, 42], [30, 30], [-30, -30], [-12, -42]], own: [[-50, 20, 1], [-20, 40, 1], [0, 5, 1], [15, 5, 4], [45, 5, 4], [48, -25, 4], [12, -8, 4]], unit: [[0, 5, 1], [15, 5, 2], [48, -25, 1], [-20, 40, 3]]},
  4: {start: {lon: 6, lat: 20}, land: [[-10, 10, 40], [60, -30, 14], [150, 20, 25]], base: [[-30, 20, 1], [25, -5, 4], [60, -35, 2]], field: [[-20, 5, 1], [-35, 2, 1], [-8, -4, 1], [10, -18, 4], [28, -22, 4], [50, -20, 2]], town: [[-10, 28, 1], [35, 12, 4], [70, -22, 2]], forest: [[10, 40], [-5, 45], [20, 28], [-45, -10], [-50, 5], [60, -50], [150, 20]], own: [[-45, 30, 1], [-25, 38, 1], [0, 14, 1], [-5, 14, 1], [10, 5, 4], [15, 12, 4], [40, 0, 4], [42, -14, 2]], unit: [[0, 14, 1], [10, 5, 3], [-25, 38, 2], [40, 0, 1], [42, -14, 1]]},
};
Planet.demo = n => {
  const tiles = Planet.sphere(n).map(t => ({c: t.c, nb: t.nb, land: false, cover: "none", owner: 0, unit: 0})), done = new Set(), at = (lon, lat, ok = () => true) => { const u = direction(lon, lat); let best = -1, d = -2; tiles.forEach((t, i) => { const e = dot(t.c, u); if (e > d && ok(t, i)) { d = e; best = i; } }); return best; };
  const D = DEMOS[n] || wild(n, tiles, at);
  if (D.land) for (const [lon, lat, count] of D.land) { const u = direction(lon, lat); tiles.map((t, i) => [dot(t.c, u) + .12*hash(i, n), i]).sort((a, b) => b[0] - a[0]).slice(0, count).forEach(([, i]) => { tiles[i].land = true; }); }
  const free = (t, i) => t.land && !done.has(i), put = (list, cover) => { for (const [lon, lat, owner = 0] of list || []) { const i = at(lon, lat, free); if (i < 0) continue; done.add(i); Object.assign(tiles[i], {cover, owner}); } };
  put(D.base, "base"); put(D.field, "field"); put(D.town, "town"); put(D.forest, "forest"); put(D.own, "none"); for (const [lon, lat, unit] of D.unit || []) { const i = at(lon, lat, t => t.land && t.owner && t.cover === "none" && !t.unit); if (i >= 0) tiles[i].unit = unit; }
  return {n, start: D.start, tiles: tiles.map(({land, cover, owner, unit}) => ({land, cover, owner, unit}))};
};
/** Any other size: continents by chance, four realms that grow around their bases until about two thirds of the land have an owner. */
function wild(n, tiles, at) {
  const rnd = mulberry32(n*7 + 3), seeds = Array.from({length: Math.round(n*1.4)}, () => direction(rnd()*360 - 180, Math.asin(rnd()*1.7 - .85)*57.3)); seeds[0] = direction(-20, 10); seeds[1] = direction(25, -10); const score = t => Math.max(...seeds.map((s, k) => dot(s, t.c) + (k < 2 ? .04 : 0))) + .1*hash(Math.round(t.c[0]*50), Math.round(t.c[1]*50), 7), list = tiles.map(score), cut = [...list].sort((a, b) => b - a)[Math.floor(tiles.length*.44)];
  tiles.forEach((t, i) => { t.land = list[i] > cut; }); const land = t => t.land && t.nb.filter(k => tiles[k].land).length > 4, spots = [[-20, 14], [28, -8], [70, 25], [-70, -20], [150, 0], [-150, 30]].slice(0, n > 4 ? 6 : 3), rings = spots.map(([lon, lat], k) => { const i = at(lon, lat, t => land(t) && !t.owner && t.nb.every(j => !tiles[j].owner)); if (i < 0) return []; tiles[i].owner = k % 4 + 1; tiles[i].cover = "base"; return [i]; });
  for (let step = 0; step < tiles.length*.05; step++) rings.forEach((r, k) => { const edge = r.flatMap(i => tiles[i].nb).filter(j => tiles[j].land && !tiles[j].owner && tiles[j].cover === "none"); if (!edge.length) return; const j = edge[Math.floor(rnd()*edge.length)], q = rnd(); tiles[j].owner = k % 4 + 1; tiles[j].cover = q < .42 ? "field" : q < .54 ? "town" : "none"; if (q > .7) tiles[j].unit = 1 + Math.floor(rnd()*2.4); r.push(j); });
  tiles.forEach((t, i) => { if (t.land && !t.owner && hash(i, 3) < .3) t.cover = "forest"; }); return {start: {lon: 5, lat: -5}};
}
})();
