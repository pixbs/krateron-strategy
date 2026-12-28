// The large figures: carved again from the solids in ../characters at 208 x 256, seven who speak in this page. node portraits.mjs <folder>
// What it writes is read by large.rs in engine.diff, in the form of crates/kit/sprites/README.md, "Poses of a character".
import fs from 'fs'
import {execFileSync} from 'child_process'
import {inflateRawSync} from 'zlib'
const out = process.argv[2], names = ['ring', 'hood', 'lid', 'hat', 'ticket', 'harp', 'cap'], W = 208, H = 256
const MOODS = ['glad', 'low', 'think', 'surprise', 'worry', 'angry', 'alarm'], NOTHING = 4, OPEN = 5, STRING = 6, SAME = 9
const NUMBER = {0: 0, 2: 1, 4: 2, 7: 3, 15: NOTHING, 16: 6, 18: 7, 39: 8, 20: 2, 23: 10}
fs.mkdirSync(out, {recursive: true})
if (!fs.existsSync(out + '/poses.json')) execFileSync(process.execPath, ['bake.mjs', 'poses', names.join(','), out + '/poses.json'], {cwd: import.meta.dirname + '/../characters', env: {...process.env, BIG: '2'}, stdio: 'inherit'})
/** The air around the middle of the wave, up to what is drawn. Strings do not end it. */
const inside = (pose, [x, y]) => { const open = [y * W + x], strings = new Set(); while (open.length) { const at = open.pop(); if (pose[at] === NOTHING) pose[at] = OPEN; else if (pose[at] === STRING && !strings.has(at)) strings.add(at); else continue; if (at % W === 0 || at % W === W - 1 || at < W || at >= W * (H - 1)) throw new Error('it has a gap'); open.push(at - 1, at + 1, at - W, at + W) } return pose }
const AIR = {ring: inside, harp: inside, cap: pose => pose.map(is => is === NOTHING ? OPEN : is)}
/** Runs: number x 16 + length, or number x 16 and then length - 16. */
const pack = (pose, before) => { const bytes = []; for (let at = 0; at < pose.length;) { const run = goes => { let n = 0; while (n < 271 && at + n < pose.length && goes(at + n)) n++; return n }, same = run(i => pose[i] === before?.[i]), tone = run(i => pose[i] === pose[at]), [number, length] = same >= tone ? [SAME, same] : [pose[at], tone]; bytes.push(...(length < 16 ? [number * 16 + length] : [number * 16, length - 16])); at += length } return bytes }
const all = JSON.parse(fs.readFileSync(out + '/poses.json'))
for (const name of names) {
  const {z, an, n, at} = all[name], bytes = inflateRawSync(Buffer.from(z, 'base64'))
  const poses = an.map((wave, i) => { const pose = Array.from(bytes.subarray(i * W * H, (i + 1) * W * H), byte => NUMBER[byte]); return AIR[name]?.(pose, wave) ?? pose })
  const slopes = an.flatMap(([x, y, slope]) => { const k = Math.round(slope * 1000) & 0xffff; return [x, y, k & 255, k >> 8] })
  fs.writeFileSync(`${out}/${name}.bin`, Buffer.from([n, ...MOODS.flatMap(mood => at[mood]), ...slopes, ...poses.flatMap((pose, i) => pack(pose, poses[i - 1]))]))
}
