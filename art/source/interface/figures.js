// Who speaks. The figures, their moods and their voices are those of the game; chats.js draws them.
/** In the order of the game: who it is, and the name of the voice. */
const WHO = [['Ring', 'ring'], ['Hood', 'hood'], ['Machine', 'lid'], ['Officer', 'hat'], ['Counter', 'ticket'], ['Lady', 'harp'], ['Commander', 'cap']]
const FW = 208, FH = 256, WORDS = new TextEncoder()
/** The engine hears the words before it moves a mouth or counts letters. */
const tell = text => { const b = WORDS.encode(text), at = X.words(b.length); new Uint8Array(X.memory.buffer, at, b.length).set(b) }
const lettersOf = (mood, text, since) => { tell(text); return X.letters(mood, since) }
/** Which note of a voice a letter has: vowels always, of the rest every third. By day the same letter sounds the same. */
const LETTER = '00214002412341300222424134'
const voiced = (who, mood, text, i) => {
  const k = (text[i] || '').toLowerCase(), c = k.charCodeAt(0) - 97; if (!(c >= 0 && c < 26)) return
  const vowel = 'aeiouy'.includes(k), far = i / text.length; let n
  if (who === 2) n = [3, 5, 0, 2, 6, 4, 1, [4, 6][text.slice(0, i).split(' ').length % 2]][mood] * 2 + (vowel ? 1 : 0)
  else { if (!vowel && i % 3) return; const [first, bow] = [[4, 0], [6, 1], [0, -1], [3, 1], [7, -2], [5, 0], [1, 0], [5, 1]][mood], shake = mood === 5 ? [0, -1][i % 2] : mood === 7 ? [0, 2][Math.floor(i / 3) % 2] : 0; n = clamp((who === 5 ? Math.floor(first * 4 / 7) + Math.round(3 * (bow > 0 ? far : 1 - far)) : first + Math.round(bow * far)) + +LETTER[c] + shake, 0, 11) }
  sfx(`voice-${WHO[who][1]}-${n + 1}`, .7, 1)
}
const faces = new Map()
const face = (who, mood, text, since) => {
  const beat = Math.floor(G.t * 12), key = who + ':' + mood; let f = faces.get(who); if (f && f.beat === beat && f.key === key && f.on === since >= 0) return f.t
  tell(since >= 0 ? text : ''); f = {beat, key, on: since >= 0, t: grab(X.figure(who, mood, G.t, since >= 0 ? since : -1))}; faces.set(who, f); return f.t
}
