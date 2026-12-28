// Packs the poses of characters for the game: node crates/kit/sprites/characters.mjs ring
// Reads art/source/characters/poses.json, writes characters/<name>.bin. What stands in it: README.md.
import fs from 'node:fs'
import { inflateRawSync } from 'node:zlib'

const [W, H] = [104, 128]
const MOODS = ['glad', 'low', 'think', 'surprise', 'worry', 'angry', 'alarm']
const [NOTHING, OPEN, SAME] = [4, 5, 9]
/** A byte of `poses.json`: its number here. */
const NUMBER = { 0: 0, 2: 1, 4: 2, 7: 3, 15: NOTHING, 16: 6, 18: 7, 39: 8, 23: 10 }
/** Whose wave stands in the open: the ring's inside it, the siren's and the cap's everywhere. */
const AIR = { ring: inside, siren: everywhere, cap: everywhere }

function everywhere(pose) {
  return pose.map((is) => (is === NOTHING ? OPEN : is))
}

/** The air around the middle of the wave, up to what is drawn. */
function inside(pose, [x, y]) {
  const open = [y * W + x]
  while (open.length) {
    const at = open.pop()
    if (pose[at] !== NOTHING) continue
    pose[at] = OPEN
    if (at % W === 0 || at % W === W - 1 || at < W || at >= W * (H - 1)) throw new Error('the ring has a gap')
    open.push(at - 1, at + 1, at - W, at + W)
  }
  return pose
}

/** Runs: number × 16 + length, or number × 16 and then length - 16. */
function pack(pose, before) {
  const out = []
  for (let at = 0; at < pose.length; ) {
    const run = (goes) => {
      let n = 0
      while (n < 271 && at + n < pose.length && goes(at + n)) n++
      return n
    }
    const [same, tone] = [run((i) => pose[i] === before?.[i]), run((i) => pose[i] === pose[at])]
    const [number, length] = same >= tone ? [SAME, same] : [pose[at], tone]
    out.push(...(length < 16 ? [number * 16 + length] : [number * 16, length - 16]))
    at += length
  }
  return out
}

const all = JSON.parse(fs.readFileSync(new URL('../../../art/source/characters/poses.json', import.meta.url)))
fs.mkdirSync(new URL('characters/', import.meta.url), { recursive: true })
for (const name of process.argv.slice(2)) {
  const { z, an, n, at } = all[name]
  const bytes = inflateRawSync(Buffer.from(z, 'base64'))
  const poses = an.map((wave, i) => {
    const pose = Array.from(bytes.subarray(i * W * H, (i + 1) * W * H), (byte) => NUMBER[byte])
    return AIR[name]?.(pose, wave) ?? pose
  })
  const slopes = an.flatMap(([x, y, slope]) => {
    const thousandths = Math.round(slope * 1000) & 0xffff
    return [x, y, thousandths & 255, thousandths >> 8]
  })
  const runs = poses.flatMap((pose, i) => pack(pose, poses[i - 1]))
  const file = Buffer.from([n, ...MOODS.flatMap((mood) => at[mood]), ...slopes, ...runs])
  fs.writeFileSync(new URL(`characters/${name}.bin`, import.meta.url), file)
  console.log(name, n, 'poses', file.length, 'bytes')
}
