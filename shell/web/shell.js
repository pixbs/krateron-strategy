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
  const [language, name, text] = read(game.about()).split('\n')
  document.documentElement.lang = language
  canvas.ariaLabel = name
  document.querySelector('meta[name=description]').content = text
}
speak()

write(options.get('scene') ?? '')
let scene = options.has('scene') && game.start_scene()
if (!scene) { game.sketch(0, false); scene = true }
tell()
const bar = document.getElementById('bar')

function measure() {
  canvas.style.top = `${bar.offsetHeight}px`
  document.getElementById('controls').style.transform = `translateY(${bar.offsetHeight}px)`
  const box = getComputedStyle(document.body), side = (name) => parseFloat(box.getPropertyValue(`padding-${name}`)) || 0
  game.screen(Math.round(innerWidth * devicePixelRatio), Math.round((innerHeight - bar.offsetHeight) * devicePixelRatio), devicePixelRatio, 0, side('right'), side('bottom'), side('left'))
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
// A mouse wheel comes in whole notches. What does not is two fingers on a trackpad.
const mac = /Mac/.test(navigator.platform)
let pad = false, rolled = -1e9
canvas.addEventListener('wheel', (event) => {
  event.preventDefault()
  const { deltaX, deltaY, wheelDeltaY = 0 } = event
  if (event.ctrlKey) game.wheel(...point(event), Math.max(-1, Math.min(1, -deltaY / 15)))
  else {
    if (event.timeStamp - rolled > 250) {
      const notched = mac ? deltaY % 1 !== 0 && wheelDeltaY % 12 === 0 : wheelDeltaY % 120 === 0 && wheelDeltaY !== -3 * deltaY
      pad = event.deltaMode === 0 && (deltaX !== 0 || !notched)
    }
    rolled = event.timeStamp
    if (pad) game.slide(-deltaX * devicePixelRatio, -deltaY * devicePixelRatio)
    else game.wheel(...point(event), -deltaY / (event.deltaMode ? 3 : 100))
  }
  wake()
}, { passive: false })
// Safari tells of a pinch on a trackpad in its own way.
let wide = 1
canvas.addEventListener('gesturestart', (event) => { event.preventDefault(); wide = 1 })
canvas.addEventListener('gesturechange', (event) => {
  event.preventDefault()
  if (matchMedia('(pointer: coarse)').matches) return
  game.wheel(...point(event), Math.log(event.scale / wide) * 5)
  wide = event.scale
  wake()
})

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

const keys = [...bar.querySelectorAll('button')]
const press = (group, chosen) => keys.filter((key) => key.dataset[group]).forEach((key) => { key.ariaPressed = key === chosen })
let here = '0'
keys.forEach((key) => key.addEventListener('click', () => {
  const { screen, way, follow } = key.dataset
  if (screen) { game.sketch(Number(screen), screen === here); here = screen; press('screen', key); slow(); measure() }
  if (way) { game.switch(0, way === 'b'); press('way', key) }
  if (follow) { const on = key.ariaPressed !== 'true'; game.switch(1, on); key.ariaPressed = on }
  wake()
  canvas.focus()
}))
