// How things move: pure functions of time, whole pixels. The same numbers stand in docs/interface.md.
(() => {
const part = (ms, long) => Math.max(0, Math.min(1, ms/long));
globalThis.Motion = {
  /** A column comes up: fast first, then it settles. 160 ms. */
  rise: (ms, high) => Math.round(high*(1 - (1 - part(ms, 160))**3)),
  /** It goes down: slow first. 120 ms. */
  sink: (ms, high) => Math.round(high*(1 - part(ms, 120)**2)),
  /** Pixels upwards in one of the 12 pictures of a second. id: so that not all hop at once. */
  hop: (picture, id = 0) => [0, 1, 2, 2, 1, 0, 0, 0, 0, 0, 0, 0][(picture + id*5) % 12],
  /** Light climbs from the lower edge to the top. d: how many columns from the outer one. */
  climb: (ms, high, d = 0) => Math.round(high*part(ms - d*80, 400)),
  /** What a column of the levels still has to go shrinks by a third in each of 60 pictures a second. */
  follow: (now, to) => Math.abs(to - now) < 1 ? to : now + (to - now)*.33,
  /** Too dear and tapped: pixels to the side. */
  shake: ms => ms >= 240 ? 0 : [2, -2, 2, -2, 1, -1][Math.floor(ms/40)],
};
})();
