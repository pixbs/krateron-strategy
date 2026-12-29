// figure.js: the figure of a unit and all its movement, in the clothes of each race. Body, height, places, head and movement are the same in all.
// A unit is always three figures; the armour tells the rank, and so do one, two or three black lines on the head, a disc in the colour of the side that always turns to the player.
// Real solids in the scene: they stand in its depth, cast its shadows and are lit by its sun. All are drawn at once on the graphics card; the shader moves them.
(() => {
const Planet = globalThis.Planet, {sub, add, mul, norm} = Planet, F = .375, Z = .375/.8165, rad = Math.PI/180;          // units for a pixel of the main picture, on the ground and in height
const COAT = 0, SHELL = 1, BLACK = 2, LIGHT = 3, WHITE = 4, HULL = 5, PLATE = 6, EDGE = 7, STONE = 8, MOOR = 9, JACKET = 10, PEARL = 11, DUNE = 12;              // blue cloth, white plates, black, the light of the owner: only the colours of the game
const LEGS = 0, BODY = 1, ARM = 2, SPEAR = 3, SKIRT = 4, RIGHT = 5, STAND = 6, WIND = 7, AIMS = 8, SWINGS = 9;      // what a part follows: the left foot, the chest, the hand at the spear, the spear, the hem of the coat, the right foot, the wind; what he holds on his left and on his right, here with the chest: in the game it goes ahead when he strikes
// the figures: three armours
const SLIM = 0, SPEARMAN = 1, ARMOUR = 2, all = (...k) => k.reduce((a, b) => a | 1 << b, 0), EVERY = 7;
const COLLAR = 15.2;                                         // height of the neck's end, in pixels

// ---------------------------------------------------------------- the body, in pixels: forward, to his left, up
function body() {
  const out = [], polygons = body.polygons = []; let bone = LEGS, who = 0;
  const face = (pts, mat) => {
    polygons.push({tone: ["coat", "shell", "black", "light", "white", "hull", "plate", "edge", "stone", "moor", "jacket", "pearl", "dune"][mat], part: ["left foot", "chest", "arm", "spear", "hem", "right foot", "ground", "cloth", "held left", "held right"][bone], ranks: [1, 2, 3].filter(k => who >> k - 1 & 1), points: pts.map(p => p.slice(0, 3).map(v => +v.toFixed(3))), ...(pts.some(p => p[3] !== undefined) && bone !== SPEAR ? {follows: pts.map(p => p[3] ?? 1)} : {})});
    const W = pts.map(p => [p[0]*F, p[1]*F, p[2]*Z]), n = [0, 0, 0]; W.forEach((a, i) => { const b = W[(i + 1) % W.length]; n[0] += (a[1] - b[1])*(a[2] + b[2]); n[1] += (a[2] - b[2])*(a[0] + b[0]); n[2] += (a[0] - b[0])*(a[1] + b[1]); });
    if (Math.hypot(...n) < 1e-7) return; const N = norm(n), mid = mul(W.reduce(add), 1/W.length); for (let i = 1; i + 1 < W.length; i++) for (const k of [0, i, i + 1]) out.push(...W[k], ...mid, ...N, mat, bone, who, pts[k][3] ?? 1);
  };
  const plain = mat => typeof mat === "function" ? mat(0, 0) : mat, skin = (rings, mat, lid = plain(mat), foot = plain(mat)) => { const n = rings[0].length; for (let k = 0; k + 1 < rings.length; k++) for (let i = 0; i < n; i++) { const j = (i + 1) % n; face([rings[k][i], rings[k][j], rings[k + 1][j], rings[k + 1][i]], typeof mat === "function" ? mat(k, i) : mat); } if (lid !== null) face(rings.at(-1), lid); if (foot !== null) face([...rings[0]].reverse(), foot); };
  /** Ovals over each other: [height, forward, left, half length, half width]. */
  const ovals = (mat, rings, n = 12, lid) => skin(rings.map(([z, f, s, a, b]) => Array.from({length: n}, (_, i) => [f + a*Math.cos(2*Math.PI*i/n), s + b*Math.sin(2*Math.PI*i/n), z])), mat, lid ?? plain(mat));
  const ball = (mat, [f, s, z], a, b, h) => ovals(mat, [[-1, .55], [-.5, .92], [.35, 1], [.8, .72], [1, .4]].map(([u, w]) => [z + h*u, f, s, a*w, b*w]), 8);
  /** A round limb from a to b; wa, wb: how much each end follows the hand. */
  const limb = (mat, a, b, w = 2.4, v = w, wa = 1, wb = 1) => {
    const A = [a[0]*F, a[1]*F, a[2]*Z], B = [b[0]*F, b[1]*F, b[2]*Z], d = norm(sub(B, A)), r = Math.abs(d[2]) < .9 ? [0, 0, 1] : [1, 0, 0], u = norm(Planet.cross(d, r)), q = Planet.cross(d, u);
    skin([[A, w, wa], [B, v, wb]].map(([p, k, t]) => Array.from({length: 8}, (_, i) => { const x = 2*Math.PI*(i + .5)/8, c = add(p, add(mul(u, Math.cos(x)*k*F/2), mul(q, Math.sin(x)*k*F/2))); return [c[0]/F, c[1]/F, c[2]/Z, t]; })), mat);
  };
  const strip = (f, z0, g, z1, side) => { const w = .46, d = .5*side; skin([[[f + d, -w, z0], [f + d, w, z0], [f - d, w, z0], [f - d, -w, z0]], [[g + d, -w, z1], [g + d, w, z1], [g - d, w, z1], [g - d, -w, z1]]].map(r => side > 0 ? r : r.map(p => [p[0], -p[1], p[2]])), LIGHT); };
  /** A flat plate with a thickness, and a pale or lit edge from point to point. */
  const plate = (pts, mat, thick = .8) => { const n = mul(norm(Planet.cross(sub(pts[1], pts[0]), sub(pts[2], pts[0]))), thick/2), a = pts.map(p => add(p, n)), b = pts.map(p => sub(p, n)); face(a, mat); face([...b].reverse(), mat); pts.forEach((_, i) => { const j = (i + 1) % pts.length; face([b[i], b[j], a[j], a[i]], mat); }); };
  const edge = (a, b, w = 1, mat = EDGE) => { const d = norm(sub(b, a)), u = norm(Planet.cross(d, Math.abs(d[2]) < .9 ? [0, 0, 1] : [1, 0, 0])), v = Planet.cross(d, u), at = p => [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([x, y]) => add(p, add(mul(u, x*w/2), mul(v, y*w/2)))); skin([at(a), at(b)], mat); };
  if (Planet.outfit !== "basalt") { WARDROBE[Planet.OUTFITS[Planet.outfit].race]({strip, face, skin, ovals, limb, ball, plate, edge, on: (b, w) => { bone = b; who = w; }}); return new Float32Array(out); }
  // two boots on black legs, which the coat hides until he runs; over them a long coat, one calm shape: black on its left, blue on its right, like all that stands in this world
  who = EVERY; for (const k of [1, -1]) { bone = k > 0 ? LEGS : RIGHT; ovals(BLACK, [[0, .7, 1.7*k, 2.2, 1.4], [1.3, .7, 1.7*k, 2.1, 1.3], [3.4, .2, 1.6*k, 1.4, 1.2]], 8); limb(BLACK, [.2, 1.6*k, 2.6], [0, 1.3*k, 8.2], 2.3, 2.8, 1, 0); }
  bone = SKIRT; ovals(COAT, [[1.7, -.3, 0, 3.6, 4.3], [4.6, -.1, 0, 3, 3.6], [7.6, 0, 0, 2.3, 2.8]], 10);
  bone = BODY; ovals(COAT, [[7.6, 0, 0, 2.3, 2.8], [9.4, 0, 0, 2.4, 3.1], [11.4, 0, 0, 2.3, 3.3], [12.4, 0, 0, 1.6, 2.2]], 10);
  for (const k of [1, -1]) ovals(COAT, [[6.8, .4, 4.2*k, 1.1, 1.1], [10.6, 0, 4*k, 1.4, 1.3]], 8);
  // the light runs down the coat, before and behind, as it runs down a tower
  strip(2.4, 7.4, 2.5, 11.6, 1); strip(-2.4, 7.4, -2.5, 11.6, -1); bone = SKIRT; strip(3.4, 2, 2.4, 7.6, 1); strip(-4, 2, -2.4, 7.6, -1);
  // a white mantle over the shoulders with a dark edge below, as snow lies on a tower
  who = all(SPEARMAN, ARMOUR); bone = BODY; ovals(COAT, [[9.8, 0, 0, 2.4, 3.3], [11, 0, 0, 3.1, 5.3], [11.9, 0, 0, 3.1, 5.3]], 10, BLACK); ovals(SHELL, [[11.9, 0, 0, 2.5, 4.6], [12.4, 0, 0, 2.3, 4], [12.9, 0, 0, 1.7, 2.5]], 10);
  who = all(SLIM); ovals(COAT, [[10.4, 0, 0, 2.4, 4], [12, 0, 0, 2, 3.6], [13.2, 0, 0, 1.4, 1.7]], 10);
  // a black neck, a white collar for the head
  who = EVERY; ovals(BLACK, [[12.8, 0, 0, 1.3, 1.4], [COLLAR, 0, 0, 1.1, 1.2]], 8); ovals(SHELL, [[COLLAR - 1, 0, 0, 1.7, 1.8], [COLLAR - .4, 0, 0, 1.7, 1.8]], 8);
  // the spear, a black mast like those of the cities
  who = all(SPEARMAN, ARMOUR); bone = ARM; limb(COAT, [.2, -4.5, 9.4], [3, -6.6, 9.4], 2.5, 2, 0, 1);
  bone = SPEAR; limb(BLACK, [3.2, -7.2, 0], [3.2, -7.2, 19.4], 1.2); ball(SHELL, [3.2, -7.2, 9.4], 1.2, 1.2, 1); limb(BLACK, [3.2, -9.1, 19.4], [3.2, -5.3, 19.4], 1.3); for (const k of [-1, 1]) { limb(BLACK, [3.2, 1.7*k - 7.2, 19], [3.2, 1.7*k - 7.2, 24], 1.2); limb(LIGHT, [3.2, 1.7*k - 7.2, 24], [3.2, 1.7*k - 7.2, 25.6], 1.2); }
  // armour: a second white plate below the mantle, and a tall shield like the roofs of the cities: the owner's colour in a white rim, a black edge, a black slit
  who = all(ARMOUR); bone = BODY; ovals(COAT, [[8.2, 0, 0, 2.9, 3.6], [9.8, 0, 0, 3.6, 6.5], [10.8, 0, 0, 3.6, 6.5]], 10, BLACK); ovals(SHELL, [[10.7, 0, 0, 3.3, 6.2], [11.2, 0, 0, 3.1, 5.8]], 10);
  { const at = [[-1, -1.7], [-.55, -.4], [.55, -.4], [1, -1.7]], sheet = (w, z0, z1, d, mat, thick) => { const a = at.map(([q, f]) => [5.2 + f + d, 2.2 + q*w]), b = a.map(([f, q]) => [f - thick, q]).reverse(), o = [...a, ...b]; skin([o.map(p => [...p, z0]), o.map(p => [...p, z1])], mat); };
    sheet(5.3, .4, 14.2, 0, BLACK, 1.2); sheet(4.6, 1.1, 13.7, .35, WHITE, 1); sheet(3.8, 1.9, 13, .75, LIGHT, 1); skin([[[6.2, 1.6, 4.4], [6.2, 2.8, 4.4], [5, 2.8, 4.4], [5, 1.6, 4.4]], [[6.2, 1.6, 10.4], [6.2, 2.8, 10.4], [5, 2.8, 10.4], [5, 1.6, 10.4]]], BLACK); }
  return new Float32Array(out);
}
/** The clothes of the stealth keep: cut from flat plates, no curve, nearly black, a few pale edges, the light in a slit that follows the folds. */
const WARDROBE = {}; WARDROBE.keep = function ({face, skin, ovals, limb, ball, plate, edge, on}) {
  const both = [1, -1];
  const six = (z, front, side, back, wide = 1) => [[front, 0, z], [front*.3, side, z], [-back*.55, side*.82, z], [-back, 0, z], [-back*.55, -side*.82, z], [front*.3, -side, z]];
  const cloth = lighter => (k, i) => lighter.includes(i) ? PLATE : HULL;
  // the same boots and legs as basalt, only with corners
  for (const k of both) { on(k > 0 ? LEGS : RIGHT, EVERY); skin([[[3.2, 1.7*k, 0], [.6, 1.7*k + 1.4, 0], [-1.6, 1.7*k, 0], [.6, 1.7*k - 1.4, 0]], [[1.6, 1.6*k, 3.4], [.3, 1.6*k + 1.2, 3.4], [-1.2, 1.6*k, 3.4], [.3, 1.6*k - 1.2, 3.4]]], BLACK); limb(BLACK, [.2, 1.6*k, 2.6], [0, 1.3*k, 8.2], 2.3, 2.8, 1, 0); }
  on(BODY, EVERY); ovals(BLACK, [[12.4, 0, 0, 1.3, 1.4], [COLLAR, 0, 0, 1.1, 1.2]], 6);
  const waist = six(7.6, 2.6, 2.7, 2.3), neck = six(13, 1.4, 1.7, 1.3);
  // a short jacket over bare black legs, a breast folded like a keel, the slit of light round the waist
  const hem = [[3.4, 0, 5], [1.2, 3.6, 6.4], [-1.8, 3, 5.8], [-3.4, 0, 5], [-1.8, -3, 5.8], [1.2, -3.6, 6.4]], keel = six(10.8, 3.9, 4, 2.7);
  on(SKIRT, EVERY); skin([hem, waist], cloth([5, 2])); on(BODY, EVERY); skin([six(7.5, 3, 3.1, 2.7), six(8.7, 3, 3.1, 2.7)], LIGHT); skin([six(8.7, 2.9, 3.1, 2.4), keel, neck], cloth([5]));
  for (const k of both) { on(BODY, EVERY); plate([[2.6, 1.6*k, 13], [-2.4, 1.4*k, 13.2], [-3.4, 6.4*k, 10.4], [1, 5.4*k, 10.2]], HULL, 1.1); plate([[1, 5.4*k, 10.4], [-2.6, 6*k, 10.4], [-1.4, 5*k, 6.4]], k > 0 ? HULL : PLATE, 1); }
  // rank 2: a pale sheet on each shoulder with the dark plate as its rim, the left one longer; and a narrow blade on a pole, as high as the spear of basalt
  on(BODY, all(SPEARMAN, ARMOUR)); for (const k of both) { const far = k > 0 ? 4.9 : 4.1, z = q => 15 - q*.56; plate([[1.7, 1.7*k, z(1.7)], [-1.7, 1.6*k, z(1.6)], [-2.3, far*k, z(far)], [.6, (far - .5)*k, z(far - .5)]], EDGE, .7); }
  on(ARM, all(SPEARMAN, ARMOUR)); limb(HULL, [.2, -4.5, 9.4], [3, -6.6, 9.4], 2.2, 1.8, 0, 1);
  on(SPEAR, all(SPEARMAN, ARMOUR)); limb(BLACK, [3.2, -7.2, 0], [3.2, -7.2, 19.4], 1.1); ball(SHELL, [3.2, -7.2, 9.4], 1, 1, .9); plate([[3.2, -8, 18], [3.2, -6.4, 18], [3.2, -5.3, 21.4], [3.2, -7.8, 25.6]], BLACK, 1.1); edge([3.2, -7.7, 25.6], [3.2, -7.7, 21.6], 1, LIGHT);
  // rank 3: a pointed shield, smaller than that of basalt because it is dark; folded once, cut through at a slant, light in the cut
  on(BODY, all(ARMOUR)); { const X = 6.3, Y = 2.2, f = 4.8, a = 4, slab = (k, pts, mat) => plate(pts.map(([side, z]) => side ? [f, Y + k*a, z] : [X, Y, z]), mat, .9);
    slab(1, [[0, .8], [1, 3.4], [1, 5.2], [0, 6.6]], HULL); slab(-1, [[0, .8], [1, 3.4], [1, 7.6], [0, 6.6]], HULL); slab(1, [[0, 8], [1, 6.6], [1, 10.4], [0, 13.4]], HULL); slab(-1, [[0, 8], [1, 9], [1, 10.4], [0, 13.4]], HULL);
    for (const [k, z] of [[1, 5.9], [-1, 8.3]]) plate([[X, Y, 6.5], [f, Y + k*a, z - .7], [f, Y + k*a, z + .7], [X, Y, 8.1]], LIGHT, .9);
    for (const k of both) edge([X, Y, 13.8], [f, Y + k*a, 10.8], 1); }
};
/** Shapes the races share: a block, and a piece of a round wall between two angles. */
const shapes = skin => { const at = (deg, d) => [Math.cos(deg*rad)*d, Math.sin(deg*rad)*d]; return {at,
  box: ([f0, f1], [s0, s1], [z0, z1], mat) => skin([z0, z1].map(z => [[f0, s0, z], [f1, s0, z], [f1, s1, z], [f0, s1, z]]), mat),
  arc: (from, to, n, d, t, z0, z1, mat) => { for (let q = 0; q < n; q++) { const a = from + (to - from)*q/n, b = from + (to - from)*(q + 1)/n, o = [at(a, d), at(b, d), at(b, d - t), at(a, d - t)]; skin([z0, z1].map(z => o.map(p => [...p, z])), mat); } }}; };
/** The officers of the tether are the closest to humans of all races, a body and no machine: chest, waist and hips, two legs, arms with bare hands. Dressed like the officer who speaks for them: a smooth blue jacket, three small buttons, one bar on the breast, a pale edge on the collar and on the shoulders.
    The colour of the side has one place: a level line around chest and arms. Rank 1 wears the short jacket, rank 2 a greatcoat with a short cape and a rifle, the line is the rim of the cape.
    Rank 3 wears slim armour over the jacket, the line runs across it. */
WARDROBE.tether = ({face, skin, ovals, limb, ball, plate, edge, strip, on}) => {
  const {at, box, arc} = shapes(skin), both = [1, -1], order = (a, b) => a < b ? [a, b] : [b, a], SKIN = STONE;
  for (const k of both) { on(k > 0 ? LEGS : RIGHT, EVERY); ovals(BLACK, [[0, .9, 1.7*k, 2.3, 1.3], [1.1, .7, 1.7*k, 2, 1.2], [1.8, 0, 1.7*k, 1.1, 1]], 8); limb(HULL, [-.1, 1.7*k, 1.2], [.4, 1.7*k, 4], 1.7, 2.3, 1, .6); limb(HULL, [.4, 1.7*k, 4], [0, 1.5*k, 7.4], 2.3, 3, .6, 0); }
  on(BODY, EVERY); ovals(HULL, [[5.6, 0, 0, 1.7, 2.6], [6.6, 0, 0, 1.9, 2.7]], 10);
  // the jacket: waist, chest and round shoulders, pale on top
  ovals(JACKET, [[6.2, 0, 0, 2.2, 2.9], [7.6, 0, 0, 1.8, 2.4], [9.4, .2, 0, 2.3, 3], [11, .1, 0, 2.3, 3.6], [12.3, -.1, 0, 1.7, 2.6], [12.9, -.1, 0, 1.2, 1.5]], 12);
  ovals(BLACK, [[12.4, 0, 0, 1.4, 1.5], [COLLAR, 0, 0, 1.1, 1.2]], 8); ovals(JACKET, [[12.6, 0, 0, 1.8, 1.9], [13.4, 0, 0, 1.8, 1.9]], 8); ovals(EDGE, [[13.4, 0, 0, 1.8, 1.9], [14, 0, 0, 1.8, 1.9]], 8);
  const arm = (k, elbow, hand, line, who) => { const a = [0, 3.9*k, 11], on_ = t => add(a, mul(sub(elbow, a), t)); ball(JACKET, [0, 3.7*k, 11], 1.6, 1.5, 1.5); box([-.8, .8], order(3*k, 4.6*k), [12.1, 12.7], EDGE); if (who) on(AIMS, who); limb(JACKET, a, elbow, 2.4, 2.1, 0, .5); limb(JACKET, elbow, hand, 2.1, 1.6, .5, 1); ball(SKIN, add(hand, mul(norm(sub(hand, elbow)), .7)), 1.1, 1, .9); if (line) limb(LIGHT, on_(.32), on_(.7), 2.8, 2.7); if (who) on(BODY, who); };
  const line = () => ovals(LIGHT, [[9.1, .2, 0, 2.6, 3.2], [10.2, .2, 0, 2.7, 3.6]], 12), rifle = () => { const a = [3.6, -5.6, 5.6], b = [4.2, 7.6, 13], on_ = t => add(a, mul(sub(b, a), t)); limb(BLACK, on_(0), on_(.26), 3, 2); limb(BLACK, on_(.24), on_(.66), 2.5, 2.2); limb(BLACK, on_(.64), on_(1), 1.3, 1.2); limb(BLACK, on_(.42), add(on_(.42), [.3, 1, -2.6]), 1.6, 1.5); limb(EDGE, on_(.3), on_(.5), 1, 1); };
  // rank 1
  on(BODY, all(SLIM)); line(); arm(1, [-.3, 5, 8.2], [1.8, 4.7, 6], true); arm(-1, [-.3, -5, 8.2], [1.8, -4.7, 6], true); for (const z of [7.6, 11]) box([1.7, 2.6], [-.4, .4], [z, z + .8], EDGE);
  // rank 2: a greatcoat, wide skirts to the shins with a pale hem, open in front, and a pale cape over the shoulders; the rifle across it
  on(SKIRT, all(SPEARMAN)); ovals(EDGE, [[1.5, -.4, 0, 3.9, 4.7], [2.5, -.4, 0, 3.7, 4.5]], 12); ovals(JACKET, [[2.5, -.4, 0, 3.7, 4.5], [6.8, 0, 0, 2.2, 2.9]], 12); box([2.3, 3.7], [-.6, .6], [1.4, 5.4], BLACK);
  on(BODY, all(SPEARMAN)); ovals(LIGHT, [[9.2, 0, 0, 3.2, 5], [10.2, 0, 0, 3.1, 4.9]], 12); ovals(EDGE, [[10.2, 0, 0, 3, 4.8], [11.4, 0, 0, 2.7, 4.3], [12.5, -.1, 0, 1.9, 2.6]], 12); arm(-1, [.2, -5, 8.4], [3, -3, 7.4], false, all(SPEARMAN)); arm(1, [.8, 5, 8.6], [3.8, 2.6, 9.4], false, all(SPEARMAN)); on(AIMS, all(SPEARMAN)); rifle();
  // rank 3: armour that follows the body: a breastplate, round shoulders, plates on forearm, thigh and shin, dark joints between them, a slim pack, a heavier rifle
  on(BODY, all(ARMOUR)); ovals(MOOR, [[7.7, .2, 0, 2.1, 2.6], [9.3, .4, 0, 2.7, 3.3], [11, .3, 0, 2.7, 3.7], [12.3, 0, 0, 1.9, 2.7]], 10); ovals(LIGHT, [[9.1, .4, 0, 2.9, 3.5], [10.1, .4, 0, 3, 3.8]], 10); box([2.6, 3.3], [-.4, .4], [10.3, 12], BLACK);
  for (const k of both) {
    const a = [0, 4.2*k, 10.8], b = [.2, 5.3*k, 8.2], c = k > 0 ? [3.4, 3.6, 6.6] : [3, -3.4, 6]; ovals(BLACK, [[10, 0, 4.5*k, 1.9, 1.6], [10.6, 0, 4.5*k, 2.2, 1.9]], 8); ovals(EDGE, [[10.6, 0, 4.5*k, 2, 1.7], [11.8, 0, 4.4*k, 2, 1.7], [12.9, 0, 4.1*k, 1.3, 1]], 8);
    on(AIMS, all(ARMOUR)); limb(BLACK, a, b, 1.9, 1.8, 0, .5); limb(LIGHT, add(a, mul(sub(b, a), .28)), add(a, mul(sub(b, a), .66)), 2.7, 2.6, .14, .33); limb(MOOR, b, c, 2.3, 1.9, .5, 1); ball(BLACK, c, 1.1, 1.1, .9);
    on(k > 0 ? LEGS : RIGHT, all(ARMOUR)); limb(MOOR, [.5, 1.9*k, 1.2], [.7, 1.9*k, 3.7], 2.2, 2.6, 1, .6); limb(MOOR, [.6, 2*k, 4.5], [.3, 1.8*k, 6.6], 2.9, 3, .6, .1); on(BODY, all(ARMOUR));
  }
  box([-3.2, -1.9], [-1.9, 1.9], [7.6, 11.8], BLACK); box([-3.5, -3], [-2.1, 2.1], [9.1, 10.1], LIGHT); on(AIMS, all(ARMOUR)); limb(BLACK, [3.4, -6.4, 5.2], [3.6, -3, 5.6], 2.2, 2.6); limb(BLACK, [3.6, -3.2, 5.6], [3.9, 3.8, 6.4], 2.7, 2.4); limb(BLACK, [3.9, 3.6, 6.4], [4.1, 8.4, 7], 1.6, 1.5); limb(EDGE, [4.1, 8.2, 7], [4.1, 9.2, 7.1], 2, 2); limb(BLACK, [3.7, -.8, 5.6], [3.8, -.6, 3.4], 1.8, 1.6);
};
/** People of the sand: slim dark figures under wide cloth, in the wind that has drawn the dunes of their planet. It blows the same way for all three, from their right to their left, and never stops: cloth hangs on the bone WIND, whose points follow the wind the more the further they are from where they are sewn on.
    The colour of the side is a scarf round the breast with two ends that fly. Rank 1: a short wrap. Rank 2: a cloak the wind has taken, dark inside, and a long gun. Rank 3: the cloak is torn into strips at his belt, a breastplate in layers like the rock, two short curved blades. */
WARDROBE.fortress = ({face, skin, ovals, limb, ball, plate, on}) => {
  const both = [1, -1], more = all(SPEARMAN, ARMOUR), cut = (a, b, t) => a.map((v, i) => v + (b[i] - v)*t);
  /** Cloth: at(u, v) gives forward, left, up and how much it follows the wind. The inside lies a little closer to the body, and is dark. */
  const cloth = (at, nu, nv, mat, inner = null, u0 = 0, u1 = 1) => { for (let a = 0; a < nu; a++) for (let b = 0; b < nv; b++) { const p = [[a, b], [a + 1, b], [a + 1, b + 1], [a, b + 1]].map(([x, y]) => at(u0 + (u1 - u0)*x/nu, y/nv)); face([...p].reverse(), mat); if (inner !== null) face(p.map(([f, s, z, w]) => [f*.9 + .1, s*.94 - .1, z - .35, w]), inner); } };
  /** An end of cloth that flies to his left: from a point, so long, so wide; it sinks and grows narrow. */
  const ribbon = (from, long, wide, sink, back, mat, n = 9) => cloth((u, v) => [from[0] - back*v + (.5 - u)*wide*(1 - .45*v)*1.1, from[1] + long*v, from[2] - sink*v*v + (u - .5)*wide*(1 - .45*v)*1.1, v], 1, n, mat);
  for (const k of both) { on(k > 0 ? LEGS : RIGHT, EVERY); ovals(BLACK, [[0, .8, 1.6*k, 2.2, 1.2], [1.2, .6, 1.6*k, 1.8, 1.1]], 8); limb(BLACK, [.1, 1.6*k, 1], [0, 1.5*k, 7.4], 2, 2.7, 1, 0); }
  // the body, bound in dark cloth
  on(BODY, EVERY); ovals(PLATE, [[5.6, 0, 0, 1.8, 2.4], [7.6, 0, 0, 1.7, 2.2], [10, 0, 0, 2.1, 2.9], [11.8, 0, 0, 1.8, 2.7], [12.6, 0, 0, 1.3, 1.6]], 10); ovals(BLACK, [[7, 0, 0, 1.9, 2.4], [7.8, 0, 0, 1.9, 2.4]], 10);
  ovals(BLACK, [[12.4, 0, 0, 1.3, 1.4], [COLLAR, 0, 0, 1.1, 1.2]], 8); ovals(STONE, [[12.5, 0, 0, 1.9, 2.1], [13.4, 0, 0, 1.7, 1.9]], 10);
  // the scarf: a loop that hangs deeper in front, a long end and a short one
  { const loop = (z, d) => Array.from({length: 12}, (_, i) => { const g = 2*Math.PI*i/12; return [(2.4 + d)*Math.cos(g), (3.1 + d)*Math.sin(g), z - .6*Math.cos(g) + .3*Math.sin(g)]; }); skin([loop(10.4, .4), loop(11.2, .5), loop(12, -.2)], LIGHT); }
  on(WIND, EVERY); ribbon([-1.4, 2.4, 11.2], 7.4, 1.9, 1.7, .5, LIGHT); on(WIND, more); ribbon([-2, 1.6, 10.2], 4.4, 1.6, 2.4, 1.4, LIGHT, 6);
  // rank 1: a short wrap, open on his right
  on(WIND, all(SLIM)); cloth((u, v) => { const g = (-60 + 330*u)*rad, L = Math.max(0, Math.sin(g)); return [(1.7 + 1.3*v)*Math.cos(g) - .4*v, (2.4 + 1*v)*Math.sin(g) + 1.3*L*v*v, 11.4 - (6.2 - 1.6*L)*v, v*(.15 + .4*L)]; }, 14, 3, STONE);
  // the cloak: sewn on at the shoulders, from his left breast round the back to his right; the left side flies highest
  const cloak = (from, to, low, lift, out, back) => cloth((u, v) => { const g = (from + (to - from)*u)*rad, L = Math.max(0, Math.sin(g))**1.5, q = v**1.35; return [(1.8 + 1.2*v)*Math.cos(g) - back*q, (2.7 + .9*v)*Math.sin(g) + (1 + out*L)*q, 12.2 - (12.2 - low - lift*L)*v, v*(.25 + .75*L)]; }, 12, 5, STONE, BLACK);
  on(WIND, all(SPEARMAN)); cloak(45, 240, 2.4, 3.2, 3, .5);
  const arm = (k, elbow, hand, who, bone = BODY) => { on(bone, who); limb(PLATE, [.2, 2.7*k, 11], elbow, 2.1, 1.8, 0, .5); limb(STONE, elbow, cut(elbow, hand, .75), 1.8, 1.6, .5, .9); ball(BLACK, hand, .9, .9, .9); };
  arm(1, [-.2, 4, 8.6], [1.4, 3.4, 6.4], all(SLIM)); arm(-1, [-.2, -4, 8.6], [1.4, -3.4, 6.4], all(SLIM));
  arm(-1, [.4, -4.3, 8.8], [2.8, -5, 8], all(SPEARMAN), ARM); on(SPEAR, all(SPEARMAN)); limb(BLACK, [1.8, -5.6, .3], [2.8, -5.3, 4.6], 2.6, 1.5); limb(BLACK, [2.8, -5.3, 4.4], [3, -5.5, 15], 1.4, 1.2); limb(EDGE, [2.9, -5.4, 9.6], [2.9, -5.4, 10.6], 1.8, 1.8); limb(EDGE, [3, -5.5, 13.6], [3, -5.5, 15], 1.7, 1.7);
  // rank 3: a breastplate of three layers, like the rock
  on(BODY, all(ARMOUR)); for (const [z, a, b] of [[7.6, 2.2, 2.8], [8.9, 2.4, 3]]) ovals(STONE, [[z, 0, 0, a, b], [z + .9, 0, 0, a + .1, b + .1]], 10); for (const k of both) ovals(STONE, [[11, 0, 3.2*k, 1.3, 1], [11.7, 0, 3.1*k, 1.3, 1], [12.2, 0, 2.8*k, .8, .7]], 8, STONE);
  // strips of the old cloak fly from his belt, below the scarf
  on(WIND, all(ARMOUR)); [[[.8, 1.6, 7.4], 4.4, 2.2, 4.2, -.4], [[-.8, 2, 7.6], 5.8, 2.4, 3.6, .8]].forEach(([p, l, w, d, b], i) => ribbon(p, l, w, d, b, i ? STONE : PLATE, 7));
  // two short curved blades, held low and wide: black, the cutting edge pale
  for (const k of both) { const hand = k > 0 ? [3, 4.4, 5.6] : [2, -5, 7]; arm(k, [-.2, 4.5*k, 8.8], hand, all(ARMOUR), k > 0 ? AIMS : SWINGS); const pts = [[-.6, 0, 0], [.8, .5*k, -.4], [2.1, 1.3*k, -.4], [3.1, 2.6*k, .2], [3.4, 4.1*k, 1.3]].map(p => add(hand, k > 0 ? [p[0], p[1]*.9, p[2]*.7] : [p[0]*.75, p[1]*1.05, p[2]])); for (let q = 0; q < 4; q++) limb(BLACK, pts[q], pts[q + 1], [1.1, 1.6, 2, 1.8][q], [1.6, 2, 1.8, .7][q]); for (let q = 1; q < 4; q++) limb(EDGE, add(pts[q], [.6, -.1*k, -.3]), add(pts[q + 1], [.5, 0, -.2]), .9, .8); }
};
/** The guard of the white shell, dressed like the lady who speaks for them: a white gown, one skin that sweeps out of the ground and wraps round the body, with a train behind and a few folds like slits on one side. Dark gloves.
    The colour of the side has one place: the seam where the skin parts. It winds from the neck once round the body down to the hem.
    Rank 2 has a wide low collar of the same skin and a bow, for a harp is a bow with many strings.
    In rank 3 the gown is split in front over dark legs; a dark breastplate and smooth white shoulders. The bow stays. */
WARDROBE.shell = ({face, skin, ovals, limb, ball, plate, edge, strip, on}) => {
  const both = [1, -1], more = all(SPEARMAN, ARMOUR), N = 16;
  // the outline of the gown: [height, middle, half length, half width]
  const gown = [[.7, -1.1, 4.4, 4], [1.6, -.8, 3.4, 3.3], [3.2, -.4, 2.5, 2.7], [5.4, -.1, 1.9, 2.3], [7.8, 0, 1.5, 1.9], [9.6, .1, 1.9, 2.5], [11.2, .1, 2, 3], [12.3, 0, 1.5, 2.3], [13, 0, 1.1, 1.3]], ring = ([z, f, a, b]) => Array.from({length: N}, (_, i) => [f + a*Math.cos(2*Math.PI*i/N), b*Math.sin(2*Math.PI*i/N), z]);
  const folds = (k, i) => k < 4 && (i === 2 || i === 4) || k < 3 && i === 6 ? COAT : PEARL;
  const whole = 3;          // who wears the plain gown
  on(SKIRT, whole); ovals(BLACK, [[0, -1.1, 0, 4.6, 4.2], [.7, -1.1, 0, 4.6, 4.2]], N); skin(gown.slice(0, 5).map(ring), folds, PEARL, BLACK); on(BODY, whole); skin(gown.slice(4).map(ring), PEARL, PEARL, PEARL); on(BODY, EVERY);
  ovals(BLACK, [[12.6, 0, 0, 1.2, 1.3], [COLLAR, 0, 0, 1, 1.1]], 8);
  // the seam, once round the body
  const out = z => { let q = 0; while (q < gown.length - 2 && gown[q + 1][0] < z) q++; const [A, B] = [gown[q], gown[q + 1]], t = Math.min(1, Math.max(0, (z - A[0])/(B[0] - A[0]))); return A.map((v, n) => v + (B[n] - v)*t); }, seam = t => { const z = 12.6 - 11.4*t, a = (150 - 400*t)*rad, [, f, l, w] = out(z); return [f + Math.cos(a)*(l + .25), Math.sin(a)*(w + .25), z]; };
  for (let q = 0; q < 20; q++) { const a = seam(q/20), b = seam((q + 1)/20); on(a[2] < 7.8 ? SKIRT : BODY, EVERY); limb(LIGHT, a, b, 1.15, 1.15); }
  // slim arms in white sleeves, long dark gloves
  const arm = (k, elbow, hand, holds) => { const a = [0, 2.8*k, 11.2]; ball(PEARL, a, 1.1, 1, 1); if (holds) on(AIMS, more); limb(PEARL, a, elbow, 1.6, 1.4, 0, .5); limb(BLACK, elbow, hand, 1.5, 1.2, .5, 1); ball(BLACK, hand, .9, .9, .8); };
  on(BODY, all(SLIM)); arm(1, [-.4, 4.2, 8.8], [1.9, 2.4, 7.8]); arm(-1, [-.4, -4.2, 8.8], [1.9, -2.2, 7.6]);
  // from the second rank on a wide collar that stands out from the shoulders like the rim of a shell, higher on her left, dark below
  on(BODY, all(SPEARMAN)); { const rim = (d, z, up) => Array.from({length: 14}, (_, i) => { const a = 2*Math.PI*i/14; return [Math.cos(a)*d*.72, Math.sin(a)*d, z + up*Math.sin(a) - up*.5*Math.cos(a)]; }); skin([rim(2.2, 10.8, .3), rim(4, 11.8, 1.1)], BLACK, null, null); skin([rim(4, 11.8, 1.1), rim(4.1, 12.4, 1.1), rim(1.6, 12.4, .3)], PEARL, null, null); }
  const bent = (pts, mat, w) => { for (let q = 0; q + 1 < pts.length; q++) limb(mat, pts[q], pts[q + 1], w, w); };
  const bow = () => { arm(-1, [-.4, -4.2, 8.8], [1.9, -2.2, 7.6]); arm(1, [.6, 4.8, 9.2], [2.6, 7, 8.4], true); bent([[2.6, 5.2, 1.2], [2.6, 7.2, 4.4], [2.6, 7.4, 8.4], [2.6, 7.2, 12.4], [2.6, 5.2, 15.6]], BLACK, 1.2); limb(BLACK, [2.6, 5.2, 1.2], [2.6, 5.2, 15.6], .7, .7); };
  on(BODY, more); bow();
  // the gown from the hips back, open in front; the seam still runs round the waist and down its edge
  on(SKIRT, all(ARMOUR)); const rows = gown.slice(0, 5).map(ring); for (let q = 0; q + 1 < rows.length; q++) for (let v = 3; v < 13; v++) { const f = [rows[q][v], rows[q][v + 1], rows[q + 1][v + 1], rows[q + 1][v]], inner = f.map(([x, y, z]) => [x*.86, y*.86, z]); face(f, PEARL); face([...inner].reverse(), BLACK); if (!q) face([f[1], f[0], inner[0], inner[1]], BLACK); if (v === 3) face([f[0], f[3], inner[3], inner[0]], EDGE); if (v === 12) face([f[2], f[1], inner[1], inner[2]], EDGE); }
  for (const k of both) { on(k > 0 ? LEGS : RIGHT, all(ARMOUR)); ovals(BLACK, [[0, .8, 1.5*k, 2, 1.1], [1.2, .6, 1.5*k, 1.7, 1]], 8); limb(HULL, [.2, 1.5*k, .8], [.4, 1.4*k, 4.2], 1.7, 2, 1, .6); limb(HULL, [.4, 1.4*k, 4.2], [0, 1.2*k, 7.6], 2, 2.4, .6, 0); }
  on(BODY, all(ARMOUR)); ovals(HULL, [[7.2, 0, 0, 1.9, 2.3], [9.6, .1, 0, 2.2, 2.8], [11.6, .1, 0, 2.1, 2.9], [12.8, 0, 0, 1.4, 1.7]], 10);
  for (const k of both) { ovals(BLACK, [[10.4, 0, 3.2*k, 1.2, 1], [10.9, 0, 3.3*k, 1.6, 1.4]], 10); ovals(PEARL, [[10.9, 0, 3.3*k, 1.4, 1.2], [11.8, 0, 3.2*k, 1.5, 1.3], [12.6, 0, 2.9*k, .9, .8]], 10); }
};
/** The saucer monument has no people any more: these are the machines that keep the house, as they were told. No soldiers: nothing in their hands. Built like the house: a pale dish on a funnel, a slim drum with the light behind dark columns.
    Rank 1 is a column with a wide foot. Rank 2 has two low curved walls beside it that nobody holds. In rank 3 four walls climb around it like a stair. */
WARDROBE.saucer = ({face, skin, ovals, limb, ball, plate, edge, strip, on}) => {
  const {arc} = shapes(skin);
  // a hose with rings for a neck
  on(BODY, EVERY); ovals(BLACK, [[11.6, 0, 0, 1.2, 1.3], [COLLAR, 0, 0, 1.1, 1.2]], 8); ovals(COAT, [[13.4, 0, 0, 1.6, 1.7], [14.1, 0, 0, 1.6, 1.7]], 8);
  // the dish on its dark funnel
  const dish = (a, b) => { ovals(BLACK, [[8.4, 0, 0, 1.5, 1.8], [10.6, 0, 0, a*.9, b*.9], [11, 0, 0, a + .5, b + .5]]); ovals(STONE, [[11, 0, 0, a, b], [11.6, 0, 0, a, b], [12.6, 0, 0, 1.6, 1.9]]); };
  dish(2.8, 3.8);
  // the drum: light behind dark columns
  on(BODY, EVERY); ovals((k, i) => i % 2 ? BLACK : LIGHT, [[6, 0, 0, 1.6, 1.9], [8.6, 0, 0, 1.6, 1.9]], 12, BLACK);
  on(SKIRT, EVERY); ovals((k, i) => i % 3 === 1 ? COAT : STONE, [[1.4, 0, 0, 2.7, 3.2], [3.4, 0, 0, 2, 2.4], [6.1, 0, 0, 1.8, 2.2]], 12, STONE); ovals(BLACK, [[0, 0, 0, 3.1, 3.6], [1.4, 0, 0, 3.1, 3.6]]);
  /** A curved wall: dark inside, pale outside, the light along its upper edge. */
  const wall = (from, to, d, z0, z1, n = 3) => { arc(from, to, n, d, .9, z0, z1, BLACK); arc(from, to, n, d + .6, .9, z0 + .5, z1 - .9, STONE); arc(from, to, n, d + .4, .7, z1 - .9, z1 - .1, LIGHT); };
  on(BODY, all(SPEARMAN)); for (const a of [38, -104]) wall(a, a + 66, 5.8, .6, 4.8);
  on(BODY, all(ARMOUR)); for (let q = 0; q < 4; q++) { const a = -50 + q*84; wall(a, a + 72, 5.8, .6 + q*2.5, 4.2 + q*2.5); }
};
/** The three figures of a squad: forward, left, turned to the left. */
const PLACES = [[9.4, -5.2, -16], [-7.6, -9.4, -46], [-1, 12, 30]];
/** What a squad does. The seconds since it began go to the shader, which holds all the movement. */
const DO = {idle: 0, strike: 1, fall: 2, rise: 3, arrive: 4, rest: 5, wake: 6, gone: 7};

// ---------------------------------------------------------------- shaders
const MOVE = Planet.SCENE + `
layout(location=6) in vec3 iFoot; layout(location=7) in vec3 iAhead; layout(location=8) in vec3 iLeft;      // where he stands, his two directions in the world
layout(location=9) in vec4 iWho; layout(location=10) in vec4 iDo;    // phase, rank, owner, number in his squad;  what he does, seconds since it began, steps he has run, how much he runs
uniform float uBig;                                                  // from far away a squad is drawn a little larger
const float ROUND = 7., STEP = 2.44, DOWN = .25;                     // seconds from one stroke of the spear to the next; how far a foot reaches forward; how much of two steps it is on the ground
const float LEAN = .3;                                               // how far he leans forward for each unit of height
const vec3 HAND = vec3(${(3.2*F).toFixed(3)}, ${(-7.2*F).toFixed(3)}, ${(9.4*Z).toFixed(3)}), NECK = vec3(0., 0., ${(COLLAR*Z).toFixed(3)});
bool does(float what) { return abs(iDo.x - what) < .5; }
float calm() { return (1. - iDo.w)*(does(0.) ? 1. : 0.); }           // how much of the idle movement is left
float beat() { return mod(uTime + iWho.x*3.1, ROUND); }
/** The first of a squad lifts the spear, holds it, and lets it fall. */
float lift() { float c = beat(); return iWho.w > .5 ? 0. : smoothstep(.0, .55, c)*(1. - smoothstep(.85, .98, c))*calm(); }
/** After the stroke the three answer one after the other. */
float voice() { float c = beat() - 1. - iWho.w*.42; return c < 0. ? 0. : min(1., c*7.)*exp(-c*1.15)*calm(); }
float slow(float speed, float at) { return sin(uTime*speed + iWho.x*6.28 + iWho.w*2.1 + at); }
float between(float a, float b, float t) { return smoothstep(a, b, t); }
/** A foot: on the ground it stays where it is while he passes over it, then it swings forward. at: 0..1 of a step. Gives forward and up. */
vec2 foot(float at) { at = fract(at); if (at < DOWN) return vec2(STEP*(1. - 2.*at/DOWN), 0.); float u = (at - DOWN)/(1. - DOWN); return vec2(STEP*(2.*smoothstep(.1, 1., u) - 1.), sin(pow(u, .8)*3.1416)*2.3); }
/** Up and down with every step: low while a foot is on the ground, high while none is. */
float bound(float gait) { return .5 - .5*cos(12.566*(gait - .5*DOWN)); }
float turning() { return slow(.43, 0.)*slow(.27, 1.)*(iWho.w < .5 && iWho.y > 1.5 ? .16 : .5)*calm(); }
/** The spear leans forward by an angle about the hand. */
vec3 tipped(vec3 p, float a) { vec3 d = p - HAND; return HAND + vec3(d.x*cos(a) + d.z*sin(a), d.y, d.z*cos(a) - d.x*sin(a)); }
/** Draws back, thrusts, comes back: -1..1. */
float thrust() { if (!does(1.)) return 0.; float t = iDo.y - iWho.w*.09; return between(.3, .42, t)*(1. - between(.68, 1.15, t)) - .55*between(0., .24, t)*(1. - between(.3, .4, t)); }
float resting() { return does(5.) ? between(0., .55, iDo.y - iWho.w*.12) : does(6.) ? 1. - between(0., .4, iDo.y - iWho.w*.08) : 0.; }
float fallen() { return does(2.) ? max(0., iDo.y - iWho.w*.22) : 0.; }
float arrived() { return does(4.) ? iDo.y - iWho.w*.2 : 9.; }
/** Cloth in the wind. One wind blows over the whole planet, from the west and a little from the north, wherever a figure looks; when he runs, cloth trails behind him. */
vec3 downwind(vec3 p) { vec3 up = normalize(iFoot), east = normalize(cross(vec3(0., 1., 0.), up)), w = normalize(east*.94 - cross(up, east)*.34); w = normalize(mix(w, -iAhead, .75*iDo.w)); float c = dot(w, iLeft), s = -dot(w, iAhead); return vec3(c*p.x - s*p.y, s*p.x + c*p.y, p.z); }
/** Folds run along the cloth, the further from the seam the larger; gusts come and go. */
float fold(vec3 p) { return p.y*3.1 - p.x*1.1 + p.z*.5 - uTime*4.8 + iWho.w*2. + iWho.x*6.; }
vec3 flutter(vec3 p, float w) { float gust = .75 + .35*sin(uTime*1.1 + iWho.x*6.) + .2*sin(uTime*2.7 + iWho.w), f = fold(p); return vec3(.62*sin(f), .22*sin(f*.5) + .5*(gust - .75), .8*sin(f + 1.1) + .9*(gust - .75))*w*gust; }
vec3 pose(vec3 p, uint bone, float w) {
  vec3 wind = vec3(0.); if (bone == 7u) { vec3 f = flutter(p, w); p = downwind(p); wind = downwind(f); bone = 1u; }
  if (bone > 7u) bone = 1u;
  if (bone == 6u) return p;                                          // what stands on the ground beside him
  float high = clamp(p.z/3.4, 0., 1.), run = iDo.w, gait = iDo.z, hit = thrust(); vec3 q = p;
  if (bone == 0u || bone == 5u) {                                     // the feet
    vec2 f = foot(gait + (bone == 5u ? .5 : 0.))*run; if (bone == 5u) f.x += max(0., hit)*1.5; q += vec3(f.x, 0., f.y)*w + vec3(LEAN*p.z, 0., bound(gait)*1.1)*run*(1. - w);          // the leg hangs between the foot and the coat
  } else if (bone == 3u) {                                            // the spear: carried low, its points ahead, while he runs
    if (run > 0.) q = tipped(q, .95*run) + vec3(LEAN*HAND.z + .35*sin(6.283*gait), 0., bound(gait)*1.1 + .3)*run; q.z += lift()*1.7; if (hit != 0.) q = tipped(q, hit > 0. ? hit*1.36 : hit*.5) + vec3(hit*1.7, 0., 0.);
  } else {
    float turn = turning() + sin(6.283*gait)*.24*run, part = bone == 4u ? smoothstep(.8, 3.5, p.z) : 1.; turn *= part; q = vec3(cos(turn)*p.x - sin(turn)*p.y, sin(turn)*p.x + cos(turn)*p.y, p.z);          // the chest looks around, or turns against the steps
    q.y += slow(.62, 2.)*.46*high*calm() + cos(6.283*gait)*.12*run*high; q.x += slow(.41, 4.)*.22*high*calm() + run*LEAN*p.z + hit*(.35 + .16*p.z);          // the weight goes from one leg to the other; he leans into the run and into the thrust
    if (bone == 4u) { float hang = 1. - part; q.y += slow(.62, 1.1)*.34*hang*calm() ; q.x = q.x*(1. + .3*hang*run) - (1.5 + .5*bound(gait))*hang*run; q.z += hang*run*(1. + .7*bound(gait) - .25*p.x); }          // the hem flies behind him
    q.z += (slow(1.75, 0.)*.24*(calm() + .5*resting()) - .06 + voice()*.3)*part + run*bound(gait)*1.1;          // breath, and up and down with every step
    if (bone == 2u) { q = mix(q, p + vec3(run*(LEAN*HAND.z + .35*sin(6.283*gait)) + hit*1.7, 0., run*(bound(gait)*1.1 + .3) + lift()*1.7), w); }
  }
  float low = resting(); if (low > 0.) { if (bone != 3u) { q.z *= 1. - .2*low; q.xy *= 1. + .1*low*(1. - high*.6); q.x += .09*q.z*low; } }          // done for this turn: down on the knees, the head bowed
  if (does(3.)) { float t = iDo.y, down = between(0., .3, t)*(1. - between(.34, .5, t)), up = between(.34, .56, t)*(1. - between(.62, .86, t)); q.z = q.z*(1. - .2*down) + up*1.5; q.xy *= 1. + .1*down; }          // a new rank: crouch and leap
  float t = fallen(); if (t > 0.) {                                   // the coat falls empty, the spear tips over, and all of it sinks into the snow
    if (bone == 3u) { float a = 1.5*min(1., pow(max(0., t - .15)/.75, 2.)) - .12*sin(clamp((t - .9)*9., 0., 3.1416)); vec3 d = p - vec3(HAND.xy, 0.); q = vec3(HAND.xy, .15) + vec3(d.x, d.y*cos(a) - d.z*sin(a), max(0., d.z*cos(a) + d.y*sin(a))); }
    else { float k = pow(clamp((t - .12)/.62, 0., 1.), 1.6); q.z *= 1. - .93*k; q.xy *= 1. + .3*k*(1. - .5*high); q.x += .5*k*high; }
    q.z -= between(1.7, 2.4, t)*1.3;
  }
  float a = arrived(); if (a < 2.) { float k = between(.42, .95, a); q.z *= k; q.xy *= .35 + .65*k; }          // bought: the coat grows up to its head
  return q + wind*(1. - low)*(fallen() > 0. ? 0. : 1.);
}
/** Where the head sits: on the neck, but it falls later than the coat, and arrives before it. */
vec3 headPoint() {
  vec3 q = pose(NECK, 1u, 1.); q.x += max(0., thrust())*(iWho.y < 1.5 ? 2.6 : .5); q.z -= resting()*.75;
  float t = fallen(); if (t > 0.) { float f = max(0., t - .42), g = f < .5 ? 1. - 4.*f*f : f < .85 ? .16*(1. - pow((f - .675)/.175, 2.)) : 0.; q = mix(NECK, vec3(1.6, 0., .15), min(1., f*2.)); q.z = NECK.z*g + .1 - between(1.9, 2.5, t)*5.; }
  float a = arrived(); if (a < 2.) { q = NECK; q.z += 15.*pow(1. - clamp(a/.42, 0., 1.), 2.) + .7*sin(clamp((a - .42)*7., 0., 3.1416)); } return q;
}
float headSize() { float t = iDo.y; return 1. + max(0., thrust())*(iWho.y < 1.5 ? .22 : .1) + (does(3.) ? .2*between(.32, .5, t)*(1. - between(.7, 1., t)) : 0.); }
bool away() { return does(7.) || does(2.) && fallen() > 2.4 || arrived() < 0.; }
vec3 world(vec3 p) { return iFoot + (iAhead*p.x + iLeft*p.y + normalize(iFoot)*p.z)*uBig; }
vec4 drawn(vec3 p) { return uCam*vec4(leaning(p, normalize(iFoot)), 1.); }
vec2 pixel(vec4 q) { return (q.xy/q.w*.5 + .5)*uSize; }
/** He moves with the ground by whole pixels, so he does not crawl while the planet turns. */
vec2 settle() { vec2 at = pixel(drawn(iFoot)); return round(at) - at; }
bool gone() { vec3 up = normalize(iFoot); return dot(up, towards(iFoot)) < -.12 || dot(up, uSun) < uDusk + .05; }
`, BODY_IN = `
layout(location=0) in vec3 aPos; layout(location=1) in vec3 aMid; layout(location=2) in vec3 aNormal; layout(location=3) in vec4 aPart;      // aPart: material, bone, who has it, how much it follows the hand, or the foot
bool has() { return (uint(aPart.z + .5) >> uint(iWho.y - .5) & 1u) != 0u && !away() && (arrived() > .44); }
`;
const bodyV = MOVE + BODY_IN + `
uniform mat4 uSunCam; uniform sampler2D uDepth; flat out uint vTone;
float sunAt(vec3 p) { vec3 q = (uSunCam*vec4(p, 1.)).xyz*.5 + .5; int n = textureSize(uDepth, 0).x; return texelFetch(uDepth, clamp(ivec2(q.xy*float(n)), ivec2(0), ivec2(n - 1)), 0).r >= q.z ? 1. : 0.; }
void main() {
  if (!has() || gone()) { gl_Position = NOWHERE; return; }
  uint bone = uint(aPart.y + .5), mat = uint(aPart.x + .5), owner = uint(iWho.z + .5); vec3 up = normalize(iFoot), n = vec3(cos(turning())*aNormal.x - sin(turning())*aNormal.y, sin(turning())*aNormal.x + cos(turning())*aNormal.y, aNormal.z), N = normalize(iAhead*n.x + iLeft*n.y + up*n.z), t = towards(iFoot);
  bool open = sunAt(iFoot + up*7. + uSun*4.) + sunAt(iFoot + up*3. + uSun*5.) > .5;                    // whether he stands in the shadow of something else
  uvec4 M = uvec4[13](uvec4(NIGHT, SHADE, SHADE, SHADE), uvec4(SHADE, GLACIER, GLACIER, SNOW), uvec4(NIGHT), uvec4(3u + owner), uvec4(SNOW), uvec4(NIGHT, 8u, 8u, 8u), uvec4(8u, 8u, 8u, SHADE), uvec4(GLACIER, 10u, GLACIER, 10u), uvec4(9u, 10u, 10u, 11u), uvec4(8u, 9u, 8u, 9u), uvec4(8u, SHADE, SHADE, SHADE), uvec4(9u, 11u, 9u, 10u), uvec4(8u, 10u, 9u, 11u))[mat];
  vec3 side = normalize(cross(up, normalize(t - up*dot(t, up) - .15*(uUp - up*dot(uUp, up)))));       // the same rule as for the towers: which side of a wall is the black one
  bool lit = open && (n.z > .8 || dot(N, uSun) > .05); vTone = n.z > .3 ? (lit ? M.w : M.z) : mat == 3u ? M.x : n.z < -.3 ? NIGHT : dot(N, side) + .3*dot(N, uRight) > .1 ? M.y : M.x;
  if (bone == 7u && mat != 3u && mat != 2u) { float f = sin(fold(aMid)); vTone = f > .5 && lit ? 11u : f < -.3 ? 9u : lit ? 10u : 9u; if (mat == 6u) vTone = f > .5 ? 9u : 8u; }          // light and shade run along the cloth with its folds
  if (does(3.) && iDo.y > .33 && iDo.y < .62 || arrived() < .62) vTone = 3u + owner;                 // for a moment he is only light
  vec4 q = drawn(world(pose(aPos, bone, aPart.w))); q.xy += settle()/uSize*2.*q.w; gl_Position = q;
}`;
const toneF = Planet.HEAD + `flat in uint vTone; out uint oColour; void main() { oColour = vTone + TABLE; }`, tones = (table) => toneF.replace("TABLE", table + "u");
const bodyShadowV = MOVE + BODY_IN + `uniform mat4 uSunCam; void main() { gl_Position = has() ? uSunCam*vec4(world(pose(aPos, uint(aPart.y + .5), aPart.w)), 1.) : NOWHERE; }`;
/** The head: a disc in the colour of its side with one, two or three black lines of one pixel that follow the round. Drawn pixel by pixel, so it is a whole disc at every size, and never so small that the lines run together. */
const HEAD = 1.12, headV = MOVE + `
flat out vec2 vMid; flat out vec4 vHead; flat out vec2 vState;       // vHead: radius in pixels, rank, -, owner;  vState: 1 done, 2 fallen; 1 while it is only light
void main() {
  if (gone() || away()) { gl_Position = NOWHERE; return; }
  vec3 up = normalize(iFoot), neck = headPoint(); vec4 a = drawn(world(neck)), b = drawn(world(neck + vec3(0., 0., 1.))); vec2 low = pixel(a) + settle(), way = pixel(b) - pixel(a);
  float unit = uFocal/a.w, R = max(3.2, ${HEAD.toFixed(2)}*uBig*unit)*headSize(), t = fallen(), hover = sin(uTime*1.75 + iWho.x*6.28 + iWho.w*2.1 - .9)*.7*(calm() + .4*resting()) + .2 + voice()*1.2 + iDo.w*bound(iDo.z - .06)*.8;
  vMid = floor(low + way/unit*(R - 1. + (t > 0. ? 0. : hover))) + .5;          // from above it is as short as the neck below it
  vHead = vec4(R, iWho.y, 0., iWho.z); vState = vec2(t > .95 ? 2. : resting() > .6 ? 1. : 0., does(3.) && iDo.y > .33 && iDo.y < .62 ? 1. : 0.);
  vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1)*2. - 1.; vec4 z = uCam*vec4(leaning(world(neck), up) + towards(iFoot)*3., 1.); gl_Position = vec4((vMid + c*(R + 2.))/uSize*2. - 1., z.z/z.w, 1.);
}`;
const headF = Planet.HEAD + `
flat in vec2 vMid; flat in vec4 vHead; flat in vec2 vState; out uint oColour;
void main() {
  vec2 p = gl_FragCoord.xy - vMid; float R = vHead.x, n = vHead.y; uint owner = uint(vHead.w + .5); bool dead = vState.x > 1.5, done = vState.x > .5; 
  if (length(p) > R + .15) discard;
  float a = p.x + n - .5, tall = floor(sqrt(max(0., R*R - p.x*p.x)) - 1.); bool on = !dead && a > 0. && a < 2.*n - 1. && mod(a, 2.) < 1. && abs(p.y) <= max(1., tall) + .1;
  oColour = vState.y > .5 ? SNOW : dead ? SHADE : done ? (on ? 3u + owner : NIGHT) : on ? NIGHT : 3u + owner; if (!on || done || dead) oColour += 48u;          // done, only the lines still shine; its light goes out when he falls
}`;
const headShadowV = MOVE + `
uniform mat4 uSunCam; out vec2 vAt;
void main() { float R = ${HEAD.toFixed(2)}*uBig*headSize(); vec3 up = normalize(iFoot), side = normalize(cross(up, towards(iFoot)) + 1e-5), m = world(headPoint()) + up*R; vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1)*2. - 1.; vAt = c; gl_Position = away() ? NOWHERE : uSunCam*vec4(m + (side*c.x + up*c.y)*R, 1.); }`;
const headShadowF = Planet.HEAD + `in vec2 vAt; void main() { if (length(vAt) > 1.) discard; }`;
// the base of the keep, to judge the units beside it
const keepIn = Planet.SCENE + `layout(location=0) in vec3 aPos; layout(location=1) in vec3 aNormal; layout(location=2) in uvec4 aRamp; uniform vec3 uAt, uX, uY; uniform uint uOwner; vec3 at() { return uAt + uX*aPos.x + uY*aPos.y + normalize(uAt)*aPos.z; }`;
const keepV = keepIn + `flat out uint vTone; void main() { vec3 p = at(), up = normalize(uAt), t = towards(p), N = normalize(uX*aNormal.x + uY*aNormal.y + up*aNormal.z); if (dot(N, t) < 0.) N = -N; vec3 side = normalize(cross(up, t)); float z = dot(N, up);
  vTone = z > .8 ? aRamp.w : dot(N, side) > .1 ? aRamp.y : aRamp.x; if (vTone == 255u) vTone = 3u + uOwner; gl_Position = dot(up, towards(uAt)) < -.12 ? NOWHERE : uCam*vec4(p, 1.); }`;
const keepShadowV = keepIn + `uniform mat4 uSunCam; void main() { gl_Position = uSunCam*vec4(at(), 1.); }`;
const keepLineV = keepIn + `flat out uint vTone; void main() { vec3 p = at(); vTone = aRamp.x == 255u ? 3u + uOwner : aRamp.x; vec4 q = uCam*vec4(p, 1.), z = uCam*vec4(p + towards(p)*aNormal.x, 1.); gl_Position = dot(normalize(uAt), towards(uAt)) < -.12 ? NOWHERE : vec4(q.xy, z.z/z.w*q.w, q.w); }`;
const none = Planet.HEAD + "void main() {}";
Object.assign(Planet.SHADERS, {keep: [keepV, tones(32)], keepShadow: [keepShadowV, none], keepLine: [keepLineV, tones(32)], body: [bodyV, tones(48)], bodyShadow: [bodyShadowV, Planet.HEAD + "void main() {}"], head: [headV, headF], headShadow: [headShadowV, headShadowF]});

Object.assign(Planet, {figure: body, PLACES, DO, outfit: "sand", OUTFITS: {sand: {race: "fortress"}, shell: {race: "shell"}, tether: {race: "tether"}, saucer: {race: "saucer"}, keep: {race: "keep"}, basalt: {race: "basalt"}}});
})();
