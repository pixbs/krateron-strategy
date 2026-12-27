// The files of shell/sounds. A browser makes no sound before the first touch, so nothing is loaded before it.
const NAMES = 'tap no choose step claim-1 claim-2 claim-3 claim-4 claim-5 build rank take dark base-taken turn rival win loss'
// No more at once, and in milliseconds how late a sound may come: after that it is left out.
const MOST = 2, LATE = 50
let context
const loaded = {}, voices = []

// The silent switch of an iPhone counts, and music of another app goes on.
if (navigator.audioSession) navigator.audioSession.type = 'ambient'

async function load(name) {
  const file = await fetch(`sounds/${name}.wav`)
  return context.decodeAudioData(await file.arrayBuffer())
}

function touched() {
  if (!context) {
    context = new AudioContext()
    for (const name of NAMES.split(' ')) {
      loaded[name] = load(name)
      loaded[name].catch(() => {}) // Without its file the game is silent, not broken.
    }
  }
  if (context.state !== 'running' && !document.hidden) context.resume()
}
// An iPhone counts a finger only when it goes up.
for (const kind of ['pointerdown', 'pointerup', 'keydown']) addEventListener(kind, touched, { capture: true })
document.addEventListener('visibilitychange', () => { document.hidden ? context?.suspend() : context?.resume() })

function start(buffer, volume) {
  if (voices.length === MOST) {
    // Down to nothing in 5 ms, for a sound that is cut off clicks.
    const { source, gain } = voices.shift(), end = context.currentTime + 0.005
    gain.gain.setValueAtTime(gain.gain.value, context.currentTime)
    gain.gain.linearRampToValueAtTime(0, end)
    source.stop(end)
  }
  const source = new AudioBufferSourceNode(context, { buffer }), gain = new GainNode(context, { gain: volume })
  const voice = { source, gain }
  source.connect(gain).connect(context.destination)
  source.onended = () => { if (voices.includes(voice)) voices.splice(voices.indexOf(voice), 1) }
  voices.push(voice)
  source.start()
}

/** Starts the sounds of these lines: a name, and "half" behind it if it is half as loud. */
export function play(lines) {
  const asked = performance.now()
  for (const line of lines) {
    const [name, half] = line.split(' ')
    loaded[name]?.then((buffer) => {
      if (!document.hidden && performance.now() - asked < LATE) start(buffer, half ? 0.5 : 1)
    }, () => {})
  }
}
