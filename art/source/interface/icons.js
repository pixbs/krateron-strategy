// One family in one tone: solid shapes that take the colour of the words beside them. A gap is a cut, never a second tone.
// Only ore, energy and coin have several tones, for they are what one counts. Shapes are drawn in a box of 20.
{
// what the game draws over its tiles stays as it is
// what the game has already is taken from there
const inside = (p, x, y) => { let c = false; for (let i = 0, j = p.length - 1; i < p.length; j = i++) { const [a, b] = p[i], [u, v] = p[j]; if (b > y !== v > y && x < (u - a) * (y - b) / (v - b) + a) c = !c } return c }
const raster = (planes, step, edge) => {
  const n = 20 / step, at = (i, j) => { let t = '.'; for (const [tone, p] of planes) if (typeof p === 'function' ? p((i + .5) * step, (j + .5) * step) : inside(p, (i + .5) * step, (j + .5) * step)) t = tone; return t }, grid = []
  for (let j = -edge; j < n + edge; j++) { let r = ''; for (let i = -edge; i < n + edge; i++) { let t = at(i, j); if (t === '.' && edge) for (let v = -edge; v <= edge && t === '.'; v++) for (let u = -edge; u <= edge; u++) if (Math.abs(u) + Math.abs(v) <= edge && at(i + u, j + v) !== '.') { t = 'n'; break } r += t } grid.push(r) }
  const empty = r => /^\.+$/.test(r); while (empty(grid[grid.length - 1])) grid.pop(); while (empty(grid[0])) grid.shift(); while (grid.every(r => r[0] === '.')) grid.forEach((r, i) => { grid[i] = r.slice(1) }); while (grid.every(r => r[r.length - 1] === '.')) grid.forEach((r, i) => { grid[i] = r.slice(0, -1) })
  return {w: grid[0].length, h: grid.length, rows: grid}
}
const make = (name, ...planes) => { if (small[name]) return; small[name] = raster(planes, 2, 0); large[name] = raster(planes, 1, 0) }
const box = (x, y, u, v) => [[x, y], [u, y], [u, v], [x, v]], ball = (x, y, r) => (a, b) => Math.hypot(a - x, b - y) < r, on = p => ['n', p], off = p => ['.', p]
// resources
const bolt = [[8, 0], [17, 0], [12, 8], [19, 8], [5, 20], [9, 12], [2, 12]]
large.energy = raster([['w', bolt], ['s', [[19, 8], [5, 20], [9, 12], [12, 8]]]], 1, 2)
small.energy = {w: 9, h: 11, rows: ['....nnnnn', '...nwwwn.', '..nwwwn..', '.nwwwnnnn', 'nwwwwwwsn', 'nnnnwwsn.', '...nwsn..', '..nwsn...', '.nwsn....', '.nsn.....', '.nn......']}
for (const [set, step, edge] of [[small, 2, 1], [large, 1, 2]]) { set['energy-out'] = raster([['s', bolt], ['n', (a, b) => b > 8 && b < 12]], step, edge); set.coin = raster([['s', ball(12, 10, 8)], ['w', ball(8, 10, 8)], ['n', box(6, 6, 10, 14)]], step, edge) }
// everything else
make('coin-flat', on(ball(10, 10, 10)), off(box(8, 6, 12, 14)))
const chevrons = (...tops) => tops.map(y => on([[10, y], [20, y + 6], [20, y + 10], [10, y + 4], [0, y + 10], [0, y + 6]]))
make('rank-1', ...chevrons(5)); make('rank-2', ...chevrons(1, 8)); make('rank-3', ...chevrons(-2, 4, 10))
make('base', on([[10, 0], [20, 10], [17, 10], [17, 20], [3, 20], [3, 10], [0, 10]]), off(box(8, 12, 12, 20)))
/** A tower whose battlements start at this height. */
const rook = y => [[1, y], [5, y], [5, y + 3], [8, y + 3], [8, y], [12, y], [12, y + 3], [15, y + 3], [15, y], [19, y], [19, y + 7], [16, y + 7], [16, 16], [19, 16], [19, 20], [1, 20], [1, 16], [4, 16], [4, y + 7], [1, y + 7]]
make('tower', on(rook(6))); make('high-tower', on(rook(-2)), off(box(8, 8, 12, 14)))
make('panels', on([[6, 2], [20, 2], [14, 18], [0, 18]]), off(box(0, 9, 20, 11)), off([[12, 2], [14, 2], [8, 18], [6, 18]]))
make('drill', on(box(2, 0, 18, 6)), on([[4, 8], [16, 8], [10, 20]]))
make('deep', on([[2, 0], [18, 0], [10, 13]]), on(box(0, 16, 20, 20)))
make('guard', on([[1, 0], [19, 0], [19, 10], [10, 20], [1, 10]]))
make('crossing', on([[0, 18], [0, 10], [5, 4], [15, 4], [20, 10], [20, 18], [14, 18], [14, 12], [12, 10], [8, 10], [6, 12], [6, 18]]))
make('twice', on([[0, 1], [10, 10], [0, 19]]), on([[10, 1], [20, 10], [10, 19]]))
make('harvest', on([[0, 20], [10, 0], [20, 20]]), off([[7, 20], [10, 12], [13, 20]]))
make('free', on(ball(10, 10, 10)))
make('galaxy', on(ball(10, 10, 10)), off(ball(10, 10, 7.4)), on(ball(10, 10, 4)))
make('pause', on(box(2, 1, 8, 19)), on(box(12, 1, 18, 19)))
make('face', on(ball(10, 5.5, 5.5)), on([[0, 20], [3, 13], [17, 13], [20, 20]]))
// commands
const ring = (r0, r1, gap) => (x, y) => { const d = Math.hypot(x - 10, y - 10), a = Math.atan2(y - 10, x - 10); return d < r1 && d >= r0 && !(gap && gap(a)) }
make('play', on([[3, 0], [19, 10], [3, 20]]))
make('end', on([[0, 1], [12, 10], [0, 19]]), on(box(14, 1, 20, 19)))
make('undo', on([[8, 0], [8, 6], [14, 6], [20, 11], [20, 16], [16, 20], [6, 20], [6, 16], [14, 16], [16, 14], [16, 12], [13, 10], [8, 10], [8, 16], [0, 8]]))
make('back', on([[10, 1], [10, 7], [20, 7], [20, 13], [10, 13], [10, 19], [0, 10]]))
make('again', on(ring(6, 10, a => a > -1.57 && a < .1)), on([[10, -2], [19, 4], [10, 10]]))
make('next', on([[10, 1], [10, 7], [0, 7], [0, 13], [10, 13], [10, 19], [20, 10]]))
make('map', on(ball(10, 10, 10)), off(ball(10, 10, 7.4)), on(ball(10, 10, 4)))
make('galaxies', on(ball(4, 16, 4)), on(ball(16, 12, 4)), on(ball(7, 4, 4)))
make('win', on(box(2, 0, 5, 20)), on([[6, 1], [19, 1], [15, 6], [19, 11], [6, 11]]))
make('planet', on(ball(10, 10, 9)))
const horn = [[0, 6], [4, 6], [10, 0], [10, 20], [4, 14], [0, 14]]
make('sound', on(horn), on(box(12, 6, 14, 14)), on(box(16, 2, 18, 18))); make('sound-off', on(horn), on([[12, 6], [14, 6], [20, 14], [18, 14]]), on([[18, 6], [20, 6], [14, 14], [12, 14]]))
make('hard', on(ball(10, 8, 8.5)), on(box(4, 12, 16, 20)), off(box(4, 6, 8, 11)), off(box(12, 6, 16, 11)), off(box(8, 16, 9, 20)), off(box(11, 16, 12, 20)))
make('close', on([[0, 3], [3, 0], [20, 17], [17, 20]]), on([[17, 0], [20, 3], [3, 20], [0, 17]])); make('music', on(ball(5, 16, 4)), on(ball(16, 14, 4)), on(box(7, 3, 9, 16)), on(box(18, 1, 20, 14)), on([[7, 3], [20, 0], [20, 5], [7, 8]]))
make('music-off', on(ball(5, 16, 4)), on(box(7, 3, 9, 16)), on([[7, 3], [12, 2], [12, 7], [7, 8]]), on([[12, 11], [14, 9], [20, 17], [18, 19]]), on([[18, 9], [20, 11], [14, 19], [12, 17]]))
}
