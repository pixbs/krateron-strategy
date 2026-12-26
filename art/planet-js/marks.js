// marks.js: what the game says about tiles: whose land it is, the tile that is chosen, the tiles a unit can reach. Flat plates and lines of one pixel, in the top layer.
(() => {
const Planet = globalThis.Planet, {inset, lerp, ngon} = Planet;
Planet.mat("mark rim", "shade shade shade shade", {loose: 1, ghost: 1});
const Z = .08, len = (a, b) => Math.hypot(b[0] - a[0], b[1] - a[1]), up = p => [p[0], p[1], Z], FLAT = {wall: [0, 0, 1], hide: 1.2};
const loop = (mesh, poly, colour, o = {}) => mesh.line([...poly, poly[0]].map(up), colour, {...FLAT, ...o});
/** The outline of each realm in the owner's colour, just inside of it: one closed line, although every tile draws only its own piece. */
Planet.borders = (world, mesh) => {
  const {tiles} = world, D = .9;
  for (const t of tiles) if (t.owner) {
    const n = t.nb.length, own = t.nb.map(k => !tiles[k].level && tiles[k].owner === t.owner), inner = inset(t.poly, D); mesh.on(t);
    for (let k = 0; k < n; k++) if (!own[k]) {
      const a = t.poly[k], b = t.poly[(k + 1) % n], before = t.poly[(k + n - 1) % n], after = t.poly[(k + 2) % n];          // where the next tile goes on, both meet on the border between them
      const from = own[(k + n - 1) % n] ? lerp(a, before, D/C30/len(a, before)) : inner[k], to = own[(k + 1) % n] ? lerp(b, after, D/C30/len(b, after)) : inner[(k + 1) % n];
      mesh.line([up(from), up(to)], "faction", FLAT);
    }
  }
};
const C30 = Planet.C30;
/** marks: { chosen: id, reach: [ids] } */
Planet.marks = (world, mesh, {chosen = -1, reach = []} = {}) => {
  const {tiles} = world;
  const mine = chosen >= 0 ? tiles[chosen].owner : 0;
  // a tile in reach: a blue ring, and a small stone of the owner's light in a blue rim where the unit would stand. A plate of ice over the whole tile was tried: it has the colour of the sky, so the planet was full of holes, and it hid fields and woods
  for (const i of reach) {
    const t = tiles[i]; mesh.on(t); loop(mesh, inset(t.poly, 2.2), "shade"); if (t.kind === "town" || t.kind === "capital") continue;
    const z = t.kind === "field" ? 2.1 : t.kind === "forest" ? 1 : .1, hex = r => ngon(6, r, 0, 0, 30).map(([x, y]) => [x, y, z]); mesh.face(hex(2.3), "mark rim", {id: mesh.id()}); for (const e of [-.62, -.2, .2, .62]) mesh.line([[-1.3*C30 - e*.5, -1.3*.5 + e*C30, z + .1], [1.3*C30 - e*.5, 1.3*.5 + e*C30, z + .1]], "faction", {...FLAT, owner: mine || undefined});          // lines, because a line knows its owner and a face only that of its tile
  }
  if (chosen >= 0) { const t = tiles[chosen]; mesh.on(t); loop(mesh, inset(t.poly, 1.9), "night"); loop(mesh, inset(t.poly, 2.5), "night"); }
};
/** Where a unit may go, for the pictures only: two steps over land, not into its own tile. The rules of the game decide later. */
Planet.reachable = (world, id, steps = 2) => { const {tiles} = world, far = new Map([[id, 0]]); for (const [i, d] of far) if (d < steps) for (const k of tiles[i].nb) if (!tiles[k].level && !far.has(k) && tiles[k].kind !== "capital") far.set(k, d + 1); far.delete(id); return [...far.keys()]; };
})();
