# Chalk: one tile too many

Planets 84 to 87 of the third galaxy, "Swapped houses". Level speaks. It gives Long walk.

A line has 136 letters at most. A card and a `visit` are two rows of 30 letters at most, ` / ` between them. The land of each planet is said aloud, so it is fixed. All other numbers were measured by the bots: `crates/rules/levels/chalk.txt`.

| | |
|---|---|
| Who lives there | Level, a surveyor, and white shell people who got our houses in the swap: black, with corners. He likes them |
| What he wants | Each planet has an odd number of tiles. Two sides cannot share it evenly, so one tile is too many. He wants it gone, and nobody knows which one it is |
| Why one goes | His people live in our houses this year, and he writes to the owners: your planet is one tile too wide, we have begun to mend it. He takes our planets apart, tile by tile |
| The story | Level has counted, and each planet here is one tile too wide to be shared evenly. To find that tile he takes tiles away and counts again: always two, one to be safe, so the count stays odd and each planet is smaller than the last. On the last one Ring counts with him and finds the tile he never counted: the one he stands on |
| The joke | Exactness without sense. Odd less two is odd. And Ring, who is as exact as he is, likes him |
| The end | With his own tile every planet was even all the time. He puts each tile back, one at a time, and counts aloud |
| The look | Units shell, houses basalt, ground white skin, colours rose: all four alike. Each is smaller than the last and has more water where tiles were: he was there already. 84 a whole band around a lake, 85 full of holes, 86 cut by his line, 87 three scraps |
| Order | 84 first, then 85 and 86 in any order, 87 last |

In a level: `race blue basalt shell`, `ground pearl` and `colours rose` on all four.

His count is always one short: he never counts the tile under his own base. The land below is the true number, and what he says is one less.

## The planets

| Planet | Idea of its own | n, land | The map in words |
|---|---|---|---|
| 84 The notice | Long walk in his hands: his units walk 6 tiles through their own land, yours 4. The land is one band with two fronts, and he is at both in one move. Strike at both at once, or cut his band | 5, 54, he says 53 | One band around a lake, three tiles wide. The bases on opposite shores, so each side has a front to the left and one to the right |
| 85 The sieve | One tile can carry a whole part of a land. Take it, and what lies behind is cut off: it founds a poorer base, or with no room for one it is lost with its units. Midway he does it to you first | 5, 46, he says 45 | A net: six small rings of land around single holes of water, two more behind the bases, joined by single tiles, and two lakes between. Ten holes in all. Each side has a part with its base and two outer parts |
| 86 Half and half | No free land at all. His line gives each side a half, and one tile of spires lies on the line. Who holds more than half for 5 turns wins: one tile decides. The first time you are ahead, he evens it | 4, 38, he says 37: 18, 18 and 1 | One compact land without water, a straight border through the middle, one tile of spires on it that is nobody's. His base stands on a tile of its own behind his half |
| 87 The last tile, final | All ways lead over one tile, and his base stands on it. Only rank 2 gets through, by taking the base. That is the tile he never counted | 3, 22, he says 21 | Three parts in a row: yours, 8 tiles. One tile with his base. His, 13 tiles, a fan behind it |

| Planet | Sides, and who starts with what | Won by | How it is lost | Midway | Second visit | Turns |
|---|---|---|---|---|---|---|
| 84 | Blue: short 20, has Long walk, can learn Rank 2. 5 tiles, two units, no ore. Red: 7 tiles, four units, 14 ore | 60 % for 3 turns | He is at both fronts with all his units, you at one | Round 4: the tile of Red between its base and the lake is his, and a base of his rises on it, in full view. He takes the first one | He counted again at night: greedy 40, 8 tiles, four units, 3 ore, Red only two units and 6 ore. He takes a tile in rounds 2 and 5 | 7, hard 15 |
| 85 | Blue: short 40, has Long walk, can learn Rank 2. Three parts, 15 tiles, four units, 5 ore. Red: the same three parts, three units, 6 ore | 60 % for 3 turns | He takes a joining tile of yours, and the part behind it is lost | Round 3: the tile that joins the base part of Red and its left outer part is his, and a base of his rises on it. Your land is two lands. Not where a unit of Red stands on it | He was here again last night: both joining tiles there are his, so your land is in two parts from the start, with two bases and 3 ore each. Greedy 40, six units | 11, hard 9 |
| 86 | Blue: short 60, has Long walk, can learn Rank 2. 19 tiles with the base, two units, 3 ore. Red: 18 tiles, three units, 6 ore | More than half, 51 %, for 5 turns | He holds more than half for 5 turns | Red has more than half for the first time: one tile of Red beside his land is his | He drew the line again, nearer to your base: he starts with 21 tiles, you with 16, and he evens it twice. Greedy 60, has Rank 2, three units of rank 1 and one of rank 2, you four and one, 7 ore | 7, hard 7 |
| 87 | Blue: short 20, has Long walk and Rank 2. His tile and three behind it, two units, 1 ore. Red: 4 tiles, two units, 4 ore | 75 % for 3 turns | His rank 2 comes over his tile into your base before you are in his | His base falls: only words. It is the moment the story turns on | Now he counts his instrument too, and it is odd again: two of his three units are rank 2, and he plays greedy 40. Red has three units and 6 ore | 5, hard 5 |

Turns: the `par` of the score.

## The words

Who the figures are and how each of them talks: `docs/story.md`. When: the moment of `say` in the level, `docs/play.md`, "A level as text". Behind a name stands the mood.

### 84. The notice, entrance

Card: One tile here is too many. / He takes ours to find it.

