// The one song that the game names, in a loop. `song.js` makes it, with a second more at both ends.

// How loud, how much of that is left while a win or a loss sounds, and in seconds how long one song goes over into
// another, how fast it is silent, and how fast it steps back and comes again.
const LOUD = 0.6, LOW = 1 / 7, FADE = 1.5, OFF = 0.05, BACK = 0.1, AGAIN = 0.8
let asked = '', playing, all, maker

/** Never comes back if another song is asked for meanwhile. */
async function make(context, name) {
  const worker = maker = new Worker('song.js', { name })
  const file = await new Promise((done, failed) => { worker.onmessage = ({ data }) => done(data); worker.onerror = failed })
  worker.terminate()
  return context.decodeAudioData(file)
}

function start(context, text, buffer, seconds) {
  if (!all) {
    all = new GainNode(context, { gain: LOUD })
    all.connect(context.destination)
  }
  const source = new AudioBufferSourceNode(context, { buffer, loop: true, loopStart: 1, loopEnd: 1 + seconds })
  const gain = new GainNode(context, { gain: 0 })
  source.connect(gain).connect(all)
  // A song takes 55 MB: nothing holds it once it is over.
  source.onended = () => gain.disconnect()
  gain.gain.setValueAtTime(0, context.currentTime)
  gain.gain.linearRampToValueAtTime(1, context.currentTime + FADE)
  source.start(0, 1)
  return { text, source, gain }
}

function stop(context, seconds) {
  if (!playing) return
  const { source, gain } = playing, end = context.currentTime + seconds
  gain.gain.cancelScheduledValues(context.currentTime)
  gain.gain.setValueAtTime(gain.gain.value, context.currentTime)
  gain.gain.linearRampToValueAtTime(0, end)
  source.stop(end)
  playing = undefined
}

/** Plays the song of this text, `thaw 144`: its name and its length in seconds. Without a text it is silent.
 *  Called with every frame. There is no `context` before the first touch. */
export async function sing(text, context) {
  if (!context || text === asked) return
  asked = text
  maker?.terminate()
  if (!text) return stop(context, OFF)
  const [name, seconds] = text.split(' ')
  // Without a song the game is silent, not broken.
  const buffer = playing?.text !== text && await make(context, name).catch(() => {})
  // Meanwhile another one may be asked for, or this one plays already.
  if (text !== asked || playing?.text === text) return
  stop(context, FADE)
  if (buffer) playing = start(context, text, buffer, Number(seconds))
}

/** Something more important sounds for so many seconds. */
export function stepBack(seconds, context) {
  if (!all) return
  const { gain } = all, now = context.currentTime
  gain.cancelScheduledValues(now)
  gain.setValueAtTime(gain.value, now)
  gain.linearRampToValueAtTime(LOUD * LOW, now + BACK)
  gain.setValueAtTime(LOUD * LOW, now + seconds)
  gain.linearRampToValueAtTime(LOUD, now + seconds + AGAIN)
}
