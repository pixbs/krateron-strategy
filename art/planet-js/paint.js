// paint.js: the shaders. They repeat the drawing steps of the tile kit: every top and every wall gets one flat tone, every line exactly one pixel, and only palette colours come out.
(() => {
const Planet = globalThis.Planet;
const HEAD = `#version 300 es
precision highp float; precision highp int; precision highp sampler2D; precision highp usampler2D; precision highp sampler2DShadow;
const uint NIGHT = 0u, SHADE = 1u, GLACIER = 2u, SNOW = 3u, FACTION = 4u;
const uint MAST = ${Planet.MATS.mast.id}u, BOX = ${Planet.MATS.box.id}u, SEAL = ${Planet.MATS.seal.id}u;
uint nibble(uint v, int i) { return (v >> uint(4*i)) & 15u; }
`;

// ---------------------------------------------------------------- what vertex shaders share: the camera, the tile under a vertex, near or far
const SCENE = HEAD + `
uniform mat4 uCam; uniform float uR; uniform vec4 uEye; uniform vec3 uRight, uUp, uToward, uSun; uniform vec2 uSize; uniform float uFocal, uTime, uGlow, uUpright, uDusk;      // uDusk: how low the sun stands where the night side begins
uniform sampler2D uTiles;                                            // a column for each tile: up and owner; middle of its ground, and 1 if it is drawn for near
vec3 towards(vec3 p) { return uEye.w > .5 ? normalize(uEye.xyz - p) : uToward; }
vec3 upOf(uint tile) { return texelFetch(uTiles, ivec2(tile, 0), 0).xyz; }
bool nearly(uint tile) { return texelFetch(uTiles, ivec2(tile, 1), 0).w > .5; }
/** So far along the ground a point goes for every unit of its height, before it is drawn. Seen steeply from above, towers and cliffs would only show their tops. So every height is drawn at least .8 of its length up the screen, as in the maps
    of old games: that is what the approved picture shows in its middle, where nothing changes; from far away cliffs a little more. There heights also lean less to the side (uUpright), or towers would lie on the rim like cranes. */
vec3 aslant(vec3 p, bool deep) {
  vec3 n = normalize(p); float u = dot(n, uUp), steep = smoothstep(.15, .5, dot(n, towards(p)));
  float rise = max(0., (deep ? mix(.8, 1.15, uUpright/.75) : .8) - u)*(deep ? steep : mix(steep, 1., uUpright)), aside = deep ? 0. : -dot(n, uRight)*uUpright*1.3;
  vec3 shift = uUp*rise + uRight*aside; return shift - uToward*dot(shift, n)/max(.25, dot(n, uToward));      // along the ground, so that nothing low comes to lie before something high
}
/** What is left of a height: from far away less towards the rim, and nothing on the night side, whose rim is smooth. */
float standing(vec3 p) { vec3 n = normalize(p); return min(1. - uUpright/.75*mix(.65*(1. - clamp((98. - uR)/50., 0., 1.)), 0., smoothstep(.1, .5, dot(n, towards(p)))), smoothstep(uDusk, uDusk + .12, dot(n, uSun))); }
/** Where a point is drawn. */
vec3 leaning(vec3 p, vec3 up) {
  if (uEye.w < .5) return p; float high = dot(p, up) - uR; if (high > 0.) { float left = high*standing(p); p -= up*(high - left); high = left; } return p + high*aslant(p, high < 0.);
}
/** The whole number of pixels for a place in the picture, counted from the middle of its tile: so all that a tile carries moves together and keeps its shape while the planet turns. */
vec2 whole(vec2 at, uint tile) { vec4 q = uCam*vec4(texelFetch(uTiles, ivec2(tile, 1), 0).xyz, 1.); vec2 mid = (q.xy/q.w*.5 + .5)*uSize; return round(mid) + round(at - mid); }
/** The direction of the ground that lies behind a point in the picture: a tower that leans over the night side is dark there, too. */
vec3 ground(vec3 p) { vec3 ray = normalize(p - uEye.xyz); float s = -dot(uEye.xyz, ray), d = uR*uR - dot(uEye.xyz, uEye.xyz) + s*s; return normalize(uEye.xyz + ray*(d > 0. ? s - sqrt(d) : s)); }
bool hidden(uint flags, bool fine) { return (flags & (fine ? 8u : 4u)) != 0u; }
const vec4 NOWHERE = vec4(2., 2., 2., 1.);
`;

const shadowV = SCENE + `
layout(location=0) in vec3 aPos; layout(location=3) in uvec2 aLook; layout(location=4) in uvec2 aNum;
uniform mat4 uSunCam; uniform uvec4 uMats[64];
void main() { gl_Position = hidden(aLook.y, nearly(aNum.y)) || (uMats[aLook.x].w & 192u) != 0u ? NOWHERE : uSunCam*vec4(aPos, 1.); }`;          // needles cast no shadow: on the snow beside a wood it would be a row of teeth
const shadowF = HEAD + `void main() {}`;

// ---------------------------------------------------------------- solid faces: what each pixel shows
const solidV = SCENE + `
layout(location=0) in vec3 aPos; layout(location=1) in vec3 aMid; layout(location=2) in vec3 aNormal; layout(location=3) in uvec2 aLook; layout(location=4) in uvec2 aNum; layout(location=5) in float aHigh;
uniform mat4 uSunCam; uniform uvec4 uMats[64]; uniform sampler2D uDepth;      // the shadow map as plain numbers: comparing samplers in this step fail on some graphics drivers
flat out uvec4 vLook; flat out vec3 vNormal; out vec3 vPos; out float vHigh;
float sunAt(vec3 p) { vec3 q = (uSunCam*vec4(p, 1.)).xyz*.5 + .5; int n = textureSize(uDepth, 0).x; return texelFetch(uDepth, clamp(ivec2(q.xy*float(n)), ivec2(0), ivec2(n - 1)), 0).r >= q.z ? 1. : 0.; }
/** The slow swell of the sea: 0..1, a few long waves that travel over the planet. */
float swell(vec3 p) { return .5 + .5*sin(dot(p, vec3(.061, .043, .052)) + uTime*.21 + 2.*sin(dot(p, vec3(-.031, .057, .024)) - uTime*.08)); }
/** Pixels for a unit in the middle of the screen: 1.8 where the near drawing starts, 2.67 in the main picture. */
float nearness() { float a = dot(uEye.xyz, uToward); return uEye.w > .5 ? uFocal/(a - sqrt(a*a - dot(uEye.xyz, uEye.xyz) + uR*uR)) : 2.67; }
/** How high a needle of a wood is drawn, as a part of its own height h; f: how steeply the ground is seen. Near it is as the kit has it, and longer where one looks down on it, or it would be a stump. In the first near pictures the giants are still
    longer than that, and the lowest needles (up to 8 pixels, 4.5 units) are missing: a needle never gets thinner, so with all of them a wood would be too dense there. They come up one after the other on the way down. From far away all needles up to
    11 pixels are gone and the others longer, the giants most of all. Towards the rim of the planet they shrink, or a wood would stand on it like a crown. */
float risen(float h, float f, bool fine) {
  float least = fine ? mix(4.9, 3.5, clamp((nearness() - 1.92)/.28, 0., 1.)) - .5*fract(dot(aMid, vec3(12.99, 78.23, 37.72))) : 6.05, dusk = smoothstep(uDusk, uDusk + .12, dot(normalize(aMid), uSun)); if (h < least) return 0.;
  return (fine ? 1. + .4*smoothstep(.6, .95, f) + uUpright/.75*max(0., .0825*h - .5) : .81 + .0825*h)*min(1. - mix(fine ? uUpright*.6 : .85, 0., smoothstep(.1, .55, f)), dusk);
}
/** Places a corner of a needle; aMid lies .8 under its point. A needle stands upright on the screen on every side of the planet, black on its left and blue on its right, and on whole pixels: the line between its two halves falls between two pixels, and its
    point has always the same height within one. So each one is drawn like the next. Its width in pixels is always about that of the main picture, and its white tip never gets larger than there. note: see Planet.woods.
    Close up a bundle keeps its shape as well: its needles stand in whole steps of pixels beside the first one, whatever way north is, so none covers the black side of another. */
void needle(vec3 up, vec3 N, bool lit, uint note, bool fine) {
  float h = dot(aMid, up) - (uR - .8), f = dot(towards(aMid), up), high = risen(h, f, fine); vec2 seat = fine ? vec2(float((note >> 8) % 5u) - 2., float((note >> 8)/5u) - 3.) : vec2(0.);          // seat: so many times three pixels to the right, and pixels down
  vec3 east = normalize(vec3(up.z + 1e-6, 0., -up.x)), right = normalize(uRight - up*dot(uRight, up)), first = aMid - up*(h - .8) - east*seat.x*1.125 - cross(east, up)*seat.y*.65, foot = first + right*seat.x*1.125 + cross(right, up)*seat.y*.65;
  vec3 one = uEye.w < .5 ? up : up + aslant(foot, false); vec4 start = uCam*vec4(first, 1.), low = uCam*vec4(foot, 1.), end = uCam*vec4(foot + one*h*high, 1.);          // one: where a unit of height is drawn
  float scale = uFocal/low.w*.375, unit = length((end.xy/end.w - low.xy/low.w)*uSize)*.5/max(.1, h*high);      // scale: as a part of the main picture; unit: pixels for a unit of height, there 2.18
  float u = dot(aPos - aMid, cross(up, N))/.375, z = dot(aPos - aMid, up) + h - .8, drawn = z < .01 ? 0. : h*high - (h - z)*(fine ? min(high, 2.18/unit) : high);
  vec4 q = uCam*vec4(foot + one*drawn + towards(foot)*seat.x*.45, 1.);                                        // the further right the nearer, so that the right one always stands before the left one
  vec2 at = (vec2(start.x/start.w, end.y/end.w)*.5 + .5)*uSize, on = whole(at - vec2(0., .67), vLook.z & 1023u); on.x += seat.x*round(3.*max(1., scale)) + sign(u)*round(abs(u)*clamp(scale, 1. + uUpright*.15, 1.12));
  gl_Position = h*high*scale < 2.1 ? NOWHERE : vec4((on.x/uSize.x*2. - 1.)*q.w, q.y + (on.y + .67 - at.y)/uSize.y*2.*q.w, q.zw);                    // one that is less than five pixels high would only be dirt
  // The tip is white, but blue as a whole in a cast shadow, and before white ground, where it would lose its outline. Towards the horizon and from far away only the giants keep their white, or there would be more white specks than wood; and where the
  // ground lies behind the horizon none does, as only the tip would be seen
  if (nibble(uMats[aLook.x].x, 3) != SNOW) return;
  vec3 p = foot + one*(h*high - 1.), t = towards(p); float far = length(cross(up, p - t*(dot(p, up) - uR)/max(.05, dot(t, up)) - foot))*8. - float(note & 255u);          // so far behind the edge of the snow lies the ground that its tip covers
  if (!lit || fine && f < -.05 || h < (fine ? mix(3., 9., smoothstep(.45, .12, f)) : 9.) || far > 0. && far < 142.) vLook.x = vLook.x & ~7u | SHADE;
}
void main() {
  uint mat = aLook.x, flags = aLook.y, tile = aNum.y; uvec4 M = uMats[mat]; bool fine = nearly(tile);
  vec3 up = texelFetch(uTiles, ivec2(tile, 0), 0).xyz, t = towards(aMid), N = normalize(aNormal);
  vec3 front = normalize(t - up*dot(t, up) - .15*(uUp - up*dot(uUp, up))), side = cross(up, front);      // along the ground: towards the viewer, and to the right as seen from there
  float nz = dot(N, up), ndl = dot(N, uSun); float turned = dot(N, side) + .3*dot(N, uRight) - .1; bool right = turned > 0.;          // so towers keep their stripes on every side of the planet
  if (abs(turned) < .32) right = fract(floor(dot(aMid, cross(up, N))/2.)*.5) > .25;                       // walls that face the viewer: every other column, about two units wide
  uint face = nz > .8 ? 0u : nz < -.3 ? 3u : nz <= .3 ? 1u : 2u;      // top, wall, slope, underside
  float ppu = uEye.w > .5 ? uFocal/distance(uEye.xyz, texelFetch(uTiles, ivec2(tile, 1), 0).xyz) : 2.67;
  bool small = ppu < 2.3, box = mat == BOX || mat == SEAL, white = small && !box && (M.w & 10u) == 10u;           // small: no room for a rim of snow around the owner's roof, so the roof is white and its box keeps its 4 x 2 pixels
  bool soft = (M.w & 1u) != 0u, rim = (M.w & 2u) != 0u && ((M.w & 8u) != 0u ? !small : dot(t, normalize(aMid)) > (fine ? .2 : .45)), loose = (M.w & 4u) != 0u, emits = (M.w & 8u) != 0u && !white, sway = (M.w & 16u) != 0u;
  // a top is in light if most points around its middle are
  float sun = 0.; vec3 a = normalize(cross(N, abs(N.y) < .9 ? vec3(0, 1, 0) : vec3(1, 0, 0))), b = cross(N, a), o = aMid + N*.22;
  bool wild = (M.w & 64u) != 0u; if (wild || face != 1u && face != 3u && ndl > -.2) sun = (sunAt(o) + sunAt(o + a*.45) + sunAt(o - a*.45) + sunAt(o + b*.45) + sunAt(o - b*.45))/5.;
  bool lit = sun > .5 && ndl > .1;
  uint tone = white ? SNOW : small && emits ? FACTION : face == 0u ? nibble(M.x, lit ? 3 : 2) : face == 1u ? nibble(M.x, right ? 1 : 0) : NIGHT;
  if (face == 2u) {                                                  // slopes are wholly in light if they look towards the sun
    lit = sun > .5 && dot(N, front*.743 + (uRight - up*dot(uRight, up))*.669) > .5*sqrt(max(0., 1. - nz*nz)); tone = nibble(M.x, lit ? 3 : 2);
  }
  if (sway && face == 0u && uGlow > 0. && fract(float(aNum.x)*.618) < .34 && swell(aMid + fract(float(aNum.x)*.618)*41.) > .97) tone = nibble(M.x, 0);
  bool flatTop = face == 0u && !loose && (!emits || rim);
  bool shows = flatTop && (flags & 1u) != 0u && fine && dot(t, normalize(aMid)) > .3 && (dot(t, up) < .93 || aHigh < 256.);      // towards the horizon joints would lie closer than two pixels; roofs from steeply above are plain plates
  if (shows && (flags & 2u) != 0u && dot(t, up) < .9) {               // paving shows its joints only before the middle of the tile
    vec3 m = texelFetch(uTiles, ivec2(tile, 1), 0).xyz; shows = dot(aMid - m, normalize(t - up*dot(t, up))) > .5;
  }
  bool hot = emits && face == 1u, dark = face == 1u && !loose && !emits;
  vLook = uvec4(32768u | tone | face << 3 | uint(lit) << 5 | uint(shows) << 6 | uint(flatTop) << 7 | uint(flatTop && soft) << 8 | uint(flatTop && rim) << 9 | uint(emits) << 10
    | uint(loose) << 11 | uint(fine) << 12 | uint(hot) << 13 | uint(dark || (flags & 16u) != 0u) << 14, aNum.x, tile | mat << 10, 0u);
  vNormal = N; vPos = aPos; vHigh = aHigh/512.; if (wild) { needle(up, N, sun > .5, aNum.x, fine); return; }
  vec3 spot = aPos; if (box && small) { vec3 d = aPos - aMid; spot = aMid + (side*dot(d, side) + front*dot(d, front)*min(1.7, .585/max(.1, dot(t, up))))*2.67/ppu; }
  vec3 seen = leaning(spot, up); gl_Position = hidden(flags, fine) || mat == SEAL && !small ? NOWHERE : uCam*vec4(seen, 1.);
  if (face == 0u && vHigh > -2.996 && vHigh < -2.3) { vec4 q = uCam*vec4(seen + t*.35, 1.); gl_Position.z = q.z/q.w*gl_Position.w; }      // ice lies on the water, however both lean
}`;
const solidF = HEAD + `
flat in uvec4 vLook; flat in vec3 vNormal; in vec3 vPos; in float vHigh; out uvec4 oLook;
uniform mat4 uSunCam; uniform vec3 uSun; uniform sampler2DShadow uShade; uniform uvec4 uMats[64];
void main() {
  uint look = vLook.x;
  if ((look & 256u) != 0u) {                                         // open ground: cast shadows keep their shape
    vec4 q = uSunCam*vec4(vPos + vNormal*.18, 1.); bool lit = dot(vNormal, uSun) > .1 && textureLod(uShade, q.xyz*.5 + .5, 0.) > .5;
    look = (look & ~39u) | (lit ? 32u : 0u) | nibble(uMats[vLook.z >> 10].x, lit ? 3 : 2);
  }
  oLook = uvec4(look, vLook.y, uint(clamp(vHigh + 64., 0., 255.)*256.), vLook.z);
}`;

// ---------------------------------------------------------------- steps over the whole picture. They read what each pixel shows:
// x: tone 0-2 | face 3-4 | in light 5 | joints 6 | flat top 7 | ground 8 | rim 9 | light 10 | loose 11 | near 12 | hot 13 | dark wall or inner joints 14 | something 15;  y: number;  z: height;  w: tile 0-9, material 10-15
const quadV = `#version 300 es
void main() { gl_Position = vec4(gl_VertexID == 1 ? 3. : -1., gl_VertexID == 2 ? 3. : -1., 0., 1.); }`;
const LOOK = HEAD + `
uniform usampler2D uLook; uniform uvec4 uMats[64]; uniform ivec2 uSize; uniform float uTime, uGlow;
uvec4 look(ivec2 p) { return any(lessThan(p, ivec2(0))) || any(greaterThanEqual(p, uSize)) ? uvec4(0u) : texelFetch(uLook, p, 0); }
bool has(uvec4 l, uint bit) { return (l.x & (1u << bit)) != 0u; }
uint face(uvec4 l) { return (l.x >> 3) & 3u; }
float high(uvec4 l) { return float(l.z)/256. - 64.; }
const ivec2 L = ivec2(-1, 0), R = ivec2(1, 0), U = ivec2(0, 1), D = ivec2(0, -1);
`;
/** Shadows on open ground without single pixels and teeth, and the light that the great fault throws on the rock beside it. Gives tone | in light << 3. */
const tonesF = LOOK + `
out uint oTone;
void main() {
  ivec2 p = ivec2(gl_FragCoord.xy); uvec4 l = look(p); if (l.x == 0u) { oTone = GLACIER; return; }
  uint tone = l.x & 7u; bool lit = has(l, 5u);
  if (has(l, 8u)) {
    int v = 0; uvec4 n[4] = uvec4[4](look(p + L), look(p + R), look(p + U), look(p + D));
    for (int i = 0; i < 4; i++) if (has(n[i], 8u)) v += has(n[i], 5u) ? 1 : -1;
    if (abs(v) >= 3) { lit = v > 0; tone = nibble(uMats[l.w >> 10].x, lit ? 3 : 2); }
  }
  if (face(l) == 1u && has(l, 14u) && !has(l, 11u)) {
    bool one = has(look(p + L), 13u) || has(look(p + R), 13u), two = has(look(p + 2*L), 13u) || has(look(p + 2*R), 13u);
    if (one || (two && high(l) < 4.4 + uGlow*1.6*sin(uTime*1.3))) tone = SHADE;
  }
  oTone = tone | uint(lit) << 3;
}`;
/** Joints between tops, the line where a higher top meets white below it, rims. Gives tone | plain tone << 3 | edge << 6. */
const inkF = LOOK + `
uniform usampler2D uTone; out uint oTone;
struct Spot { uvec4 l; uint tone; bool lit; };
Spot spot(ivec2 p) { Spot s; s.l = look(p); uint t = s.l.x == 0u ? 0u : texelFetch(uTone, p, 0).x; s.tone = t & 7u; s.lit = (t & 8u) != 0u; return s; }
uint ink; bool edge = false;
void joint(Spot a, Spot b) {
  if (!has(a.l, 7u) || !has(b.l, 7u) || a.l.y == b.l.y || abs(high(a.l) - high(b.l)) >= .3) return;
  bool sa = has(a.l, 6u), sb = has(b.l, 6u); if (!(sa || sb) || (!(sa && sb) && (has(a.l, 14u) || has(b.l, 14u)))) return;
  uint m = (b.tone == SNOW || a.tone != SNOW ? b.l.w : a.l.w) >> 10; ink = nibble(uMats[m].y, b.lit ? 0 : 1);
}
void border(Spot n, Spot b) {
  float d = high(n.l) - high(b.l); bool fine = has(b.l, 12u);
  if (has(n.l, 7u) && has(b.l, 7u) && b.tone == SNOW && d >= (fine ? .3 : 1.6)) { edge = true; ink = fine && d > 1.6 ? SHADE : GLACIER; }
}
bool same(uvec4 a, uvec4 b) { return has(a, 9u) && a.y == b.y; }
bool within(ivec2 p, uvec4 c) { return same(look(p), c) && same(look(p + L), c) && same(look(p + R), c) && same(look(p + U), c) && same(look(p + D), c); }
void main() {
  ivec2 p = ivec2(gl_FragCoord.xy); Spot c = spot(p); ink = c.tone; if (c.l.x == 0u) { oTone = GLACIER; return; }
  Spot l = spot(p + L), r = spot(p + R), u = spot(p + U), d = spot(p + D);
  joint(l, c); border(l, c); border(r, c); joint(u, c); border(u, c); border(d, c);
  if (has(c.l, 9u)) {
    bool lights = has(c.l, 10u), beside = same(l.l, c.l) && same(r.l, c.l), inside = beside && same(u.l, c.l) && same(d.l, c.l);
    if (inside && !lights && !within(p + L, c.l) && !within(p + R, c.l)) inside = false;                     // no single pixel at the tip of a pan
    if (lights && beside && !inside) {                                         // a roof of the owner that shows little of itself does without its rim above and below
      int n = 1; for (int i = 1; i < 4; i++) { if (same(look(p + U*i), c.l)) n++; else break; } for (int i = 1; i < 4; i++) { if (same(look(p + D*i), c.l)) n++; else break; }
      inside = n < 4;
    }
    uint pale = nibble(uMats[c.l.w >> 10].z, c.lit ? 0 : 1); ink = inside || !has(c.l, 12u) ? c.tone : pale;
    if (!has(c.l, 12u) && !lights && ((has(l.l, 9u) && l.l.y != c.l.y) || (has(u.l, 9u) && u.l.y != c.l.y))) ink = pale;          // from far away one line between two pans
  }
  oTone = ink | c.tone << 3 | uint(edge) << 6;
}`;
/** Straight roof corners, no single pixels, and the sky. Gives the number of a palette colour; 4 to 7 are the owners. */
const finishF = LOOK + (Planet.AIR || `
uint air(float height, vec3 where, ivec2 p, float ppu) { return height*ppu > 7. && height*ppu <= 8. ? SNOW : GLACIER; }
`) + `
uniform usampler2D uTone; uniform sampler2D uTiles; uniform vec4 uEye; uniform vec3 uRight, uUp, uToward; uniform float uFocal, uShift, uDusk; out uint oColour;
uint tone(ivec2 p) { return texelFetch(uTone, p, 0).x & 7u; }
bool roof(uvec4 a, uvec4 b) { return has(a, 7u) && !has(a, 8u) && a.y == b.y; }
void main() {
  ivec2 p = ivec2(gl_FragCoord.xy); uvec4 l = look(p);
  vec2 q = gl_FragCoord.xy - vec2(uSize)*.5 - vec2(0., uShift); vec3 ray = normalize(uRight*q.x + uUp*q.y - uToward*uFocal); float s = -dot(uEye.xyz, ray); vec3 near = uEye.xyz + ray*s;
  if (l.x == 0u) {
    if (uEye.w < .5) { oColour = GLACIER; return; }
    oColour = air(length(near) - uR, normalize(near), p, uFocal/max(1., s*dot(ray, -uToward))); return;
  }
  uint c = tone(p); uvec4 u = look(p + U), d = look(p + D);
  if (has(l, 7u) && !has(l, 8u) && p.y > 0 && p.y < uSize.y - 1 && !roof(look(p + L), l) && !roof(look(p + R), l) && u.x != 0u && d.x != 0u) c = roof(d, l) || tone(p + D) == FACTION ? tone(p + U) : tone(p + D);   // the corner of a roof caught a single pixel of a row
  else if (roof(look(p + D), look(p + D)) && (texelFetch(uTone, p, 0).x & 64u) != 0u) {                                                                // ... then the line around it runs straight on
    uvec4 n = d; if (!roof(look(p + D + L), n) && !roof(look(p + D + R), n) && roof(look(p + D + D), n)) c = (texelFetch(uTone, p, 0).x >> 3) & 7u;
  }
  if (!has(l, 12u) && face(l) == 1u && !has(l, 10u) && has(u, 7u) && has(d, 7u) && abs(high(u) - high(d)) < 1.3) c = tone(p + D);                      // from far away a low step is a row of dots
  if (!has(l, 12u) && has(l, 8u) && c != SHADE) {                     // from far away open ground or water one pixel wide between two blue areas would be a row of dots
    if ((tone(p + L) == SHADE && tone(p + R) == SHADE) || (tone(p + U) == SHADE && tone(p + D) == SHADE)) c = SHADE;
  }
  if (has(l, 11u)) {                                                 // single pixels of what grows
    uint a = tone(p + U), b = tone(p + D); bool alone = c != a && c != b && c != tone(p + L) && c != tone(p + R) && c != tone(p + U + L) && c != tone(p + U + R) && c != tone(p + D + L) && c != tone(p + D + R);
    if (alone && u.x != 0u && d.x != 0u) c = b;
  }
  if (c == GLACIER && face(l) == 0u && !has(l, 5u)) {                // a top in the shade has the colour of the sky; one that stands before the sky turns blue, or it would look like a hole
    ivec2 way[4] = ivec2[4](L, R, U, D); bool sky = false;
    for (int k = 0; k < 4; k++) for (int i = 1; i < 5; i++) { uvec4 n = look(p + way[k]*i); if (n.x == 0u) sky = true; if (n.x == 0u || n.y != l.y) break; }
    if (sky) c = SHADE;
  }
  if (uEye.w > .5) {                                                  // from far away the night side is one calm crescent; when the eye comes near it draws back behind the rim
    float d = uR*uR - dot(near, near); if (dot(normalize(d > 0. ? near - ray*sqrt(d) : near), uSun) < uDusk + (c == SNOW ? .06 : 0.)) c = SHADE;      // land that ends there goes a little earlier, or it would leave white scratches
  }
  if (c == FACTION) { float o = texelFetch(uTiles, ivec2(l.w & 1023u, 0), 0).w; c = o > .5 ? 3u + uint(o + .5) : GLACIER; }
  oColour = c;
}`;

// ---------------------------------------------------------------- lines and windows: exactly one pixel wide, over everything that does not hide them
const lineV = SCENE + `
layout(location=0) in vec3 aPos; layout(location=1) in vec4 aHow; layout(location=2) in uvec4 aLook; layout(location=3) in vec3 aWall;      // aHow: along the line, hide, pixels down, the least art pixels per unit;  aLook: tile, tone or 7 + owner, flags, flow;  aWall: the way its wall looks, or 0
flat out uint vTone; flat out uint vFlow; flat out uint vPole; out float vAlong; out float vSun;
void main() {
  bool fine = nearly(aLook.x); vec3 up = upOf(aLook.x), seen = leaning(aPos, up), t = towards(seen); float f = clamp(dot(up, t), .05, 1.), hide = aHow.y;
  if (uEye.w > .5 && dot(aWall, up) > .9) hide += min(9., distance(uEye.xyz, seen)/uFocal*sqrt(1. - f*f)/f);      // on ground seen aslant one pixel aside is a good way further back; a line that is moved to whole pixels must not sink into it
  vec4 p = uCam*vec4(seen, 1.), q = uCam*vec4(seen + t*hide, 1.); vec2 at = (p.xy/p.w*.5 + .5)*uSize; at = ((aLook.z & 32u) != 0u ? whole(at - .5, aLook.x) : floor(at)) + .5; at.y -= aHow.z;
  float o = texelFetch(uTiles, ivec2(aLook.x, 0), 0).w; vTone = aLook.y > 7u ? aLook.y - 4u : aLook.y == FACTION ? (o > .5 ? 3u + uint(o + .5) : GLACIER) : aLook.y; vFlow = aLook.w; vPole = aLook.z >> 6 & 1u; vAlong = aHow.x + float(aLook.x)*17.;
  // measured at the tile, so that both ends of a line decide alike. The net goes on to the horizon; in a field it stops earlier, for there only bits of it would show between the terraces, and from far away it stops before the rim
  float low = !fine ? (aLook.y > 7u ? .1 : .3) : aLook.y > 7u ? ((aLook.z & 16u) != 0u ? .16 : -.05) : .12; vSun = uEye.w > .5 ? dot(ground(seen), uSun) : 1.;
  vec3 mid = texelFetch(uTiles, ivec2(aLook.x, 1), 0).xyz, look = towards(mid);
  bool behind = dot(aWall, aWall) > .1 && dot(aWall, look) < low || aHow.w > 0. && uEye.w > .5 && uFocal/distance(uEye.xyz, mid) < aHow.w
    || uEye.w > .5 && dot(aPos, up) < uR - 2. && dot(up, look) < 0.;                                            // beyond the horizon the water line at the foot of a cliff would be single pixels
  gl_Position = behind || hidden(aLook.z, fine) ? NOWHERE : vec4(at/uSize*2. - 1., q.z/q.w, 1.); gl_PointSize = 1.;
}`;
const lineF = HEAD + `
flat in uint vTone; flat in uint vFlow; flat in uint vPole; in float vAlong; in float vSun; uniform float uTime, uGlow, uDusk; uniform usampler2D uTone, uLook; out uint oColour;
/** A mast before black water, a black wall or needles; not where the mast itself is there already as a solid. */
bool lost() {
  ivec2 p = ivec2(gl_FragCoord.xy); if (vPole == 0u || texelFetch(uLook, p, 0).w >> 10 == MAST) return false;
  int n = 0; for (int i = -1; i < 2; i++) if ((texelFetch(uTone, p + ivec2(i, 0), 0).x & 7u) == NIGHT) n++; return n > 1;
}
void main() {
  if (vSun < uDusk + .04) discard;                                    // nothing shines on the night side
  oColour = vFlow == 1u && uGlow > 0. && fract(vAlong/34. - uTime*.22) < .07 ? SNOW : lost() ? SHADE : vTone;          // now and then a white glow climbs a wall
}`;
/** The net of tiles seen from far away: a line of one pixel from corner to corner of every tile, so it is closed at every angle. Pale on snow, blue on black water, black between two plates of ice; it ends where the night begins.
    When the eye comes near it gets thinner: every other pixel goes, then every other one of those that are left, always from the middle of a border to its corners. The rest goes with the first of its two tiles that shows the small things of the ground. */
const gridV = SCENE + `
layout(location=0) in vec3 aPos; layout(location=1) in vec3 aOther; layout(location=2) in uvec4 aEdge;      // the two ends;  aEdge: the two tiles, 0 or 1 for the end, 1 on the sea
out float vAlong; flat out uint vSea; flat out ivec3 vMid;
vec2 pixel(vec3 p, vec3 up) { vec4 q = uCam*vec4(leaning(p, up), 1.); return floor((q.xy/q.w*.5 + .5)*uSize) + .5; }
void main() {
  vec3 up = upOf(aEdge.x); vec2 a = pixel(aPos, up), b = pixel(aOther, up);
  bool gone = nearly(aEdge.x) || nearly(aEdge.y) || min(dot(up, towards(texelFetch(uTiles, ivec2(aEdge.x, 1), 0).xyz)), dot(upOf(aEdge.y), towards(texelFetch(uTiles, ivec2(aEdge.y, 1), 0).xyz))) < .14      // at the rim the lines would lie on each other
    || min(dot(normalize(aPos), uSun), dot(normalize(aOther), uSun)) < uDusk + .02;                          // and none runs into the night
  vMid = ivec3(floor((a + b)*.5), abs(b.y - a.y) > abs(b.x - a.x) ? 1 : 0); vAlong = aEdge.z == 0u ? -1. : 1.; vSea = aEdge.w; gl_Position = gone ? NOWHERE : vec4(a/uSize*2. - 1., 0., 1.); gl_PointSize = 1.;
}`;
const gridF = HEAD + `
uniform usampler2D uLook, uTone; uniform float uGrid; in float vAlong; flat in uint vSea; flat in ivec3 vMid; out uint oColour;
void main() {
  ivec2 p = ivec2(gl_FragCoord.xy); uvec4 l = texelFetch(uLook, p, 0); float z = float(l.z)/256. - 64.;
  int k = vMid.z == 1 ? p.y - vMid.y : p.x - vMid.x, turn = (k & 1) != 0 ? 2 : (k & 3) != 0 ? 1 : 0;           // counted from the middle of the border, so the dots move with it; turn: when on the way down a pixel goes, 2 first
  if (uGrid < 1. && 1. - abs(vAlong) >= 3.*uGrid - float(turn)) discard;
  if ((l.x & 0x8218u) != 0x8000u || z > .1 || (z < -1.) != (vSea == 1u)) discard;                          // only on open ground: snow, water, flat ice; not on pans and roofs
  uint c = texelFetch(uTone, p, 0).x & 7u; if (c == SHADE && vSea == 0u) discard;          // a black line would tie a tower to its shadow
  oColour = c == SHADE ? NIGHT : c == SNOW ? GLACIER : c == NIGHT ? SHADE : SNOW;
}`;
const paneV = SCENE + `
layout(location=0) in vec3 aPos; layout(location=1) in vec3 aNormal; layout(location=2) in uint aTile;
flat out uint vTone;
void main() {
  vec3 t = towards(aPos), seen = leaning(aPos, upOf(aTile)); vec4 p = uCam*vec4(seen, 1.), q = uCam*vec4(seen + t*.2, 1.); vec2 at = floor((p.xy/p.w*.5 + .5)*uSize) + .5; vTone = dot(aNormal, uRight) > .1 ? NIGHT : SNOW; gl_PointSize = 1.;
  bool small = uEye.w > .5 && uFocal/distance(uEye.xyz, texelFetch(uTiles, ivec2(aTile, 1), 0).xyz) < 2.2;                 // where they would lie less than two pixels apart they would be crumbs
  gl_Position = small || !nearly(aTile) || dot(aNormal, t) < .05 ? NOWHERE : vec4(at/uSize*2. - 1., q.z/q.w, 1.);
}`;
const paneF = HEAD + `flat in uint vTone; out uint oColour; void main() { oColour = vTone; }`;

/** The palette, and each art pixel as a square of whole screen pixels. */
const showF = HEAD + `
uniform usampler2D uPicture; uniform vec3 uPalette[8]; uniform int uPixel; out vec4 oColour;
void main() { oColour = vec4(uPalette[texelFetch(uPicture, ivec2(gl_FragCoord.xy)/uPixel, 0).x & 7u], 1.); }`;

Planet.PALETTE = ["#0c0a1e", "#363a82", "#5f98a8", "#eff9f7", "#ff3b3b", "#ffc22e", "#35cf6e", "#1f7dff"];        // night, shade, glacier, snow; the owners red, yellow, green, blue
Planet.SHADERS = {shadow: [shadowV, shadowF], solid: [solidV, solidF], tones: [quadV, tonesF], ink: [quadV, inkF], finish: [quadV, finishF], grid: [gridV, gridF], line: [lineV, lineF], pane: [paneV, paneF], show: [quadV, showF]};
})();
