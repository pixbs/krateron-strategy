// Makes one song with a game of its own, beside the page, so that no picture waits for it. The song has the name of the
// worker. What a program once took it never gives back, so `music.js` ends this one after its song.
const RATE = 32000

fetch('krateron.wasm').then((file) => file.arrayBuffer()).then((bytes) => WebAssembly.instantiate(bytes)).then(({ instance: { exports: game } }) => {
  // Each call can move the memory, so the place comes first.
  const name = new TextEncoder().encode(self.name), room = game.text(name.length)
  new Uint8Array(game.memory.buffer, room, name.length).set(name)
  const at = game.song(), song = new Int16Array(game.memory.buffer, at, game.song_length())
  // A song is a ring. With a second more at both ends the browser can bring it to its own rate, and the loop has no seam.
  const second = RATE * 2, bytes = (song.length + 2 * second) * 2, file = new ArrayBuffer(44 + bytes)
  const words = ['RIFF', 36 + bytes, 'WAVE', 'fmt ', 16, 1 | 2 << 16, RATE, RATE * 4, 4 | 16 << 16, 'data', bytes]
  const number = (word) => word.charCodeAt ? [...word].reduceRight((sum, letter) => sum << 8 | letter.charCodeAt(), 0) : word
  new Uint32Array(file, 0, 11).set(words.map(number))
  const samples = new Int16Array(file, 44)
  samples.set(song.subarray(-second))
  samples.set(song, second)
  samples.set(song.subarray(0, second), second + song.length)
  postMessage(file, [file])
}).catch(() => postMessage(null))
