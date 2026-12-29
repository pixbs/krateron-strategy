// engine.js: draws the planet with WebGL2. Shadow map, solid faces, three drawing steps over the small picture, lines and windows, then the palette in whole screen pixels.
(() => {
const Planet = globalThis.Planet, {C30, S30, add, sub, mul, dot, cross, norm, len, direction, frame, STRIDE, COLOURS, MATS} = Planet;
const NEAR = 16/6, PITCH = 35.264, FOV = 25, AIR = 9;      // art pixels per unit in the close view and height of its camera, as in the pictures of the kit; what has to fit around the planet
const FINE = 1.8, COARSE = 1.62;                            // from so many art pixels per unit in the middle the picture has all its lines, until it falls below the second number
const SIDE = .62, TALL = 6;                                 // SPIKE: how far the view of the smallest planet is turned to the side, 0..1, and how far it moves down for the city on it
const THIN = .66;                                          // so much of the net of tiles has gone when that happens: every fourth pixel is left
const WAVE = .55, DUSK = .15;                              // seconds in which the change from far to near runs over the picture, tile by tile; how low the sun stands where the night side begins
const clamp = (v, a, b) => Math.max(a, Math.min(b, v)), ease = t => t*t*(3 - 2*t), rad = Math.PI/180;

/** The sun of the kit: low from the right front in the main picture. It stays with the viewer: right, up, towards. */
const SUN = (() => {
  const a = -18*rad, e = 50*rad, s = [Math.cos(a)*Math.cos(e), Math.sin(a)*Math.cos(e), Math.sin(e)];
  return [dot(s, [C30, S30, 0]), dot(s, [-.28868, .5, .8165]), dot(s, [.40825, -.70711, .57735])];
})();
/** For the whole planet it stands nearer to the viewer, 18 degrees beside him, so that the night side is a slim crescent. */
const HIGH = (() => { const l = Math.hypot(SUN[0], SUN[1]), a = 18*rad; return [SUN[0]/l*Math.sin(a), SUN[1]/l*Math.sin(a), Math.cos(a)]; })();

/** Where the camera stands for a view: longitude and latitude in the middle of the screen, zoom 0..1; w, h: size of the picture in art pixels; last: the camera of the last picture; above, below: art pixels that are covered. */
function camera(view, w, h, last = {at: [0, 0]}, free = false, [above, below] = [0, 0]) {
  const side = Math.min(w, h - above - below), focal = Math.min(h, w*1.25)/2/Math.tan(FOV/2*rad), fit = Math.atan(side*.46/focal), away = (Planet.R + AIR)/Math.sin(fit) - Planet.R;
  const far = Math.min(NEAR, focal/away), near = Math.max(NEAR, Math.min(far*1.6, NEAR*1.34)), ppu = far*(near/far)**view.zoom, in_ = ease(clamp((view.zoom - .05)/.75, 0, 1)), k0 = SIDE*clamp((98 - Planet.R)/50, 0, 1), k = k0 + (1 - k0)*in_, tilt = 90 - (90 - (Planet.pitch ?? PITCH))*k;
  // whole pixels: from picture to picture the ground in the middle moves by whole art pixels, so nothing crawls there; and it moves only when it is well past half a pixel, so nothing trembles
  const u = 1/(ppu*Planet.R)/rad, snap = (v, old, s) => free ? v : Math.abs(v - old) < .75*s ? old : old + Math.round((v - old)/s)*s, lat0 = snap(view.lat, last.at[1], u/Math.sin(tilt*rad)), lon0 = snap(view.lon, last.at[0], u/Math.max(.05, Math.cos(lat0*rad)));
  const c = direction(lon0, lat0), {E, N} = frame(c), s = Math.sin(tilt*rad), q = Math.cos(tilt*rad), toward = add(mul(c, s), mul(N, -q)), up = add(mul(N, s), mul(c, q)), d = focal/ppu;
  const eye = add(add(mul(c, Planet.R*in_), mul(toward, Planet.R*(1 - in_))), mul(toward, d)), shift = Math.round((below - above)/2*(1 - in_) + Math.max(0, .2*h - 24*near)*in_ - (1 - in_)*k0*TALL*far), fine = ppu >= (last.fine ? COARSE : FINE), from = Math.max(1.3, far*1.06);
  return {at: [lon0, lat0], key: [lon0, lat0, ppu, shift, fine].join(), right: E, up, toward, eye: [...eye, 1], focal, shift, ppu, tilt, k, fine, grid: 1 - THIN*clamp((ppu - from)/(FINE - from), 0, 1), w, h, near: Math.max(1, Math.hypot(...eye) - Planet.R - 24), farther: Math.hypot(...eye) + 30};
}
/** Matrix of a camera, column after column; also for a picture without perspective (eye[3] = 0; then `focal` is the number of art pixels per unit and eye the point in the middle). */
function lens({right, up, toward, eye, focal, w, h, shift = 0, near, farther}) {
  const row = (a, k) => [k*a[0], k*a[1], k*a[2], -k*dot(a, eye)], x = row(right, 2*focal/w), y = row(up, 2*focal/h), z = row(toward, 1), a = (farther + near)/(farther - near), b = 2*farther*near/(farther - near);
  const rows = eye[3] ? [x, y.map((v, k) => v - 2*shift/h*z[k]), z.map((v, k) => -a*v - (k === 3 ? b : 0)), z.map(v => -v)] : [x, y, z.map(v => -v/200), [0, 0, 0, 1]];
  return Float32Array.from({length: 16}, (_, i) => rows[i % 4][i >> 2]);
}
/** The view of the sun: everything within `size` units around `mid`. */
function sunlens(s, up, mid, size) {
  const a = norm(cross(up, s)), b = cross(s, a), m = new Float32Array(16);
  [[a, 1], [b, 1], [s, -1]].forEach(([v, k], i) => { for (let j = 0; j < 3; j++) m[j*4 + i] = k*v[j]/size; m[12 + i] = -k*dot(v, mid)/size; }); m[15] = 1; return m;
}

Planet.engine = canvas => {
  const gl = canvas.getContext("webgl2", {antialias: false, alpha: false, depth: false, stencil: false, powerPreference: "high-performance"}); if (!gl) return null;
  gl.clearColor(...[1, 3, 5].map(i => parseInt(Planet.PALETTE[2].slice(i, i + 2), 16)/255), 1); gl.clear(gl.COLOR_BUFFER_BIT);          // sky until the first picture is ready
  const programs = {}, shaders = [];
  for (const [name, [vs, fs]] of Object.entries(Planet.SHADERS)) {
    const p = gl.createProgram();
    for (const [type, text] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]]) { const s = gl.createShader(type); gl.shaderSource(s, text); gl.compileShader(s); gl.attachShader(p, s); shaders.push([name, s, text]); }
    gl.linkProgram(p); programs[name] = {p, at: {}};
  }
  for (const [name, {p}] of Object.entries(programs)) if (!gl.getProgramParameter(p, gl.LINK_STATUS)) {
    const bad = shaders.filter(([n, s]) => n === name && !gl.getShaderParameter(s, gl.COMPILE_STATUS)).map(([, s]) => gl.getShaderInfoLog(s)).join("\n");
    throw Error("shader " + name + ": " + (bad || gl.getProgramInfoLog(p)));
  }
  let now;
  const use = name => { now = programs[name]; gl.useProgram(now.p); }, at = n => now.at[n] ??= gl.getUniformLocation(now.p, n);
  const texture = (unit, name, t) => { gl.activeTexture(gl.TEXTURE0 + unit); gl.bindTexture(gl.TEXTURE_2D, t); gl.uniform1i(at(name), unit); };
  const make = (w, h, format, filter = gl.NEAREST) => {
    const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.texStorage2D(gl.TEXTURE_2D, 1, format, w, h);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, filter], [gl.TEXTURE_MAG_FILTER, filter], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v); return t;
  };
  const target = (colour, depth) => {
    const f = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f);
    if (colour) gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, colour, 0); else { gl.drawBuffers([gl.NONE]); gl.readBuffer(gl.NONE); }
    if (depth) gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, depth, 0); return f;
  };

  // ---- the shadow map
  const SHADOW = Math.min(gl.getParameter(gl.MAX_TEXTURE_SIZE), matchMedia("(pointer: coarse)").matches ? 2048 : 4096);
  const shade = make(SHADOW, SHADOW, gl.DEPTH_COMPONENT24, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE); const shadeTarget = target(null, shade);
  const plain = gl.createSampler(); for (const [k, v] of [[gl.TEXTURE_COMPARE_MODE, gl.NONE], [gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST]]) gl.samplerParameteri(plain, k, v); gl.bindSampler(4, plain);      // unit 4 reads the shadow map as plain numbers

  // ---- the small picture
  let w = 0, h = 0, W = 0, H = 0, pixel = 1, dpr = 1, small = null;      // the picture in art pixels, the canvas in screen pixels
  const engine = {gl, view: {lon: 0, lat: 0, zoom: 0}, time: 0, glow: true, pixel: 0, insets: [0, 0], world: null, counts: {}};      // insets: CSS pixels above and below that a phone covers
  /** Measures the canvas. An art pixel is a whole number of screen pixels: about 3 CSS pixels on a desktop, 1.5 on a phone, so that the whole planet shows about 1.2 of them per unit.
      The canvas gets its new size only when the next picture is drawn, because that empties it. */
  const measure = () => {
    dpr = globalThis.devicePixelRatio || 1; const box = canvas.getBoundingClientRect(), cw = Math.max(1, box.width), ch = Math.max(1, box.height); W = Math.round(cw*dpr); H = Math.round(ch*dpr);
    pixel = Math.max(1, Math.round((engine.pixel || clamp(Math.min(cw, ch)/300, 1.5, 6))*dpr)); w = Math.ceil(W/pixel); h = Math.ceil(H/pixel);
  };
  const fit = () => { measure(); if (canvas.width !== W || canvas.height !== H) { canvas.width = W; canvas.height = H; } if (!small || small.w !== w || small.h !== h) engine.build(w, h); };
  engine.build = (a, b) => {
    w = a; h = b; if (small) { for (const t of small.textures) gl.deleteTexture(t); for (const f of small.targets) gl.deleteFramebuffer(f); }
    const look = make(w, h, gl.RGBA16UI), depth = make(w, h, gl.DEPTH_COMPONENT24), tone = make(w, h, gl.R8UI), ink = make(w, h, gl.R8UI), picture = make(w, h, gl.R8UI);
    small = {w, h, look, depth, tone, ink, picture, textures: [look, depth, tone, ink, picture], solid: target(look, depth), tones: target(tone), inks: target(ink), finish: target(picture, depth)}; small.targets = [small.solid, small.tones, small.inks, small.finish];
  };

  // ---- shapes
  const layer = () => ({solids: gl.createVertexArray(), bones: gl.createVertexArray(), lines: gl.createVertexArray(), panes: gl.createVertexArray(), old: [], counts: {triangles: 0, lines: 0, net: 0, panes: 0}}), base = layer(), top = layer(), still = layer(), layers = [base, still, top], nets = gl.createVertexArray(), empty = gl.createVertexArray(); let tiles = null;
  let old = [];                                               // SPIKE: the buffers of the layer that is being loaded
  const buffer = data => { const b = gl.createBuffer(); old.push(b); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW); return b; };
  const real = (i, n, type, unit, stride, off) => { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, n, type, unit, stride, off); }, whole = (i, n, type, stride, off) => { gl.enableVertexAttribArray(i); gl.vertexAttribIPointer(i, n, type, stride, off); };
  // ---- near or far, tile by tile
  let look1 = new Float32Array(0), wave = null, isNear = false;          // look1: the second row of the tile table, four numbers each, the last one 1 if the tile is drawn for near; wave: {time, due}
  const flip = (list, to) => { if (!list.length) return false; for (const i of list) look1[i*4 + 3] = to; gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, tiles); gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 1, look1.length/4, 1, gl.RGBA, gl.FLOAT, look1); return true; };
  /** Starts the change when the camera has come near or gone far enough: from the middle outwards on the way down, back to the middle on the way up. Tiles that are not in the picture change at once, and all of them if nothing may move. */
  const change = (c, at) => {
    isNear = c.fine; const T = engine.world.tiles, to = isNear ? 1 : 0, other = T.filter(t => look1[t.id*4 + 3] !== to); wave = null; if (at) return flip(other.map(t => t.id), to);
    const m = c.matrix, far = other.map(t => { const p = mul(t.c, Planet.R), w = m[3]*p[0] + m[7]*p[1] + m[11]*p[2] + m[15], x = (m[0]*p[0] + m[4]*p[1] + m[8]*p[2] + m[12])/w*c.w, y = (m[1]*p[0] + m[5]*p[1] + m[9]*p[2] + m[13])/w*c.h; return dot(t.c, norm(sub(c.eye.slice(0, 3), p))) > -.1 && Math.abs(x) < c.w + 40 && Math.abs(y) < c.h + 40 ? Math.hypot(x, y) : -1; }), most = Math.max(1, ...far);
    flip(other.filter((t, i) => far[i] < 0).map(t => t.id), to); wave = {to, time: 0, due: new Map(other.flatMap((t, i) => far[i] < 0 ? [] : [[t.id, WAVE*(.12*Planet.hash(t.id, 5) + .88*(to ? far[i] : most - far[i])/most)]]))}; wave.all = wave.due.size || 1;
  };
  /** Moves the change on by some seconds; true if the picture has to be drawn again. */
  engine.step = dt => { if (!wave) return false; wave.time += dt; const now = [...wave.due].filter(([, d]) => d <= wave.time).map(([i]) => i); now.forEach(i => wave.due.delete(i)); const {to} = wave; if (!wave.due.size) wave = null; return flip(now, to); };

  /** Takes the mesh and the world; again whenever the mesh has grown. The net of tiles comes with the last piece: before that it would stop at fields and woods that are not there yet. */
  const fill = (mesh, world, L) => {
    const {solids, bones, lines, panes} = L; L.old.forEach(b => gl.deleteBuffer(b)); old = L.old = []; gl.bindVertexArray(solids); const b = buffer(mesh.u8.subarray(0, mesh.n*STRIDE));
    real(0, 3, gl.FLOAT, false, STRIDE, 0); real(1, 3, gl.FLOAT, false, STRIDE, 12); real(2, 3, gl.BYTE, true, STRIDE, 24); whole(3, 2, gl.UNSIGNED_BYTE, STRIDE, 28); whole(4, 2, gl.UNSIGNED_SHORT, STRIDE, 30); real(5, 1, gl.SHORT, false, STRIDE, 34);
    gl.bindVertexArray(bones); gl.bindBuffer(gl.ARRAY_BUFFER, b); real(0, 3, gl.FLOAT, false, STRIDE, 0); whole(3, 2, gl.UNSIGNED_BYTE, STRIDE, 28); whole(4, 2, gl.UNSIGNED_SHORT, STRIDE, 30);
    // lines: place, (along, hide, pixels down, least scale), (tile, tone or 7 + owner, near or far, flow), the way their wall looks
    // a white glow climbs every long light on a wall; not at its ends, where white would look like a gap before the snow
    const climbs = l => { const d = sub(l.b, l.a), n = len(d), at = (s, f) => ({...l, a: add(l.a, mul(d, s/n)), b: add(l.a, mul(d, f/n)), s0: l.s0 + s, s1: l.s0 + f}); return l.flow && n > 5 && Math.abs(dot(d, world.tiles[l.tile].c)) > .9*n ? [{...at(0, 2.6), flow: 0}, {...at(2.6, n - 1.2), flow: 1}, {...at(n - 1.2, n), flow: 0}] : [{...l, flow: 0}]; };
    const some = mesh.lines.filter(l => !l.net).flatMap(l => l.below ? [{...l, colour: l.below, down: 1}, l] : climbs(l)), all = [...some, ...mesh.lines.filter(l => l.net)], size = 40, a = new ArrayBuffer(all.length*2*size), f = new Float32Array(a), u = new Uint16Array(a), n = new Int8Array(a);
    all.forEach((l, i) => [[l.a, l.s0], [l.b, l.s1]].forEach(([p, s], k) => {
      const v = i*2 + k; f.set([...p, s, l.hide, l.down || 0, l.least || 0], v*10); u.set([l.tile, l.owner ? 7 + l.owner : COLOURS.indexOf(l.colour), (l.only === "near" ? 4 : l.only === "far" ? 8 : 0) + (l.field ? 16 : 0) + (l.whole ? 32 : 0) + (l.pole ? 64 : 0), l.flow || 0], v*20 + 14); if (l.wall) n.set(l.wall.map(q => Math.round(q*127)), v*40 + 36);
    }));
    gl.bindVertexArray(lines); buffer(a); real(0, 3, gl.FLOAT, false, size, 0); real(1, 4, gl.FLOAT, false, size, 12); whole(2, 4, gl.UNSIGNED_SHORT, size, 28); real(3, 3, gl.BYTE, true, size, 36);
    const q = new Float32Array(mesh.panes.length*7), qi = new Uint32Array(q.buffer); mesh.panes.forEach((p, i) => { q.set([...p.p, ...p.n], i*7); qi[i*7 + 6] = p.tile; });
    gl.bindVertexArray(panes); buffer(q); real(0, 3, gl.FLOAT, false, 28, 0); real(1, 3, gl.FLOAT, false, 28, 12); whole(2, 1, gl.UNSIGNED_INT, 28, 24);
    gl.bindVertexArray(null); L.counts = {triangles: mesh.n/3, lines: all.length, net: some.length, panes: mesh.panes.length};
  };
  /** Units and marks: small, so it is built again at every tap. */
  engine.loadStill = (mesh, world) => fill(mesh, world, still);
  engine.loadTop = (mesh, world) => { fill(mesh, world, top); engine.dirty = true; };
  let netOld = [];
  engine.load = (mesh, world, complete = true) => {
    engine.world = world; fill(mesh, world, base); engine.counts = {...base.counts}; netOld.forEach(b => gl.deleteBuffer(b)); old = netOld = [];
    // the net of tiles: every border once, from corner to corner, on the ground or on the water. None inside a field or a wood, and none where the colours differ anyway: on a coast, around a wood, between ice and open water
    const {tiles: T} = world, border = (t, n) => t.level === n.level && !(t.zone >= 0 && t.zone === n.zone) && (t.kind === "forest") === (n.kind === "forest") && !t.ice === !n.ice;
    const edges = T.flatMap(t => complete && t.corners ? t.nb.flatMap((k, e) => k > t.id && border(t, T[k]) ? [[t, T[k], t.corners[e], t.corners[(e + 1) % t.corners.length]]] : []) : []), g = new ArrayBuffer(edges.length*64), gf = new Float32Array(g), gu = new Uint16Array(g);
    edges.forEach(([t, n, a, b], i) => {
      const h = Planet.R + (t.level ? Planet.SEA : 0), p = mul(a, h/dot(a, t.c)), q = mul(b, h/dot(b, t.c)); [[p, q], [q, p]].forEach((ends, k) => { gf.set(ends.flat(), (2*i + k)*8); gu.set([t.id, n.id, k, t.level ? 1 : 0], (2*i + k)*16 + 12); });
    });
    gl.bindVertexArray(nets); buffer(g); real(0, 3, gl.FLOAT, false, 32, 0); real(1, 3, gl.FLOAT, false, 32, 12); whole(2, 4, gl.UNSIGNED_SHORT, 32, 24); gl.bindVertexArray(null); engine.counts.edges = edges.length;
    const data = new Float32Array(T.length*8), old1 = look1; look1 = data.subarray(T.length*4, T.length*8); T.forEach((t, i) => { data.set([...t.c, t.owner || 0], i*4); look1.set([...(t.mid || mul(t.c, Planet.R + (t.level ? Planet.SEA : 0))), old1[i*4 + 3] || 0], i*4); });
    if (tiles) gl.deleteTexture(tiles); tiles = make(T.length, 2, gl.RGBA32F); gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, T.length, 2, gl.RGBA, gl.FLOAT, data);
  };

  // ---- one picture
  const table = new Uint32Array(64*4), palette = new Float32Array(112*3); engine.dye = name => { palette.set(Planet.dyes(name).flatMap(c => [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16)/255))); engine.dirty = true; }; engine.dye(Planet.home);
  let last; const look = () => camera(engine.view, w, h, last, engine.free, engine.insets.map(v => v*dpr/pixel));
  const scene = (c, sun) => {
    gl.uniformMatrix4fv(at("uCam"), false, c.matrix); gl.uniform4fv(at("uEye"), c.eye); gl.uniform1f(at("uR"), Planet.R); gl.uniform3fv(at("uRight"), c.right); gl.uniform3fv(at("uUp"), c.up); gl.uniform3fv(at("uToward"), c.toward); gl.uniform3fv(at("uSun"), c.sun);
    gl.uniform1f(at("uFocal"), c.focal); gl.uniform1f(at("uDusk"), c.dusk); gl.uniform1f(at("uUpright"), clamp((1 - (c.k ?? 1))*3, 0, 1)*.75); gl.uniform1f(at("uGrid"), c.grid || 0); gl.uniform1f(at("uTime"), engine.time); gl.uniform1f(at("uGlow"), engine.glow ? 1 : 0); gl.uniform4uiv(at("uMats"), table); texture(0, "uTiles", tiles); if (sun) gl.uniformMatrix4fv(at("uSunCam"), false, sun);
  };
  /** Draws engine.view at engine.time. `fixed`: another camera, for tests. */
  engine.draw = fixed => {
    if (!tiles) return; if (!fixed) fit(); const c = fixed || look(); if (!fixed) last = c; c.matrix = lens(c); const s = SUN.map((v, i) => HIGH[i] + (v - HIGH[i])*(c.k ?? 1)); c.sun = norm(add(add(mul(c.right, s[0]), mul(c.up, s[1])), mul(c.toward, s[2])));
    c.fine ??= c.focal >= FINE; if (c.fine !== isNear) change(c, !engine.moving); const gone = wave ? 1 - wave.due.size/wave.all : 1; c.dusk = DUSK - 1.2*(isNear ? gone : 1 - gone);
    for (const m of Object.values(MATS)) table.set([m.ramp, m.joint, m.rim, m.flags], m.id*4);
    const sun = sunlens(c.sun, c.up, c.mid || [0, 0, 0], c.reach || Planet.R + 20); gl.disable(gl.BLEND); gl.disable(gl.CULL_FACE); gl.enable(gl.DEPTH_TEST); gl.depthMask(true); gl.depthFunc(gl.LEQUAL);
    gl.bindFramebuffer(gl.FRAMEBUFFER, shadeTarget); gl.viewport(0, 0, SHADOW, SHADOW); gl.clear(gl.DEPTH_BUFFER_BIT); gl.enable(gl.POLYGON_OFFSET_FILL); gl.polygonOffset(1.5, 2);
    use("shadow"); scene(c, sun); for (const l of layers) if (l.counts.triangles) { gl.bindVertexArray(l.bones); gl.drawArrays(gl.TRIANGLES, 0, l.counts.triangles*3); } squads(c, sun, true); gl.disable(gl.POLYGON_OFFSET_FILL);
    gl.bindFramebuffer(gl.FRAMEBUFFER, small.solid); gl.viewport(0, 0, w, h); gl.clearBufferuiv(gl.COLOR, 0, [0, 0, 0, 0]); gl.clearBufferfv(gl.DEPTH, 0, [1]);
    use("solid"); scene(c, sun); gl.uniform2f(at("uSize"), w, h); texture(1, "uShade", shade); texture(4, "uDepth", shade); for (const l of layers) if (l.counts.triangles) { gl.bindVertexArray(l.solids); gl.drawArrays(gl.TRIANGLES, 0, l.counts.triangles*3); }
    gl.disable(gl.DEPTH_TEST); gl.depthMask(false); gl.bindVertexArray(empty);
    for (const [name, to, from] of [["tones", small.tones], ["ink", small.inks, small.tone], ["finish", small.finish, small.ink]]) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, to); use(name); if (name === "finish") scene(c); gl.uniform2i(at("uSize"), w, h); gl.uniform4uiv(at("uMats"), table); gl.uniform1f(at("uTime"), engine.time); gl.uniform1f(at("uGlow"), engine.glow ? 1 : 0);
      gl.uniform1f(at("uShift"), c.shift || 0); texture(2, "uLook", small.look); if (from) texture(3, "uTone", from); gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    gl.lineWidth(1);
    if (c.grid && (!c.fine || wave)) { use("grid"); scene(c); gl.uniform2f(at("uSize"), w, h); texture(2, "uLook", small.look); texture(3, "uTone", small.ink); gl.bindVertexArray(nets); gl.drawArrays(gl.LINES, 0, engine.counts.edges*2); gl.drawArrays(gl.POINTS, 0, engine.counts.edges*2); }
    gl.enable(gl.DEPTH_TEST); gl.depthMask(true); squads(c, sun, false); gl.depthMask(false);
    for (const l of layers) if (l.counts.lines) { use("line"); scene(c); gl.uniform2f(at("uSize"), w, h); texture(2, "uLook", small.look); texture(3, "uTone", small.ink); gl.bindVertexArray(l.lines); gl.drawArrays(gl.LINES, 0, l.counts.lines*2); if (l.counts.lines > l.counts.net) gl.drawArrays(gl.POINTS, l.counts.net*2, (l.counts.lines - l.counts.net)*2); }        // a line lacks its last pixel; in the net every joint is there
    for (const l of layers) if (l.counts.panes) { use("pane"); scene(c); gl.uniform2f(at("uSize"), w, h); gl.bindVertexArray(l.panes); gl.drawArrays(gl.POINTS, 0, l.counts.panes); }
    gl.disable(gl.DEPTH_TEST); gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, canvas.width, canvas.height); use("show"); texture(2, "uPicture", small.picture);
    gl.uniform3fv(at("uPalette"), palette); gl.uniform1i(at("uPixel"), pixel); gl.bindVertexArray(empty); gl.drawArrays(gl.TRIANGLES, 0, 3); gl.bindVertexArray(null);
  };
  // ---- the squads: one body and one head, drawn once for each figure
  const troop = {body: gl.createVertexArray(), head: gl.createVertexArray(), men: gl.createBuffer(), count: 0, verts: 0};
  { const b = gl.createBuffer(); engine.reform = () => { const data = Planet.figure(); troop.verts = data.length/13; gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW); engine.dirty = true; }; engine.reform();
    for (const name of ["body", "head"]) {
      gl.bindVertexArray(troop[name]); if (name === "body") { gl.bindBuffer(gl.ARRAY_BUFFER, b); [3, 3, 3, 4].forEach((n, i) => { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, n, gl.FLOAT, false, 52, i*12); }); }
      gl.bindBuffer(gl.ARRAY_BUFFER, troop.men); [[3, 0], [3, 3], [3, 6], [4, 9], [4, 13]].forEach(([n, at], i) => { gl.enableVertexAttribArray(6 + i); gl.vertexAttribPointer(6 + i, n, gl.FLOAT, false, 68, at*4); gl.vertexAttribDivisor(6 + i, 1); });
    } gl.bindVertexArray(null); }
  // ---- what the race has built: base, drill (town) and panels (field)
  const models = {}; engine.keeps = [];
  engine.loadModels = race => {
    for (const [name, {v, r, lines}] of Object.entries(race)) {
      const m = models[name] ??= {solid: gl.createVertexArray(), lines: gl.createVertexArray(), a: gl.createBuffer(), b: gl.createBuffer()};
      const put = (vao, buffer, rows) => { const a = new ArrayBuffer(rows.length*28), f = new Float32Array(a), u = new Uint8Array(a); rows.forEach(([p, n, q], i) => { f.set([...p, ...n], i*7); u.set(q, i*28 + 24); }); gl.bindVertexArray(vao); gl.bindBuffer(gl.ARRAY_BUFFER, buffer); gl.bufferData(gl.ARRAY_BUFFER, a, gl.STATIC_DRAW); for (const i of [0, 1]) { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, 3, gl.FLOAT, false, 28, i*12); } gl.enableVertexAttribArray(2); gl.vertexAttribIPointer(2, 4, gl.UNSIGNED_BYTE, 28, 24); gl.bindVertexArray(null); return rows.length; };
      const rows = []; for (let i = 0; i < v.length/9; i++) { const p = [0, 1, 2].map(k => v.slice(i*9 + k*3, i*9 + k*3 + 3)), n = cross(sub(p[1], p[0]), sub(p[2], p[0])), l = Math.hypot(...n) || 1; for (const q of p) rows.push([q, n.map(x => x/l), r.slice(i*4, i*4 + 4)]); }
      m.n = put(m.solid, m.a, rows); m.m = put(m.lines, m.b, lines.flatMap(l => [0, 3].map(k => [l.slice(k, k + 3), [l[7], 0, 0], [l[6], 0, 0, 0]])));
    }
  };
  const keeps = (c, sun, dark) => { if (!engine.keeps.length) return; for (const name of dark ? ["keepShadow"] : ["keep", "keepLine"]) { use(name); scene(c, sun); gl.uniform2f(at("uSize"), w, h); const line = name === "keepLine"; for (const k of engine.keeps) { const m = models[k.what]; gl.bindVertexArray(line ? m.lines : m.solid); gl.uniform3fv(at("uAt"), k.at); gl.uniform3fv(at("uX"), k.X); gl.uniform3fv(at("uY"), k.Y); gl.uniform1ui(at("uOwner"), k.owner); gl.drawArrays(line ? gl.LINES : gl.TRIANGLES, 0, line ? m.m : m.n); } } };
  engine.loadSquads = men => { gl.bindBuffer(gl.ARRAY_BUFFER, troop.men); gl.bufferData(gl.ARRAY_BUFFER, men, gl.DYNAMIC_DRAW); troop.count = men.length/17; engine.dirty = true; };
  const squads = (c, sun, dark) => {
    keeps(c, sun, dark);
    if (!troop.count || dark && Planet.unshadowed) return; const big = clamp(1.75/(c.ppu || NEAR), 1, 1.5);
    for (const name of ["body", "head"]) {
      use(dark ? name + "Shadow" : name); scene(c, sun); gl.uniform2f(at("uSize"), w, h); gl.uniform1f(at("uBig"), big); if (!dark && name === "body") texture(4, "uDepth", shade);
      gl.bindVertexArray(troop[name]); if (name === "body") gl.drawArraysInstanced(gl.TRIANGLES, 0, troop.verts, troop.count); else gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, troop.count);
    }
  };
  /** Changes when the picture of the view would change; the planet moves in whole art pixels, so most frames of a slow turn need no drawing. */
  engine.key = () => { measure(); return [look().key, W, H, pixel].join(); };
  /** Art pixels per unit in the middle of the screen, CSS pixels per art pixel, height of the camera above the ground in degrees. */
  engine.scale = () => { measure(); const c = look(); return {ppu: c.ppu, px: pixel/dpr, tilt: c.tilt}; };
  /** The direction from the middle of the planet to the ground under a point of the canvas (CSS pixels), or null beside the planet. */
  engine.ground = (x, y) => {
    measure(); const c = look(), k = dpr/pixel, a = x*k - w/2, b = H/pixel - y*k - h/2 - c.shift;
    const ray = norm(add(add(mul(c.right, a), mul(c.up, b)), mul(c.toward, -c.focal))), e = c.eye, m = dot(e, ray), q = m*m - dot(e, e) + Planet.R*Planet.R; if (q < 0) return null; return norm(add(e.slice(0, 3), mul(ray, -m - Math.sqrt(q))));
  };
  /** The tile whose ground or building is seen at a point of the canvas (CSS pixels), or null for the sky. */
  engine.pick = (x, y) => {
    if (!small || !engine.world) return null; const a = Math.floor(x*dpr/pixel), b = Math.floor((H - y*dpr)/pixel), q = new Uint32Array(4); if (a < 0 || b < 0 || a >= small.w || b >= small.h) return null;
    gl.bindFramebuffer(gl.FRAMEBUFFER, small.solid); gl.readPixels(a, b, 1, 1, gl.RGBA_INTEGER, gl.UNSIGNED_INT, q); return q[0] ? engine.world.tiles[q[3] & 1023] : null;
  };
  /** SPIKE, for tests: the tile under every art pixel, -1 for the sky, and where an art pixel lies in CSS pixels. */
  engine.map = () => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, small.solid); const q = new Uint32Array(w*h*4), out = new Int32Array(w*h); gl.readPixels(0, 0, w, h, gl.RGBA_INTEGER, gl.UNSIGNED_INT, q);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const k = (y*w + x)*4; out[(h - 1 - y)*w + x] = q[k] ? q[k + 3] & 1023 : -1; } return {w, h, ids: out, at: (x, y) => [(x + .5)*pixel/dpr, H/dpr - (h - y - .5)*pixel/dpr]};
  };
  /** The small picture as numbers of palette colours, top row first; for tests. */
  engine.art = () => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, small.finish); const a = new Uint32Array(w*h*4); gl.readPixels(0, 0, w, h, gl.RGBA_INTEGER, gl.UNSIGNED_INT, a); const out = new Uint8Array(w*h);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) out[(h - 1 - y)*w + x] = a[(y*w + x)*4]; return {w, h, data: out};          // + the table, see homes.js
  };
  return engine;
};
Object.assign(Planet, {camera, lens, SUN});
})();
