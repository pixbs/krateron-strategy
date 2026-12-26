// controls.js: what hands do with the planet: drag and flick, pinch, wheel, keys, the two buttons, the flight to a tile; and the slow turn while nobody touches it.
// The listeners only note what happens. Everything moves in step(), once per picture.
(() => {
const Planet = globalThis.Planet, {add, sub, mul, dot, cross, norm, direction, lonlat, frame} = Planet, DEG = 180/Math.PI;
const POLE = 84, SLIP = .35;                       // highest latitude of the view; near the poles the planet turns at most 1/SLIP times as fast as at the equator
const LONG = 500;                                  // milliseconds: a longer press is no click
const CLICK = 6, TAP = 10;                         // a press that moves less (CSS pixels) is a click; a finger is less exact than a mouse
const FAR = .6;                                    // a click on a tile goes down to it if the view is farther out than this zoom
const SOUTH = {capital: 7, town: 2.5};             // so many degrees south of them the view stops: then they stand free against the sky, with their fields in the middle of the picture and near enough for all lines
const FADE = .27, FLICK = 60, HALT = 12;           // seconds in which a flick falls to a third: gone after one second; CSS pixels per second at which it starts and ends
const STEP = 1/3, RATE = 1, HOLD = .35;            // zoom: one press of a button; per second while the button is held; seconds until that begins
const SPRING = 20, GRIP = 45;                      // how tightly the zoom follows its goal: there after a quarter of a second; tighter under two fingers
const NUDGE = .25;                                 // seconds that an arrow key turns the planet at least
const DAY = 240, PAUSE = 30;                       // seconds for one idle turn; seconds without a touch until it starts again
const ARROWS = {ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1]};      // the way the ground goes; the view goes the other way

const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
/** Degrees, the shorter way round: -180 .. 180. */
const short = lon => lon - 360*Math.round(lon/360);
/** 0..1: sets off quickly, lands softly. */
const ease = t => { const s = 1 - (1 - t)**1.5; return s*s*(3 - 2*s); };

/** Connects the hands with the engine. options.plus, options.minus: the two buttons, #zoom-in and #zoom-out by default; options.home: the view of the key Home.
    Gives step(seconds): moves the view, true if it has to be drawn again; fly({lon, lat, zoom}); halt(). */
Planet.controls = (engine, canvas, options = {}) => {
  const {plus = document.getElementById("zoom-in"), minus = document.getElementById("zoom-out"), home = {...engine.view, zoom: 0}} = options, buttons = [plus, minus].filter(Boolean);
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  const fingers = new Map();                       // pointers that are down: where they are (x, y) and how far the planet has followed them (a, b), in CSS pixels of the canvas
  const keys = new Map();                          // arrow keys that are down, or were tapped a moment ago
  let press = null, trail = [], pinched = -1e9;    // the press that may become a click; the way of the finger during the last moments; when the second finger left
  let spin = null, flight = null, drive = [0, 0];  // three ways to turn: after a flick, to a tile, by arrow keys
  let goal = engine.view.zoom, rush = 0, anchor = null, hold = null;      // where the zoom goes, how fast it changes, the point of the canvas that keeps its ground, the button or key that is held
  let turning = true, pace = 1, rest = 0;          // the idle turn: is it on, 0..1 of its speed, seconds since anything happened
  let turned = false, guide = null;                // has the visitor turned the planet since the start; the place the first zoom leads to
  let tap = {}, seen = {...engine.view}, worn = 0;                        // the last click, the last picture, the art pixel the buttons are drawn in

  // ---------------------------------------------------------------- the ground under a finger
  /** The ground under a point of the canvas, and `way`: how far a small step on the ground goes on the screen, [right, down] in CSS pixels. Null beside the planet. */
  function under(x, y) {
    const [l, r, u, d] = [[-1, 0], [1, 0], [0, -1], [0, 1]].map(([i, j]) => engine.ground(x + i, y + j)); if (!(l && r && u && d)) return null;
    const c = norm(add(l, r)), a = mul(sub(r, l), .5), b = mul(sub(d, u), .5), part = (p, q) => dot(c, cross(p, q)), all = part(a, b);
    return {c, way: v => [part(v, b)/all, part(a, v)/all]};
  }
  /** What a turn of one radian does to the ground there. east, south: CSS pixels it goes for longitude and latitude; slope: how much it goes down on its way east, because parallels are bent.
      In the middle of the screen that is size*cos(lat), size*sin(tilt) and 0. Towards the rim and the poles it never falls below half of that, so that the planet does not run away. */
  function gear(x, y) {
    const {ppu, px, tilt} = engine.scale(), {lon, lat} = engine.view, size = ppu*px*Planet.R, east = size*Math.max(SLIP, Math.cos(lat/DEG)), south = size*Math.sin(tilt/DEG), p = x === undefined ? null : under(x, y);
    if (!p) return {east, south, slope: 0};
    const [e, drop] = p.way(cross([0, 1, 0], p.c)), [, s] = p.way(cross(frame(direction(lon, lat)).E, p.c)), wide = Math.max(e, size*SLIP, east/2);
    return {east: wide, south: Math.max(s, south/2), slope: clamp(drop/wide, -1, 1)};
  }
  /** A finger at x, y pulls the ground by dx, dy. Far out a pull to the side is a pure turn, as with a globe on a stand; close up (`bend` = 1) the ground stays under the finger exactly. */
  function pull(dx, dy, x, y, bend = engine.view.zoom) {
    const v = engine.view, g = gear(x, y); v.lon = short(v.lon - dx/g.east*DEG); v.lat = clamp(v.lat + (dy - dx*g.slope*bend)/g.south*DEG, -POLE, POLE);
  }

  // ---------------------------------------------------------------- zoom, flights
  /** Every touch, wheel or key ends what the planet does by itself. */
  function halt() { if (flight) { flight = null; goal = engine.view.zoom; rush = 0; } spin = null; turning = false; pace = rest = 0; }
  function zoomTo(z, at = null) { goal = z < 1e-6 ? 0 : z > 1 - 1e-6 ? 1 : z; anchor = at; }
  /** One step in or out. */
  function nudge(way) { halt(); if (way > 0) lead(); const z = goal + way*STEP; zoomTo(z < .02 ? 0 : z > .98 ? 1 : z); }
  /** The logarithm of near scale / far scale: turns the spread of two fingers into zoom. */
  function range() { const v = engine.view, z = v.zoom, [a, b] = [0, 1].map(k => { v.zoom = k; return engine.scale().ppu; }); v.zoom = z; return Math.max(.3, Math.log(b/a)); }
  /** Where the view stops to look at a tile. */
  function aim(tile) { const [lon, lat] = lonlat(tile.c); return {lon, lat: lat - (SOUTH[tile.kind] || 0)}; }
  /** Straight down there may be nothing but water. So until the visitor has turned the planet by hand, the way down leads to the nearest capital; with the wheel, to the one nearest to the pointer. */
  function lead(x, y) {
    if (turned || guide && engine.view.zoom > .001) return;
    const {lon, lat} = engine.view, {tiles, capitals} = engine.world, d = x !== undefined && engine.ground(x, y) || direction(lon, lat);
    if (!capitals.length) return; guide = aim(capitals.map(id => tiles[id]).reduce((a, b) => dot(a.c, d) > dot(b.c, d) ? a : b));
  }
  /** Sets the zoom. On the first way down each step also goes the same share of the way that is left to the guide, on the way up the view stays. Later the ground under the pointer or between the
      fingers stays where it is. */
  function zoomed(z) {
    const v = engine.view, from = v.zoom;
    if (!turned) { v.zoom = z; if (guide && z > from) { const share = (z - from)/(1 - from); v.lon = short(v.lon + short(guide.lon - v.lon)*share); v.lat += (guide.lat - v.lat)*share; } return; }
    const was = anchor && engine.ground(anchor.x, anchor.y); v.zoom = z; const p = was && under(anchor.x, anchor.y); if (!p) return;
    const [dx, dy] = p.way(sub(was, p.c)); pull(-dx, -dy, anchor.x, anchor.y, 1);
  }
  /** Flies to a place; what is left out stays as it is. */
  function fly({lon = engine.view.lon, lat = engine.view.lat, zoom = engine.view.zoom}) {
    halt(); const from = {...engine.view}, to = {lon, lat: clamp(lat, -POLE, POLE), zoom}, far = Math.acos(clamp(dot(direction(from.lon, from.lat), direction(to.lon, to.lat)), -1, 1))*DEG;
    flight = {t: 0, time: .7 + .5*Math.min(1, Math.hypot(far/90, (zoom - from.zoom)*.8)), from, to, lon: short(lon - from.lon)};
  }
  function click(x, y, time, slop) {
    if (tap.to && time - tap.time < 500 && Math.hypot(x - tap.x, y - tap.y) < slop) return fly(tap.to);      // the second half of a double click means the same tile
    const tile = engine.pick(x, y); tap = {}; if (!tile) return; if (Planet.tap) { turned = true; Planet.tap(tile.id); return; }
    const to = {...aim(tile), zoom: goal < FAR ? 1 : goal}; tap = {x, y, time, to}; turned = true; fly(to);
  }

  // ---------------------------------------------------------------- mouse, fingers, pen
  const spot = e => { const box = canvas.getBoundingClientRect(); return [e.clientX - box.left, e.clientY - box.top]; };
  const grab = () => { canvas.style.cursor = fingers.size ? "grabbing" : "grab"; };
  /** The planet follows the fingers: their middle turns it, their distance zooms. Also called before a finger comes or goes, so that nothing jumps. */
  function follow() {
    const all = [...fingers.values()], n = all.length; if (!n) return;
    const mean = k => all.reduce((s, f) => s + f[k], 0)/n, x = mean("x"), y = mean("y"), a = mean("a"), b = mean("b");
    if (x !== a || y !== b) pull(x - a, y - b, (x + a)/2, (y + b)/2);
    if (n > 1) {
      const was = all.reduce((s, f) => s + Math.hypot(f.a - a, f.b - b), 0), is = all.reduce((s, f) => s + Math.hypot(f.x - x, f.y - y), 0);
      if (was > 20 && is > 20 && was !== is) zoomTo(goal + Math.log(is/was)/range(), {x, y}); else if (anchor) anchor = {x, y};
    }
    for (const f of all) { f.a = f.x; f.b = f.y; }
  }
  canvas.addEventListener("pointerdown", e => {
    if (e.button) return;                          // only the left button, a finger or the tip of a pen
    const [x, y] = spot(e), fast = spin && spin.speed > FLICK; follow(); halt(); canvas.setPointerCapture(e.pointerId); if (fingers.size) turned = true;
    press = fingers.size || fast ? null : {x, y, t: e.timeStamp, slop: e.pointerType === "touch" ? TAP : CLICK};      // a touch that only stops the turning planet is no click
    fingers.set(e.pointerId, {x, y, a: x, b: y}); trail = [{x, y, t: e.timeStamp}]; grab();
  });
  function move(e) {
    const f = fingers.get(e.pointerId); if (!f) return;
    if (e.type === "pointermove" && e.pointerType === "mouse" && !(e.buttons & 1)) return leave(e, true);      // the button came up where we could not see it
    [f.x, f.y] = spot(e); trail.push({x: f.x, y: f.y, t: e.timeStamp}); if (trail.length > 40) trail.splice(0, 20);
    if (press && Math.hypot(f.x - press.x, f.y - press.y) >= press.slop) { press = null; turned = true; }
  }
  function leave(e, lost) {
    const f = fingers.get(e.pointerId); if (!f) return; if (!lost) move(e);
    follow(); fingers.delete(e.pointerId); grab(); const was = press; press = null;
    if (fingers.size) { trail = []; pinched = e.timeStamp; return; }
    if (!lost) { if (was) { if (e.timeStamp - was.t < LONG) click(f.x, f.y, e.timeStamp, was.slop); } else if (e.timeStamp - pinched > 200) flick(e.timeStamp); }
  }
  /** The planet goes on as the finger moved during its last tenth of a second. */
  function flick(time) {
    const a = trail.find(p => time - p.t < 100), b = trail[trail.length - 1]; if (!a || time - a.t < 5 || still.matches) return;
    const s = 1000/(time - a.t), vx = (b.x - a.x)*s, vy = (b.y - a.y)*s, speed = Math.hypot(vx, vy), g = gear(b.x, b.y);
    if (speed > FLICK) spin = {lon: -vx/g.east*DEG, lat: vy/g.south*DEG, speed};
  }
  canvas.addEventListener("pointermove", move);
  canvas.addEventListener("pointerup", e => leave(e, false));
  for (const type of ["pointercancel", "lostpointercapture"]) canvas.addEventListener(type, e => leave(e, true));
  canvas.addEventListener("contextmenu", () => { for (const id of [...fingers.keys()]) leave({pointerId: id, timeStamp: 0}, true); });       // it swallows the end of a press
  canvas.addEventListener("touchstart", e => e.preventDefault(), {passive: false});        // otherwise the first pixels of a touch are kept back, and a long one opens a menu

  // ---------------------------------------------------------------- wheel and trackpad
  function wheel(e) {
    e.preventDefault(); const d = e.deltaY*(e.deltaMode === 1 ? 33 : e.deltaMode === 2 ? 800 : 1); if (!d) return;
    const [x, y] = spot(e), by = e.ctrlKey ? clamp(d, -20, 20)/100/range() : clamp(d, -200, 200)/600;        // a pinch on a trackpad comes as a wheel with ctrl: 100 times the logarithm of its scale
    halt(); if (by < 0) lead(x, y); zoomTo(goal - by, {x, y});
  }
  let grown = 1;                                   // Safari has events of its own for a pinch on a trackpad
  for (const el of [canvas, ...buttons]) {
    el.addEventListener("gesturestart", e => { e.preventDefault(); grown = e.scale; });
    el.addEventListener("gesturechange", e => {
      e.preventDefault(); if (fingers.size) return;
      const [x, y] = spot(e), by = Math.log(e.scale/grown)/range(); halt(); if (by > 0) lead(x, y); zoomTo(goal + by, {x, y}); grown = e.scale;
    });
  }

  // ---------------------------------------------------------------- keys, on the canvas and on the buttons
  function release() { for (const k of keys.values()) k.up = true; if (hold && typeof hold.by === "string") hold = null; }       // keys only: a press on a button moves the focus, too
  function down(e) {
    if (e.ctrlKey || e.metaKey || e.altKey) return release();         // belongs to the browser, and it may keep the keyup to itself
    const way = e.key === "+" || e.key === "=" ? 1 : e.key === "-" ? -1 : 0;
    if (ARROWS[e.key]) { if (!e.repeat || !keys.has(e.key)) { halt(); turned = true; keys.set(e.key, {t: 0, up: false}); } }
    else if (way) { if (!e.repeat) { nudge(way); hold = {way, t: 0, by: e.code}; } }
    else if (e.key === "Home") { turned = false; guide = null; fly(home); }
    else if (e.key === "Escape") fly({zoom: 0});
    else return;
    e.preventDefault();
  }
  function up(e) { const k = keys.get(e.key); if (k) k.up = true; if (hold && hold.by === e.code) hold = null; }
  for (const el of [canvas, ...buttons]) {
    el.addEventListener("wheel", wheel, {passive: false}); el.addEventListener("keydown", down); el.addEventListener("keyup", up); el.addEventListener("blur", release);
  }

  // ---------------------------------------------------------------- the two buttons
  for (const button of buttons) {
    const way = button === plus ? 1 : -1; let lifted = -1e9;
    button.addEventListener("pointerdown", e => { if (e.button) return; button.setPointerCapture(e.pointerId); button.classList.add("down"); nudge(way); hold = {way, t: 0, by: e.pointerId}; });
    for (const type of ["pointerup", "pointercancel", "lostpointercapture"]) button.addEventListener(type, e => { button.classList.remove("down"); lifted = e.timeStamp; if (hold && hold.by === e.pointerId) hold = null; });
    button.addEventListener("click", e => { if (!e.detail || e.timeStamp - lifted > 500) nudge(way); });       // keyboard and screen reader; the press of a pointer has done its work already
    button.addEventListener("contextmenu", e => e.preventDefault());
  }
  /** The buttons belong to the picture: they lie on its grid, and all their sizes are whole art pixels (at least 44 CSS pixels for each, and one that they share). At the end of the range a button is
      off, but keeps the focus. */
  function dress() {
    const {px} = engine.scale(), cut = canvas.clientWidth % px, last = px - cut < .01 ? 0 : cut, end = flight ? flight.to.zoom : goal;
    for (const [button, off] of [[plus, end > .999], [minus, end < .001]]) if (button && button.getAttribute("aria-disabled") !== String(off)) button.setAttribute("aria-disabled", off);
    if (worn === px + last || !buttons.length) return; worn = px + last;
    const t = Math.max(1, Math.round(3/px)), fit = n => n + (n + t)%2, sizes = {px: px + "px", last: last + "px", t, n: fit(Math.ceil(44/px) + 1), l: fit(Math.round(19/px)), m: Math.round(20/px), up: Math.ceil(72/px)}, style = buttons[0].parentElement.style;
    for (const [k, v] of Object.entries(sizes)) style.setProperty("--" + k, v); style.visibility = "visible";
  }

  // ---------------------------------------------------------------- once per picture
  function step(seconds) {
    const v = engine.view, dt = clamp(seconds, 0, .1), calm = still.matches; if (v.zoom !== seen.zoom) { goal = v.zoom; rush = 0; }       // somebody else has set the view
    follow();
    if (flight) {
      const {from, to, lon} = flight; flight.t = calm ? 1 : Math.min(1, flight.t + dt/flight.time);
      const soon = ease(Math.min(1, flight.t*1.25)), late = ease(flight.t), [a, z] = to.zoom > from.zoom ? [soon, late] : [late, soon];      // first over the place, then down; and up before it leaves
      v.lon = short(from.lon + lon*a); v.lat = from.lat + (to.lat - from.lat)*a; v.zoom = from.zoom + (to.zoom - from.zoom)*z; goal = v.zoom; rush = 0;
      if (flight.t === 1) { goal = v.zoom = to.zoom; flight = null; }
    }
    if (spin) {
      const q = Math.exp(-dt/FADE), way = FADE*(1 - q); v.lon = short(v.lon + spin.lon*way); v.lat = clamp(v.lat + spin.lat*way, -POLE, POLE);
      spin.lon *= q; spin.lat *= q; spin.speed *= q; if (spin.speed < HALT || calm) spin = null;
    }
    const want = [0, 0], q = calm ? 1 : 1 - Math.exp(-dt/.06), speed = Math.min(canvas.clientWidth, canvas.clientHeight)/3;
    for (const [key, k] of keys) { k.t += dt; if (k.up && k.t > NUDGE) keys.delete(key); else want.forEach((_, i) => { want[i] += ARROWS[key][i]; }); }
    drive = drive.map((d, i) => d + (want[i] - d)*q); if (Math.hypot(...drive) > .02) pull(drive[0]*speed*dt, drive[1]*speed*dt); else drive = [0, 0];
    if (hold) { hold.t += dt; if (hold.t > HOLD) { if (calm) { nudge(hold.way); hold.t = 0; } else zoomTo(goal + hold.way*RATE*dt); } }
    if (v.zoom !== goal || rush) {                 // a spring without swing, so that new steps join smoothly
      const w = fingers.size > 1 ? GRIP : SPRING, d = v.zoom - goal, q = Math.exp(-w*dt), k = (rush + w*d)*dt, z = goal + (d + k)*q; rush = (rush - w*k)*q;
      if (calm || Math.abs(z - goal) < .002 && Math.abs(rush) < .05) { zoomed(goal); rush = 0; } else zoomed(clamp(z, 0, 1));
    }
    if (turning && !calm) { pace = Math.min(1, pace + dt/3); v.lon = short(v.lon - 360/DAY*pace*pace*(3 - 2*pace)*dt); } else pace = 0;       // the planet turns to the east, so the view goes west
    if (fingers.size || keys.size || hold || flight || spin || v.zoom > .001) rest = 0; else if ((rest += dt) > PAUSE && !turning) { turning = true; turned = false; guide = null; }       // as at the start
    dress();
    const now = {...v, w: canvas.width, h: canvas.height}, fresh = Object.keys(now).some(k => now[k] !== seen[k]); seen = now; return fresh;
  }
  canvas.style.touchAction = "none"; grab(); dress();
  return {step, fly, halt};
};
})();
