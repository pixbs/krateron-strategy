// A character from its solid in ../characters as rows of tones, for badges.py: in any mood, from any side.
// BIG=0.5 node figure.mjs hood mood=glad yaw=-0.4 head=0.1 right=11 middle=46
//   mood    calm, or one of NAMES in ../characters/moods.mjs
//   step    which pose of the mood's loop: Hood's cloth is narrower in some
//   yaw     from where one looks, in radians. Left out: as in a talk. 0 is from the front
//   head    the head turned so much further
//   right, middle   where the figure stands in the picture, in the measures of a talk
import {render, W, H} from '../characters/carve.mjs'
import {MOODS, CALM} from '../characters/moods.mjs'
const [name, ...rest] = process.argv.slice(2), TONE = 'ndstgpfw'
const o = Object.fromEntries(rest.map(pair => pair.split('=')))
const loop = !o.mood || o.mood === 'calm' ? [CALM[name][CALM[name].length >> 1]] : MOODS[name][o.mood].loop
const pose = loop[+(o.step || 0) % loop.length]
const st = {...pose, ...(o.head ? {yaw: (pose.yaw || 0) + +o.head} : {})}
// Hood's cloth is painted flat on the picture of a talk: it goes along to the side, and from another side
// the hood without paint is carved, as for the views all round.
const painted = name === 'hood' && o.yaw === undefined, right = +(o.right || 0)
const tones = render(name === 'hood' && !painted ? 'hood3' : name, {
  st, ...(o.yaw === undefined ? {} : {yaw: +o.yaw}),
  frame: {CX: 52 + right, ...(o.middle ? {CY: +o.middle} : {})},
  ...(painted ? {view: {dx: 17 + right}} : {}),
})
console.log(JSON.stringify(Array.from({length: H}, (_, y) => Array.from({length: W}, (_, x) => TONE[tones[y * W + x]] ?? '.').join(''))))
