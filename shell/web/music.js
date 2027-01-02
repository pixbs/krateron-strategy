// The one song that the game names, in a loop. `song.js` makes it part by part, and it sounds from the first one on.

// How loud, how much of that is left while a win or a loss sounds, and in seconds how long one song goes over into
// another, how fast it is silent, and how fast it steps back and comes again.
const LOUD = 0.6, LOW = 1 / 7, FADE = 1.5, OFF = 0.05, BACK = 0.1, AGAIN = 0.8
// Samples a second. In seconds how soon a part can sound, and how far ahead of what is heard parts are laid.
const RATE = 32000, SOON = 0.05, AHEAD = 4
let asked = '', playing, all, maker

function begin(context, text, seconds) {
  if (!all) {
    all = new GainNode(context, { gain: LOUD })
    all.connect(context.destination)
  }
  const gain = new GainNode(context, { gain: 0 }), now = context.currentTime
  gain.connect(all)
  gain.gain.setValueAtTime(0, now)
  gain.gain.linearRampToValueAtTime(1, now + FADE)
  // All in samples: when its first one sounds, and how many are made and laid to be heard.
  return { text, gain, start: soon(context), buffer: room(seconds * RATE), made: 0, laid: 0, sources: new Set() }
}

/** The next sample that can still be laid. Whole ones only: then no seam is heard. */
const soon = (context) => Math.ceil((context.currentTime + SOON) * RATE)

const room = (length) => new AudioBuffer({ numberOfChannels: 2, length, sampleRate: RATE })

/** Lays what is made behind what sounds already. Once all of it is made, the whole song goes on from there in a loop. */
function lay(context, song) {
  const { buffer, made, laid, gain, sources } = song, whole = made === buffer.length
  const due = song.start + laid, next = soon(context)
  if (!whole && due - next > AHEAD * RATE) return
  // The next part was not there in time: all that follows comes later.
  if (due < next) song.start += next - due
  let part = buffer
  if (!whole) {
    part = room(made - laid)
    for (const side of [0, 1]) part.copyToChannel(buffer.getChannelData(side).subarray(laid, made), side)
  }
  const source = new AudioBufferSourceNode(context, { buffer: part, loop: whole })
  source.connect(gain)
  sources.add(source)
  // A song takes 32 MB: nothing holds it once it is over.
  source.onended = () => { if (sources.delete(source) && !sources.size && song !== playing) gain.disconnect() }
  source.start((song.start + laid) / RATE, whole ? laid / RATE : 0)
  song.laid = made
}

function stop(context, seconds) {
  if (!playing) return
  const { sources, gain } = playing, end = context.currentTime + seconds
  gain.gain.cancelScheduledValues(context.currentTime)
  gain.gain.setValueAtTime(gain.gain.value, context.currentTime)
  gain.gain.linearRampToValueAtTime(0, end)
  for (const source of sources) source.stop(end)
  playing = undefined
}

/** Plays the song of this text, `thaw 144`: its name and its length in seconds. Without a text it is silent.
 *  Called with every frame. There is no `context` before the first touch. */
export function sing(text, context) {
  if (!context || text === asked) return
  asked = text
  maker?.terminate()
  if (!text) return stop(context, OFF)
  // It plays still: another one was asked for meanwhile and did not come.
  if (playing?.text === text && playing.made === playing.buffer.length) return
  const [name, seconds] = text.split(' '), worker = maker = new Worker('song.js', { name })
  let song
  worker.onmessage = ({ data: sides }) => {
    // What an ended worker had sent already.
    if (worker !== maker || text !== asked) return
    if (!song) {
      stop(context, FADE)
      // Without a song the game is silent, not broken.
      if (!sides) return
      song = playing = begin(context, text, Number(seconds))
    }
    if (!sides) return
    sides.forEach((side, at) => song.buffer.copyToChannel(side, at, song.made))
    song.made += sides[0].length
    lay(context, song)
    if (song.made === song.buffer.length) worker.terminate()
  }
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
