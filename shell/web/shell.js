// The web shell: hands touches, keys and time to the game and shows its picture. No game logic here.
// The other side is crates/web.
import { context, play } from './sound.js'
import { sing } from './music.js'
import { show } from './controls.js'

const canvas = document.getElementById('picture'), brush = canvas.getContext('2d', { alpha: false })
const options = new URLSearchParams(location.search), KEEP = 'krateron'
const { instance } = await WebAssembly.instantiate(await (await fetch('krateron.wasm')).arrayBuffer())
const game = instance.exports

const read = (at) => new TextDecoder().decode(new Uint8Array(game.memory.buffer, at, game.text_length()))
const write = (text) => {
  const bytes = new TextEncoder().encode(text), at = game.text(bytes.length)
  new Uint8Array(game.memory.buffer, at, bytes.length).set(bytes)
}
// Site data can be blocked: then the game runs and forgets.
const kept = () => { try { return localStorage.getItem(KEEP) ?? '' } catch { return '' } }
const keep = (text) => { try { localStorage.setItem(KEEP, text) } catch {} }

/** In the first language of the browser that the game knows, until the player chooses another one. `?lang=uk` to look at one, whatever he has chosen. */
function speak() {
  write(options.get('lang') ?? navigator.languages.join())
  game.language(options.has('lang'))
}
/** The page tells which language the game speaks now. */
function tell() {
  const [language, name] = read(game.about()).split('\n')
  document.documentElement.lang = language
  canvas.ariaLabel = name
}
speak()

// The sketch: nothing is kept.
const MOMENTS = ['start', 'middle', 'all'], BAR = 44
const scene = true, chosen = { looks: 0, moments: 1 }
const begin = (name) => { write(name); game.start_scene() }
begin('turn-middle')
tell()

function measure() {
  const box = getComputedStyle(document.body), side = (name) => parseFloat(box.getPropertyValue(`padding-${name}`)) || 0
  game.screen(Math.round(innerWidth * devicePixelRatio), Math.round((innerHeight - BAR) * devicePixelRatio), devicePixelRatio, side('top'), side('right'), side('bottom'), side('left'))
  wake()
}

let waiting = 0, last = 0
/** Draws in the next frame of the browser. The game sleeps until then. */
function wake() {
  clearTimeout(waiting)
  waiting = 0
  if (!wake.asked) { wake.asked = true; requestAnimationFrame(draw) }
}
function draw(now) {
  wake.asked = false
  const seconds = Math.min(0.1, (now - last) / 1000)
  last = now
  game.time(Date.now() / 1000)
  if (game.frame(seconds)) {
    const width = game.picture_width(), height = game.picture_height(), size = game.scale() / devicePixelRatio
    if (canvas.width !== width || canvas.height !== height) Object.assign(canvas, { width, height })
    Object.assign(canvas.style, { width: `${width * size}px`, height: `${height * size}px` })
    brush.putImageData(new ImageData(new Uint8ClampedArray(game.memory.buffer, game.picture(), width * height * 4), width, height), 0, 0)
    document.documentElement.dataset.ready = ''
  }
  const saved = read(game.save())
  if (saved && !scene) keep(saved)
  if (saved) tell()
  const sounds = read(game.sounds())
  if (sounds) play(sounds.split('\n'))
  sing(read(game.music()), context)
  show(read(game.controls()), read(game.said()), game.scale() / devicePixelRatio, (line) => { game.control(line); leave(); wake() })
  const strength = game.tap()
  if (strength) navigator.vibrate?.(strength * 8)
  const next = game.next()
  if (next === 0) wake()
  else if (next > 0) waiting = setTimeout(wake, next * 1000)
}

/** Opens the address the game asks for. At once: a browser lets only the hand that taps open a tab. */
function leave() {
  const address = read(game.link())
  if (address) open(address, '_blank', 'noopener')
}

const point = (event) => [event.offsetX * devicePixelRatio, event.offsetY * devicePixelRatio]
const hand = (kind) => (event) => { game.pointer(kind, event.pointerId, ...point(event)); wake() }
canvas.addEventListener('pointerdown', (event) => { canvas.setPointerCapture(event.pointerId); hand(0)(event) })
canvas.addEventListener('pointermove', (event) => hand(event.buttons || event.pointerType !== 'mouse' ? 1 : 4)(event))
canvas.addEventListener('pointerup', (event) => { hand(2)(event); leave() })
canvas.addEventListener('pointercancel', hand(3))
canvas.addEventListener('contextmenu', (event) => event.preventDefault())
canvas.addEventListener('wheel', (event) => {
  event.preventDefault()
  game.wheel(...point(event), -event.deltaY / (event.deltaMode ? 3 : 100))
  wake()
}, { passive: false })

const KEYS = { ArrowLeft: 0, ArrowRight: 1, ArrowUp: 2, ArrowDown: 3, Enter: 4, Escape: 5, Backspace: 6, Tab: 7, ' ': 8 }, LETTERS = { m: 9, h: 10 }
canvas.addEventListener('keydown', (event) => {
  const letter = event.key.toLowerCase(), held = event.ctrlKey || event.metaKey
  const key = held && letter === 'z' ? 6 : KEYS[event.key] ?? (held || event.altKey ? undefined : LETTERS[letter])
  if (key === undefined || (event.key === 'Tab' && event.shiftKey)) return
  event.preventDefault()
  // Enter that is held down counts once: it can be the key that has to be held.
  if (event.repeat && event.key === 'Enter') return
  game.key(key)
  leave()
  wake()
})
const free = () => { game.key_up(); wake() }
canvas.addEventListener('keyup', (event) => { if (event.key === 'Enter') free() })
canvas.addEventListener('blur', free)

const calm = matchMedia('(prefers-reduced-motion: reduce)'), slow = () => { game.still(calm.matches); wake() }
calm.addEventListener('change', slow)
document.addEventListener('visibilitychange', () => { game.away(document.hidden); wake() })
addEventListener('languagechange', () => { if (!options.has('lang')) speak(); tell(); wake() })
addEventListener('resize', measure)
slow()
measure()
canvas.focus()

function mark() {
  for (const [id, at] of Object.entries(chosen)) [...document.getElementById(id).children].forEach((button, i) => { button.ariaPressed = i === at })
}
for (const id of ['looks', 'moments']) {
  document.getElementById(id).addEventListener('click', (event) => {
    const at = [...event.currentTarget.children].indexOf(event.target)
    if (at < 0) return
    chosen[id] = at
    if (id === 'looks') game.sketch(0, at)
    else {
      // Only the screen of the skills knows this name.
      const open = read(game.controls()).includes('Salvage')
      begin(`${open ? 'trails' : 'turn'}-${MOMENTS[at]}`)
      slow()
      measure()
    }
    mark()
    canvas.focus()
    wake()
  })
}
// The next sign for the key. It stands in the match, so the tree closes.
let sign = 0
document.getElementById('sign').addEventListener('click', () => {
  const names = read(game.controls()).split('\n'), back = names.findIndex((line) => line.endsWith(' Back'))
  if (names.join().includes('Salvage')) game.control(back)
  else game.sketch(1, ++sign)
  canvas.focus()
  wake()
})
mark()
