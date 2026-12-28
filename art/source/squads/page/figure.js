// figure.js: the figure of a unit and all its movement. A unit is always three figures; the armour tells the rank, and so do one, two or three black lines on the head, a disc in the colour of the side that always turns to the player.
// Real solids in the scene: they stand in its depth, cast its shadows and are lit by its sun. All are drawn at once on the graphics card; the shader moves them.
(() => {
const Planet = globalThis.Planet, {sub, add, mul, norm} = Planet, F = .375, Z = .375/.8165, rad = Math.PI/180;          // units for a pixel of the main picture, on the ground and in height
const COAT = 0, SHELL = 1, BLACK = 2, LIGHT = 3, WHITE = 4;              // blue cloth, white plates, black, the light of the owner: only the colours of the game
const LEGS = 0, BODY = 1, ARM = 2, SPEAR = 3, SKIRT = 4, RIGHT = 5;      // what a part follows: the left foot, the chest, the hand at the spear, the spear, the hem of the coat, the right foot
// the figures: three armours
const SLIM = 0, SPEARMAN = 1, ARMOUR = 2, all = (...k) => k.reduce((a, b) => a | 1 << b, 0), EVERY = 7;
const COLLAR = 15.2;                                         // height of the neck's end, in pixels

// ---------------------------------------------------------------- the body, in pixels: forward, to his left, up
function body() {
  const out = [], polygons = body.polygons = []; let bone = LEGS, who = 0;
  const face = (pts, mat) => {
    polygons.push({tone: ["coat", "shell", "black", "light", "white"][mat], part: ["left foot", "chest", "arm", "spear", "hem", "right foot"][bone], ranks: [1, 2, 3].filter(k => who >> k - 1 & 1), points: pts.map(p => p.slice(0, 3).map(v => +v.toFixed(3))), ...(pts.some(p => p[3] !== undefined) && bone !== SPEAR ? {follows: pts.map(p => p[3] ?? 1)} : {})});
    const W = pts.map(p => [p[0]*F, p[1]*F, p[2]*Z]), n = [0, 0, 0]; W.forEach((a, i) => { const b = W[(i + 1) % W.length]; n[0] += (a[1] - b[1])*(a[2] + b[2]); n[1] += (a[2] - b[2])*(a[0] + b[0]); n[2] += (a[0] - b[0])*(a[1] + b[1]); });
    if (Math.hypot(...n) < 1e-7) return; const N = norm(n), mid = mul(W.reduce(add), 1/W.length); for (let i = 1; i + 1 < W.length; i++) for (const k of [0, i, i + 1]) out.push(...W[k], ...mid, ...N, mat, bone, who, pts[k][3] ?? 1);
  };
  const skin = (rings, mat, lid = mat, foot = mat) => { const n = rings[0].length; for (let k = 0; k + 1 < rings.length; k++) for (let i = 0; i < n; i++) { const j = (i + 1) % n; face([rings[k][i], rings[k][j], rings[k + 1][j], rings[k + 1][i]], typeof mat === "function" ? mat(k, i) : mat); } if (lid !== null) face(rings.at(-1), lid); if (foot !== null) face([...rings[0]].reverse(), foot); };
  /** Ovals over each other: [height, forward, left, half length, half width]. */
  const ovals = (mat, rings, n = 12, lid) => skin(rings.map(([z, f, s, a, b]) => Array.from({length: n}, (_, i) => [f + a*Math.cos(2*Math.PI*i/n), s + b*Math.sin(2*Math.PI*i/n), z])), mat, lid ?? mat);
  const ball = (mat, [f, s, z], a, b, h) => ovals(mat, [[-1, .55], [-.5, .92], [.35, 1], [.8, .72], [1, .4]].map(([u, w]) => [z + h*u, f, s, a*w, b*w]), 8);
  /** A round limb from a to b; wa, wb: how much each end follows the hand. */
  const limb = (mat, a, b, w = 2.4, v = w, wa = 1, wb = 1) => {
    const A = [a[0]*F, a[1]*F, a[2]*Z], B = [b[0]*F, b[1]*F, b[2]*Z], d = norm(sub(B, A)), r = Math.abs(d[2]) < .9 ? [0, 0, 1] : [1, 0, 0], u = norm(Planet.cross(d, r)), q = Planet.cross(d, u);
    skin([[A, w, wa], [B, v, wb]].map(([p, k, t]) => Array.from({length: 8}, (_, i) => { const x = 2*Math.PI*(i + .5)/8, c = add(p, add(mul(u, Math.cos(x)*k*F/2), mul(q, Math.sin(x)*k*F/2))); return [c[0]/F, c[1]/F, c[2]/Z, t]; })), mat);
  };
  const strip = (f, z0, g, z1, side) => { const w = .46, d = .5*side; skin([[[f + d, -w, z0], [f + d, w, z0], [f - d, w, z0], [f - d, -w, z0]], [[g + d, -w, z1], [g + d, w, z1], [g - d, w, z1], [g - d, -w, z1]]].map(r => side > 0 ? r : r.map(p => [p[0], -p[1], p[2]])), LIGHT); };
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
vec3 pose(vec3 p, uint bone, float w) {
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
  return q;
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
  uvec4 M = uvec4[5](uvec4(NIGHT, SHADE, SHADE, SHADE), uvec4(SHADE, GLACIER, GLACIER, SNOW), uvec4(NIGHT), uvec4(3u + owner), uvec4(SNOW))[mat];
  vec3 side = normalize(cross(up, normalize(t - up*dot(t, up) - .15*(uUp - up*dot(uUp, up)))));       // the same rule as for the towers: which side of a wall is the black one
  bool lit = open && (n.z > .8 || dot(N, uSun) > .05); vTone = n.z > .3 ? (lit ? M.w : M.z) : mat == 3u ? M.x : n.z < -.3 ? NIGHT : dot(N, side) + .3*dot(N, uRight) > .1 ? M.y : M.x;
  if (does(3.) && iDo.y > .33 && iDo.y < .62 || arrived() < .62) vTone = 3u + owner;                 // for a moment he is only light
  vec4 q = drawn(world(pose(aPos, bone, aPart.w))); q.xy += settle()/uSize*2.*q.w; gl_Position = q;
}`;
const toneF = Planet.HEAD + `flat in uint vTone; out uint oColour; void main() { oColour = vTone; }`;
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
  vec2 p = gl_FragCoord.xy - vMid; float R = vHead.x, n = vHead.y; uint owner = uint(vHead.w + .5); bool dead = vState.x > 1.5, done = vState.x > .5; if (length(p) > R + .15) discard;
  float a = p.x + n - .5, tall = floor(sqrt(max(0., R*R - p.x*p.x)) - 1.); bool on = !dead && a > 0. && a < 2.*n - 1. && mod(a, 2.) < 1. && abs(p.y) <= max(1., tall) + .1;
  oColour = vState.y > .5 ? SNOW : dead ? SHADE : done ? (on ? 3u + owner : NIGHT) : on ? NIGHT : 3u + owner;          // done, only the lines still shine; its light goes out when he falls
}`;
const headShadowV = MOVE + `
uniform mat4 uSunCam; out vec2 vAt;
void main() { float R = ${HEAD.toFixed(2)}*uBig*headSize(); vec3 up = normalize(iFoot), side = normalize(cross(up, towards(iFoot)) + 1e-5), m = world(headPoint()) + up*R; vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1)*2. - 1.; vAt = c; gl_Position = away() ? NOWHERE : uSunCam*vec4(m + (side*c.x + up*c.y)*R, 1.); }`;
const headShadowF = Planet.HEAD + `in vec2 vAt; void main() { if (length(vAt) > 1.) discard; }`;
Object.assign(Planet.SHADERS, {body: [bodyV, toneF], bodyShadow: [bodyShadowV, Planet.HEAD + "void main() {}"], head: [headV, headF], headShadow: [headShadowV, headShadowF]});

Object.assign(Planet, {figure: body, PLACES, DO});
})();
