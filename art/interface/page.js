// Loads the sprites, the planet and the screens. ?s=<screen>&top=47&bottom=34. Left and right go through the screens. A finger on the levels moves them, on the skills it picks a pipe.
(async () => {
const P = "../planet-js/", get = (f, kind = "json") => fetch(f, {cache: "no-store"}).then(r => r.ok ? r[kind]() : null), script = src => new Promise((r, e) => { const s = document.createElement("script"); s.src = src; s.onload = r; s.onerror = e; document.body.append(s); });
globalThis.SPRITES = Object.fromEntries(await Promise.all(["letters", "letters-big", "signs", "signs-big", "tiles", "title", "units"].map(async n => [n, await get(`../../crates/kit/sprites/${n}.txt`, "text")])));
globalThis.LEVELS = await get("levels.json"); globalThis.BOARDS = await get("../../tests/golden/boards.json");
const striders = await get(P + "units-b-striders.json"); globalThis.Planet = {data: {"kit.json": await get(P + "kit.json"), "units-e-stacks.json": striders}};
for (const f of ["geo", "world", "net", "land", "sea", "fields", "woods", "city", "units", "marks", "air", "paint", "engine", "controls"]) await script(P + f + ".js"); await script("kit.js"); await script("planet.js");
Planet.demo = () => World.make(2, {start: {lon: 0, lat: 0}, land: [[0, 0, 12]]}); await script(P + "main.js"); while (!Planet.ready) await new Promise(r => setTimeout(r, 30)); await script("motion.js"); await script("screens.js"); Planet.show({});
const {SCREENS, STRIPS, metrics, heights} = Screens, ask = new URLSearchParams(location.search), screen = document.getElementById("screen"), g = screen.getContext("2d");
/** One picture as a line of digits, for run.mjs. */
globalThis.shot = (name, W, H, dpr, top, bottom) => { const m = metrics(W, H, dpr, top, bottom), p = (SCREENS[name] || STRIPS[name])(m); return {w: p.w, h: p.h, k: m.k, t: Array.from(p.t).join("")}; };
const C = Planet.PALETTE.map(c => [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16))), calm = matchMedia("(prefers-reduced-motion: reduce)"), names = Object.keys(SCREENS);
const size = () => { const d = devicePixelRatio || 1; return metrics(Math.round(innerWidth*d), Math.round(innerHeight*d), d, +ask.get("top") || 0, +ask.get("bottom") || 0); };
const show = p => { const m = size(), out = new ImageData(p.w, p.h); if (screen.width !== p.w || screen.height !== p.h) { screen.width = p.w; screen.height = p.h; screen.style.width = p.w*m.css + "px"; screen.style.height = p.h*m.css + "px"; } p.t.forEach((t, i) => out.data.set([...C[t], 255], i*4)); g.putImageData(out, 0, 0); };
// what moves: title, build and win come up when they open and after a tap; the levels follow the finger
let at = Math.max(0, names.indexOf(ask.get("s"))), begin = 0, now = 3, highs = null, hand = 0;
const frame = t => { requestAnimationFrame(frame); const name = names[at], ms = calm.matches ? 1e4 : t - begin; if (name === "levels") { const to = heights(size(), now); highs = !highs || calm.matches ? to : highs.map((h, i) => Motion.follow(h, to[i])); show(SCREENS.levels(size(), {now, highs})); } else if (["title", "build", "win"].includes(name) && ms < 2500) show(SCREENS[name](size(), {ms})); };
const go = () => { begin = performance.now(); highs = null; document.title = "Krateron: " + names[at]; show(SCREENS[names[at]](size(), names[at] === "skills" ? {hand} : undefined)); };
if (!ask.has("quiet")) {
  go(); requestAnimationFrame(frame); addEventListener("resize", go); addEventListener("keydown", e => { if (!["ArrowRight", "ArrowLeft"].includes(e.key)) return; at = (at + (e.key === "ArrowRight" ? 1 : names.length - 1)) % names.length; go(); });
  const finger = e => { if (names[at] === "levels" && (e.buttons || e.type === "pointerdown")) now = Math.max(0, Math.min(16, Math.floor(e.clientX/innerWidth*17))); if (names[at] === "skills" && (e.buttons || e.type === "pointerdown")) { hand = Math.max(0, Math.min(8, Math.floor(e.clientX/innerWidth*9))); if (e.type === "pointermove") go(); } }; addEventListener("pointermove", finger); addEventListener("pointerdown", e => { finger(e); if (names[at] !== "levels") go(); });
}
globalThis.READY = true;
})();