| When | Who | Words |
|---|---|---|
| start | Ring, calm | A letter from the people in our houses on Chalk. "Your planet is one tile too wide. We have begun to mend it." |
| start | Level, calm | Good day. I am Level. I survey. Your planet has 53 tiles, and two sides cannot share 53 evenly. |
| start | Ring, thinking | He is right. Half of 53 is not a number of tiles. |
| start | Hood, worried | Do not help him. |
| start | Level, calm | So one tile is too many, and nobody knows which. I take them away one by one and count again. |
| claim | Ring, calm | His people walk 6 tiles through their own land, ours 4. On this band he is at both ends in one move. |
| rival | Level, calm | We got your houses this year. Six sides, all equal. I have measured. Good houses. |
| rival | Ring, glad | Thank you. |
| rival | Hood, low | Ring. |
| midway | Level, calm | I take this one. One moment. 53. It was not this one. |
| midway | Ring, calm | You took it from us and kept it. The planet has as many tiles as before. |
| midway | Level, thinking | That is true. I shall have to carry them farther away. |
| win | Level, thinking | You hold most of it now. And together it is still 53. |
| win | Hood, glad | So the one too many is ours now. |
| win | Level, calm | That is possible. I will look on the next planets. They are all one tile too wide. |
| again | Level, calm | Good day. You are back. That makes no tile more. I have checked. |
| hardstart | Level, calm | I counted again at night. Still 53. So I begin again, with more people, and earlier. |
| hardstart | Ring, low | More of them, and they play greedy. He takes a tile of ours in round 2 and again in round 5. |
| visit | Level | 53 tiles. I counted again. / It is still 53. |

### 85. The sieve, free

Card: He took every doubtful tile. / The land hangs by threads.

| When | Who | Words |
|---|---|---|
| start | Level, calm | I have been here before. I took away every tile I was not sure of. |
| start | Hood, surprised | It is full of holes. |
| start | Level, low | I was not sure of many. It is 45 now. Still odd. |
| start | Ring, thinking | This is what he leaves of our planet: threads between holes. Whole parts hang on one tile, his and ours. Guard the joints. |
| midway | Level, calm | Perhaps it is this one. |
| midway | Ring, surprised | He reaches for a joint of ours. If nobody stands on it, our land is two lands now, each with its own base and its own store. |
| midway | Ring, thinking | His land hangs on single tiles too. Take one, and what lies behind it is cut off. |
| win | Level, surprised | You cut my land with one tile. One tile. |
| win | Level, glad | I have always said that one tile matters. Nobody listens. |
| win | Hood, calm | He is proud of you. |
| again | Level, calm | Good day. I have put nothing back. I am still not sure. |
| hardstart | Level, calm | I was here again last night. Two more tiles looked wrong to me. |
| hardstart | Ring, low | So our land is in two parts from the start. And his people play greedy. |
| visit | Level | 45 tiles and 10 holes. / I count the holes too now. |

### 86. Half and half, free

Card: A line cuts the planet in two. / One tile lies on the line.

| When | Who | Words |
|---|---|---|
| start | Level, calm | I drew a line. 18 tiles for you, 18 for me, and one on the line. That one is too many. |
| start | Hood, glad | I will take it. |
| start | Level, calm | I take it away myself. And one more, to be safe. |
| start | Ring, thinking | One, and one to be safe. That is two. Odd less two is odd. |
| start | Level, calm | That is one way to look at it. |
| claim | Ring, calm | No tile here is free. Who holds more than half, and keeps it, wins. One tile more than half will do. |
| midway | Level, calm | You have more than I have. That is not level. I take one back. |
| midway | Ring, thinking | He evened it. Be two tiles ahead. Then he can take one. |
| win | Level, low | You have more. I have less. Nothing here is level. |
| win | Ring, calm | It never was. On the last planet I will count with you. |
| win | Level, surprised | You would? |
| win | Hood, low | I can count too. Nobody asks. |
| again | Level, calm | Good day. The line is where it was. I drew it again, to be sure. |
| hardstart | Level, calm | I have drawn the line again. Straighter. It runs a little nearer to your base now. |
| hardstart | Ring, low | He starts with five tiles more than we have. And he evens it twice. |
| visit | Level | 18 and 18 and one. / The one is still there. |

### 87. The last tile, final

Card: The smallest one. All ways / lead over his own tile.

| When | Who | Words |
|---|---|---|
| start | Level, low | The last one. 21 tiles. I have taken away all that I could, and it is odd. |
| start | Ring, calm | This time I count with you. |
| start | Hood, worried | Ring. You are doing it again. |
| start | Ring, thinking | All ways here lead over one tile, and his base stands on it. Only rank 2 walks into a base. |
| midway | Level, surprised | You are standing on my tile. I have never seen it from outside. |
| midway | Ring, thinking | Did you count it? |
| midway | Level, calm | One does not count the tile one stands on. One stands on it. |
| win | Ring, calm | Count again. With the tile you stood on. |
| win | Level, thinking | One moment. 19, 20, 21. 22. |
| win | Level, surprised | 22. It was even all the time. On every planet. |
| win | Hood, thinking | And all the tiles you carried away? |
| win | Level, calm | I will put them back. One at a time. I will count aloud. |
| win | Level, glad | My people walk a whole land to measure it: 6 tiles in a move, not 4. Take Long walk. You have far to go. |
| win | Ring, glad | An exact count. I liked working with him. |
| win | Hood, low | I know. I was there. |
| again | Level, glad | Good day. Please stand still. I am counting. 22. Thank you. |
| hardstart | Level, worried | I counted my own tile. Then I thought: and the stand of my instrument? 23. |
| hardstart | Ring, low | Odd again. So he is at it again, and two of his units are rank 2 now. |
| visit | Level | 22. I count it every morning. / It is a good number. |

### After a loss, on every planet
| When | Who | Words |
|---|---|---|
| loss | Level, glad | Thank you for your tiles. I count again at once. |
