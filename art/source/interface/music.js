// Quiet music under the game: two slow chords that breathe, and now and then one of the five notes of the claims. Darker while a rival moves.
// It is made while it plays, so nothing is loaded and it never repeats the same way.
const TUNE = [[110, 164.8, 220], [98, 146.8, 246.9], [130.8, 196, 261.6], [87.3, 130.8, 220]], NOTES = [440, 523.3, 587.3, 659.3, 784]
let score = null
const music = () => {
  if (!audio || audio.state !== 'running') return
  if (!score) {
    const out = new GainNode(audio, {gain: 0}), dark = new BiquadFilterNode(audio, {type: 'lowpass', frequency: 900, Q: .4}), echo = new DelayNode(audio, {delayTime: .47, maxDelayTime: 1}), again = new GainNode(audio, {gain: .42})
    dark.connect(out).connect(audio.destination); echo.connect(again).connect(echo); echo.connect(dark); score = {out, dark, echo, chord: audio.currentTime + .1, note: audio.currentTime + 2, i: 0}
  }
  const now = audio.currentTime, on = G.music ? .5 : 0; if (score.on !== on) { score.on = on; score.out.gain.cancelScheduledValues(now); score.out.gain.setTargetAtTime(on, now, .5) }
  const blue = G.screen === 'match' && !G.info.own; if (score.blue !== blue) { score.blue = blue; score.dark.frequency.setTargetAtTime(blue ? 380 : 900, now, .8) }
  if (score.chord < now - 5) score.chord = now + .1; if (score.note < now - 5) score.note = now + 1
  while (score.chord < now + .5) { const at = score.chord; TUNE[score.i++ % TUNE.length].forEach((f, k) => { for (const off of [-1.5, 1.5]) tone(f, at, 10, .045 - k * .008, 'triangle', off, 3.5, score.dark) }); score.chord += 7.5 }
  while (score.note < now + .5) { if (Math.random() < .62) { const f = NOTES[Math.floor(Math.random() * 5)] * (Math.random() < .25 ? .5 : 1); tone(f, score.note, 1.6, .05, 'sine', 0, .01, score.dark); tone(f, score.note, 1.2, .03, 'sine', 0, .01, score.echo) } score.note += [.47, .94, 1.88, 2.82][Math.floor(Math.random() * 4)] }
}
/** One note: it comes in `rise` seconds and is gone after `long`. */
const tone = (f, at, long, loud, type, off, rise, to) => { const o = new OscillatorNode(audio, {type, frequency: f, detune: off * 4}), g = new GainNode(audio, {gain: 0}); g.gain.setValueAtTime(0, at); g.gain.linearRampToValueAtTime(loud, at + rise); g.gain.linearRampToValueAtTime(0.0001, at + long); o.connect(g).connect(to); o.start(at); o.stop(at + long + .05) }
