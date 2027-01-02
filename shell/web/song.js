// Makes one song with a game of its own, beside the page, so that no picture waits for it, and hands over each part as
// soon as it is made. The song has the name of the worker. What a program once took it never gives back, so `music.js`
// ends this one after its song.
WebAssembly.instantiateStreaming(fetch('krateron.wasm')).then(({ instance: { exports: game } }) => {
  // Each call can move the memory, so the place comes first.
  const name = new TextEncoder().encode(self.name), room = game.text(name.length)
  new Uint8Array(game.memory.buffer, room, name.length).set(name)
  game.song()
  for (;;) {
    const at = game.song_part(), part = new Int16Array(game.memory.buffer, at, game.song_length()), length = part.length / 2
    if (!length) return
    const sides = [new Float32Array(length), new Float32Array(length)]
    for (let k = 0; k < length; k++) for (let side = 0; side < 2; side++) sides[side][k] = part[2 * k + side] / 32768
    postMessage(sides, sides.map((side) => side.buffer))
  }
}).catch(() => postMessage(null))
