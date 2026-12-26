// What the tools share: where the page of the planet lies, its scripts here in Node, and the page itself in a browser without a window. It is not called by itself.
import fs from "node:fs"; import http from "node:http"; import os from "node:os"; import path from "node:path"; import vm from "node:vm"; import {spawn} from "node:child_process"; import {fileURLToPath} from "node:url";
const at = process.argv.indexOf("--page");
/** The folder of the page. */
export const PAGE = path.resolve(at > 0 ? process.argv.splice(at, 2)[1] : path.join(path.dirname(fileURLToPath(import.meta.url)), "planet"));
export const NAMES = ["", "red", "yellow", "green", "blue"], TONES = ["#999", "#e33", "#d90", "#2a5", "#27f"], GROUND = {field: "#bcd", town: "#fc9", capital: "#f9c", land: "#fff", sea: "#224", forest: "#99c"};          // the owners, and colours for plans
export const kit = () => JSON.parse(fs.readFileSync(path.join(PAGE, "kit.json"), "utf8"));

/** Runs scripts of the page here and gives back its Planet. change: {file: [text, other text]}, to reach what a script keeps to itself. */
export function scripts(names, change = {}) {
  console.warn = () => {}; for (const n of names) { let s = fs.readFileSync(path.join(PAGE, n), "utf8"); if (change[n]) { const [a, b] = change[n]; if (!s.includes(a)) throw Error(`${n} has changed: "${a}" is not there any more`); s = s.replace(a, () => b); } vm.runInThisContext(s, n); }
  return globalThis.Planet;
}

const TYPES = {".html": "text/html", ".js": "text/javascript", ".json": "application/json"}, EXE = ["C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe", "C:/Program Files/Google/Chrome/Application/chrome.exe"], wait = ms => new Promise(r => setTimeout(r, ms));
/** Opens the page in Edge or Chrome, with an empty profile that is deleted afterwards. Gives { evaluate(js), errors, close() }. */
export async function open(width, height, query = "", scale = 1) {
  const server = http.createServer((q, r) => { const f = path.join(PAGE, q.url === "/" ? "index.html" : decodeURIComponent(q.url.split("?")[0])); fs.readFile(f, (e, b) => { r.writeHead(e ? 404 : 200, {"content-type": TYPES[path.extname(f)] || "text/plain"}); r.end(e ? "" : b); }); }); await new Promise(r => server.listen(0, "127.0.0.1", r));
  const exe = EXE.find(f => fs.existsSync(f)); if (!exe) throw Error("neither Edge nor Chrome is here"); const dir = fs.mkdtempSync(path.join(os.tmpdir(), "planet-")), p = spawn(exe, ["--headless=new", "--remote-debugging-port=0", "--user-data-dir=" + dir, "--no-first-run", "--no-default-browser-check", "--disable-extensions", "--mute-audio", "--use-angle=d3d11", "--ignore-gpu-blocklist", "about:blank"], {stdio: "ignore"});
  const close = async () => { p.kill(); server.close(); await wait(800); try { fs.rmSync(dir, {recursive: true, force: true, maxRetries: 8, retryDelay: 400}); } catch {} };
  try {
    let list; for (let i = 0; i < 80 && !list?.length; i++) { await wait(250); try { const port = fs.readFileSync(path.join(dir, "DevToolsActivePort"), "utf8").split("\n")[0]; list = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).filter(t => t.type === "page"); } catch {} } if (!list?.length) throw Error("the browser does not start");
    const sock = new WebSocket(list[0].webSocketDebuggerUrl), open = new Map(), errors = []; let n = 0; await new Promise((ok, no) => { sock.addEventListener("open", ok); sock.addEventListener("error", () => no(Error("no line to the browser"))); });
    sock.addEventListener("message", e => { const m = JSON.parse(e.data), d = m.params; if (m.id) { const [ok, no] = open.get(m.id); open.delete(m.id); m.error ? no(Error(m.error.message)) : ok(m.result); } else if (m.method === "Runtime.exceptionThrown") errors.push(d.exceptionDetails.exception?.description || d.exceptionDetails.text); else if (m.method === "Runtime.consoleAPICalled" && d.type === "error") errors.push(d.args.map(a => a.value ?? a.description).join(" ")); });
    const send = (method, params = {}) => new Promise((ok, no) => { open.set(++n, [ok, no]); sock.send(JSON.stringify({id: n, method, params})); }), evaluate = async js => { const r = await send("Runtime.evaluate", {expression: js, awaitPromise: true, returnByValue: true}); if (r.exceptionDetails) throw Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text); return r.result.value; };
    await send("Page.enable"); await send("Runtime.enable"); await send("Emulation.setDeviceMetricsOverride", {width, height, deviceScaleFactor: scale, mobile: width < 700}); 
    for (let i = 0; !await evaluate("!!globalThis.Planet?.ready").catch(() => 0); i++) {
      if (i % 20 === 0 && await evaluate("location.href").catch(() => "") === "about:blank") await send("Page.navigate", {url: `http://127.0.0.1:${server.address().port}/index.html${query}`});          // a browser that has just started now and then drops the first call: then once more
      if (i > 300) throw Error("the page does not get ready\n" + errors.join("\n")); await wait(100);
    }
    return {evaluate, errors, close, send};
  } catch (e) { await close(); throw e; }
}
