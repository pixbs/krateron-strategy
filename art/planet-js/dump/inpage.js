(() => {
const P = globalThis.Planet, e = P.current, MATS = Object.values(P.MATS).sort((a, b) => a.id - b.id);
class Out { constructor() { this.b = new Uint8Array(1 << 23); this.v = new DataView(this.b.buffer); this.n = 0; } u8(...a) { for (const x of a) this.b[this.n++] = x; } i8(...a) { this.u8(...a.map(x => x & 255)); } u16(...a) { for (const x of a) { this.v.setUint16(this.n, x, true); this.n += 2; } } i16(x) { this.v.setInt16(this.n, x, true); this.n += 2; } u32(x) { this.v.setUint32(this.n, x, true); this.n += 4; } f32(...a) { for (const x of a) { this.v.setFloat32(this.n, x, true); this.n += 4; } }
  text() { let s = ""; for (let i = 0; i < this.n; i += 8192) s += String.fromCharCode(...this.b.subarray(i, Math.min(this.n, i + 8192))); return btoa(s); } }
P.dumpMesh = () => {
  const o = new Out(), T = P.now().world.tiles, st = e.inside(); o.u32(0x4b524d31); o.f32(P.R); o.u16(T.length, MATS.length, st.edges.length);
  for (const m of MATS) { o.u16(m.ramp); o.u8((m.joint & 15) | (m.joint >> 4 & 15) << 4, (m.rim & 15) | (m.rim >> 4 & 15) << 4, m.flags, {mast: 1, box: 2, seal: 3}[m.name] || 0); }
  T.forEach((t, i) => { o.f32(...t.c, st.look1[i*4], st.look1[i*4 + 1], st.look1[i*4 + 2]); o.u8(t.owner || 0); });
  for (const [t, n, a, b] of st.edges) { const h = P.R + (t.level ? P.SEA : 0); o.f32(...P.mul(a, h/P.dot(a, t.c)), ...P.mul(b, h/P.dot(b, t.c))); o.u16(t.id, n.id); o.u8(t.level ? 1 : 0); }
  for (const name of ["mesh", "still", "top"]) {
    const m = P.meshes[name], v = new DataView(m.u8.buffer), points = new Map(), list = [], faces = []; let f = null;
    const point = i => { const key = String.fromCharCode(...m.u8.subarray(i*36, i*36 + 12), ...m.u8.subarray(i*36 + 34, i*36 + 36)); let k = points.get(key); if (k === undefined) { k = list.length; points.set(key, k); list.push(i); } return k; };
    for (let i = 0; i < m.n; i += 3) { const key = String.fromCharCode(...m.u8.subarray(i*36 + 12, i*36 + 34)), a = point(i), b = point(i + 1), c = point(i + 2);
      if (f && f.key === key && f.p[0] === a && f.p[f.p.length - 1] === b) f.p.push(c); else faces.push(f = {key, i, p: [a, b, c]}); }
    if (list.length > 65535) throw Error("too many points");
    o.u32(list.length); for (const i of list) { for (let k = 0; k < 14; k++) o.u8(m.u8[i*36 + (k < 12 ? k : k + 22)]); }
    o.u32(faces.length); for (const {i, p} of faces) { for (let k = 12; k < 27; k++) o.u8(m.u8[i*36 + k]); o.u8(m.u8[i*36 + 28], m.u8[i*36 + 29]); o.u16(v.getUint16(i*36 + 30, true), v.getUint16(i*36 + 32, true)); o.u8(p.length); o.u16(...p); }
    const tone = c => c === undefined ? 255 : P.COLOURS.indexOf(c); o.u32(m.lines.length);
    for (const l of m.lines) { o.f32(...l.a, ...l.b, l.s0, l.s1, l.hide, l.least || 0); o.u8(tone(l.colour), l.owner || 0, tone(l.below), (l.only === "near" ? 1 : 0) | (l.only === "far" ? 2 : 0) | (l.field ? 4 : 0) | (l.whole ? 8 : 0) | (l.pole ? 16 : 0) | (l.flow ? 32 : 0) | (l.net ? 64 : 0) | (l.wall ? 128 : 0)); o.u16(l.tile); o.i8(...(l.wall || [0, 0, 0]).map(q => Math.round(q*127))); }
    o.u32(m.panes.length); for (const p of m.panes) { o.f32(...p.p, ...p.n); o.u16(p.tile); }
  }
  return o.text();
};
P.size = (w, h) => { document.getElementById("planet").style.cssText = `position:fixed;left:0;top:0;width:${w}px;height:${h}px`; e.pixel = 1; };
P.dumpView = ({w, h, view, from, step, glow = true, time = 1}) => {
  P.size(w, h); e.fresh(); e.glow = glow; if (from !== undefined) { P.show({...view, zoom: from, time}); e.moving = true; Object.assign(e.view, view); e.draw(); e.step(step); } P.show({...view, time});
  const o = new Out(), c = e.seen, st = e.inside(), a = e.art(); if (a.w !== w || a.h !== h) throw Error("size " + a.w + " " + a.h);
  o.u32(0x4b525631); o.u16(w, h); o.f32(view.lon, view.lat, view.zoom, time); o.u8(glow ? 1 : 0, st.isNear ? 1 : 0); o.f32(e.gone, c.dusk); o.f32(...c.eye.slice(0, 3), ...c.right, ...c.up, ...c.toward, ...c.sun, c.focal, c.shift, c.near, c.farther, c.k, c.grid);
  const T = st.look1.length/4; o.u16(T); for (let i = 0; i < T; i++) o.u8(st.look1[i*4 + 3]);
  for (let i = 0; i < a.data.length;) { let n = 1; while (n < 32 && a.data[i + n] === a.data[i]) n++; o.u8(a.data[i] | (n - 1) << 3); i += n; }
  return o.text();
};
P.dumpBuffers = () => { const {small} = e.inside(), gl = e.gl, {w, h} = small, o = new Out(), q = new Uint32Array(w*h*4);
  gl.bindFramebuffer(gl.FRAMEBUFFER, small.solid); gl.readPixels(0, 0, w, h, gl.RGBA_INTEGER, gl.UNSIGNED_INT, q); for (const x of q) o.u16(x);
  for (const t of [small.tones, small.inks, small.finish]) { gl.bindFramebuffer(gl.FRAMEBUFFER, t); gl.readPixels(0, 0, w, h, gl.RGBA_INTEGER, gl.UNSIGNED_INT, q); for (let i = 0; i < w*h; i++) o.u8(q[i*4]); } return o.text(); };
})()
