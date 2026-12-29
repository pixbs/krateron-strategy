import { stepBack } from './music.js'

// The files of shell/sounds. A browser makes no sound before the first touch, so nothing is loaded before it.
// The notes of a voice, "voice-" in front, are loaded when the game says who will speak: not at all with sound off.
const NAMES = 'tap no choose step claim-1 claim-2 claim-3 claim-4 claim-5 build rank take dark base-taken turn rival win loss'
// No more at once, and in milliseconds how late a sound may come: after that it is left out.
const MOST = 3, LATE = 50
export let context
const wanted = new Set(NAMES.split(' ')), loaded = {}, voices = []

// The silent switch of an iPhone counts, and music of another app goes on.
if (navigator.audioSession) navigator.audioSession.type = 'ambient'

async function load(name) {
  const file = await fetch(`sounds/${name}.wav`)
  return context.decodeAudioData(await file.arrayBuffer())
}

function want(name) {
  wanted.add(name)
  if (!context || loaded[name]) return
  loaded[name] = load(name)
  loaded[name].catch(() => {}) // Without its file the game is silent, not broken.
}

// At the rate of the songs, so that none has to be brought to another one, which takes longer than a slow phone has.
// The sounds have less. A browser that refuses it takes its own.
function open() {
  try { return new AudioContext({ sampleRate: 32000 }) } catch { return new AudioContext() }
}

function touched() {
  if (!context) {
    context = open()
    wanted.forEach(want)
  }
  if (context.state !== 'running' && !document.hidden) context.resume()
}
// An iPhone counts a finger only when it goes up.
for (const kind of ['pointerdown', 'pointerup', 'keydown']) addEventListener(kind, touched, { capture: true })
document.addEventListener('visibilitychange', () => { document.hidden ? context?.suspend() : context?.resume() })

// A letter of who speaks: beside the others, and over by itself.
function speak(buffer) {
  const source = new AudioBufferSourceNode(context, { buffer })
  source.connect(context.destination)
  source.start()
}

function start(buffer, volume, rate) {
  if (voices.length === MOST) {
    // Down to nothing in 5 ms, for a sound that is cut off clicks.
    const { source, gain } = voices.shift(), end = context.currentTime + 0.005
    gain.gain.setValueAtTime(gain.gain.value, context.currentTime)
    gain.gain.linearRampToValueAtTime(0, end)
    source.stop(end)
  }
  const source = new AudioBufferSourceNode(context, { buffer, playbackRate: rate }), gain = new GainNode(context, { gain: volume })
  const voice = { source, gain }
  source.connect(gain).connect(context.destination)
  source.onended = () => { if (voices.includes(voice)) voices.splice(voices.indexOf(voice), 1) }
  voices.push(voice)
  source.start()
}

/** Starts the sounds of these lines: a name, behind it "half" if it is half as loud, "load" if it is for later,
 *  and a number if it is higher or lower: 103 is 3 percent higher. */
export function play(lines) {
  const asked = performance.now()
  for (const line of lines) {
    const [name, ...how] = line.split(' ')
    if (how[0] === 'load') { want(name); continue }
    loaded[name]?.then((buffer) => {
      if (document.hidden || performance.now() - asked >= LATE) return
      if (name.startsWith('voice-')) speak(buffer)
      else start(buffer, how[0] === 'half' ? 0.5 : 1, (Number(how.at(-1)) || 100) / 100)
      if (name === 'win' || name === 'loss') stepBack(buffer.duration, context)
    }, () => {})
  }
}
