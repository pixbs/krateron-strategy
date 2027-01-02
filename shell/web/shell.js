// The web shell: hands touches, keys and time to the game and shows its picture. No game logic here.
// The other side is crates/web.
import { context, play } from './sound.js'
import { sing } from './music.js'
import { show } from './controls.js'

const canvas = document.getElementById('picture'), brush = canvas.getContext('2d', { alpha: false })
const options = new URLSearchParams(location.search), KEEP = 'krateron'
const { instance } = await WebAssembly.instantiateStreaming(fetch('krateron.wasm'))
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
  const [language, name, text] = read(game.about()).split('\n')
  document.documentElement.lang = language
  document.title = canvas.ariaLabel = name
  document.querySelector('meta[name=description]').content = text
}
const asked = new Set()
/** Loads the words of the language that the game lacks, if it lacks one: whether they have come. English is always there. */
async function load() {
  const language = read(game.lacks()), file = `words/${language}.txt`
  if (!language || asked.has(language)) return
  asked.add(language)
  const words = await fetch(file, { signal: AbortSignal.timeout(15000) }).then((answer) => answer.ok ? answer.text() : '').catch(() => '')
  asked.delete(language)
  write(words || language)
  game.bring()
  // sw.js keeps it for a start without a net.
  if (words) try { await (await caches.open('krateron-spoken')).put(file, new Response()) } catch {}
  return !!words
}
speak()

let scene = false
function start() {
  write(options.get('scene') ?? '')
  scene = options.has('scene') && game.start_scene()
  if (!scene) { write(kept()); game.start() }
}
start()
// Once more, so that the first word is said in this language.
if (await load()) start()
tell()

function measure() {
  const box = getComputedStyle(document.body), side = (name) => parseFloat(box.getPropertyValue(`padding-${name}`)) || 0
  game.screen(Math.round(innerWidth * devicePixelRatio), Math.round(innerHeight * devicePixelRatio), devicePixelRatio, side('top'), side('right'), side('bottom'), side('left'))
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
  const start = performance.now()
  if (game.frame(seconds)) {
    game.took((performance.now() - start) / 1000)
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
  load().then((came) => { if (came !== undefined) { tell(); wake() } })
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
  // The mode first: Firefox tells lines only to who asks for it.
  const kind = event.deltaMode ? 1 : event.ctrlKey ? 2 : 0
  game.wheel(...point(event), event.deltaX, event.deltaY, event.wheelDeltaX ?? 0, event.wheelDeltaY ?? 0, kind, event.timeStamp)
  wake()
}, { passive: false })
// Safari tells of two fingers that pinch on a trackpad in its own way. On a phone the pointers have told it already.
let wide = 1
const pinch = (event) => {
  event.preventDefault()
  if (matchMedia('(pointer: coarse)').matches) return
  game.wheel(...point(event), 0, -100 * Math.log(event.scale / wide), 0, 0, 2, event.timeStamp)
  wide = event.scale
  wake()
}
canvas.addEventListener('gesturestart', (event) => { wide = event.scale; event.preventDefault() })
canvas.addEventListener('gesturechange', pinch)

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

// A start without a net: the build is kept, and the language that was loaded by now. On this machine only with
// `?offline`, so that nobody looks at an old build. A preview has no sw.js at all.
if (!['localhost', '127.0.0.1'].includes(location.hostname) || location.search === '?offline') {
  navigator.serviceWorker?.register('sw.js').catch(() => {})
}
