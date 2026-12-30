// A character from its solid in ../characters, in a mood, as rows of tones for badges.py.
// BIG=0.5 node figure.mjs hood glad [right] [middle]: so much further right than in a talk, and how low its middle lies, in its measures.
// [paint]: Hood's cloth is painted flat on the picture, 6 to the right where the middle is at 41. It has to go along.
import {render, W, H} from '../characters/carve.mjs'
import {MOODS, CALM} from '../characters/moods.mjs'
const [name, mood, right, middle, paint] = process.argv.slice(2), TONE = 'ndstgpfw'
const st = mood === 'calm' ? CALM[name][0] : MOODS[name][mood].loop[0]
const o = render(name, {st, view: {CX: 52 + +(right || 0), CY: +(middle || 55), ...(paint ? {dx: +paint} : {})}})
const rows = Array.from({length: H}, (_, y) => Array.from({length: W}, (_, x) => TONE[o[y * W + x]] ?? '.').join(''))
console.log(JSON.stringify(rows))
