// Makes data.js: the engine of this page, and the letters, signs, sounds and the ring of the repo. node build.mjs, node build.mjs open
// The engine is the game at one commit with engine.diff on top. It is built in target/interface, nothing of it is committed.
import fs from 'fs'
import {execFileSync} from 'child_process'
import {render} from '../characters/carve.mjs'
const FROM = '34936c3', here = import.meta.dirname
const run = (cwd, name, ...a) => execFileSync(name, a, {cwd, stdio: ['ignore', 'pipe', 'inherit']}).toString().trim()
const root = run(here, 'git', 'rev-parse', '--show-toplevel'), engine = root + '/target/interface'
fs.rmSync(engine + '/crates', {recursive: true, force: true}); fs.mkdirSync(engine, {recursive: true})
run(root, 'git', 'archive', '-o', 'target/interface/game.tar', FROM, 'crates', 'Cargo.toml', 'Cargo.lock', 'LICENSE', 'rust-toolchain.toml')
run(engine, 'tar', '-xf', 'game.tar')
run(root, 'git', 'apply', '--directory=target/interface', 'art/source/interface/engine.diff')
run(engine, 'cargo', 'build', '--release', '-p', 'concept', '--target', 'wasm32-unknown-unknown', '--target-dir', 'target')
const base64 = f => fs.readFileSync(f).toString('base64'), sprites = {}, sounds = {}
for (const n of ['letters', 'letters-big', 'signs', 'signs-big', 'tiles', 'figures', 'units']) sprites[n] = fs.readFileSync(`${engine}/crates/kit/sprites/${n}.txt`, 'utf8')
for (const f of fs.readdirSync(root + '/shell/sounds')) if (f.endsWith('.wav')) sounds[f.slice(0, -4)] = base64(root + '/shell/sounds/' + f)
fs.writeFileSync(here + '/data.js', `// Made by build.mjs.
const SPRITES = ${JSON.stringify(sprites)}
const SOUNDS = ${JSON.stringify(sounds)}
const GUIDES = ${JSON.stringify({ring: Buffer.from(render('ring')).toString('base64')})}
const WASM = "${base64(engine + '/target/wasm32-unknown-unknown/release/concept.wasm')}"
`)
if (process.argv[2] === 'open') { const [name, ...a] = {win32: ['cmd', '/c', 'start', ''], darwin: ['open']}[process.platform] ?? ['xdg-open']; execFileSync(name, [...a, here + '/index.html']) }
