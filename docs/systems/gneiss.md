# Gneiss: the keys

Planets 97 to 100 of the third galaxy, "Swapped houses". The Officer speaks, and at the counter of 98 the Ticket. It gives Gate. It goes on from Amber. 101 is left out.

A line has 136 letters at most. A card and a `visit` are two rows of 30 letters at most, ` / ` between them.

| | |
|---|---|
| Who lives there | The officers of the station, who run the key office of the swap. They live in desert fortresses, each on the wrong ground, each with a valid form |
| What they want | That every form is in order and every hook of the key board holds a key |
| Why one goes | The wrong form from the last gate is the right one here. It gets you a key, and the key of basalt is for a fortress in the dunes. To hand a wrong house back one must first be its tenant |
| The story | At the key office your wrong form is right, and you get the key to the house that is meant for basalt. But every key hangs one hook off, so on each planet the fortress stands on the wrong ground and officers sit in it with a form of their own. On the last planet the lock wants the first key, which has been missing all year: Hood has it |
| The joke | An office mends a gap by moving everything one to the left. And the rule of the game is a form: 60-3 |
| The end | One key was missing, an empty hook is not allowed, so they moved every key one hook to the left: that is why every key opened the wrong house this year. Now the house is yours. Until tomorrow at noon, when the swap year ends |
| The look | Units tether, houses fortress, colours mint. The ground never fits the house: 97 a fortress in the moss, 98 on the ice, 99 in the moor. On 100 the right key is found, and the fortress stands in the dunes |
| Order | 97 first, then 98 and 99 in any order, 100 last |

`gneiss.txt`. `ground moss` for 97, `ice` for 98, `moor` for 99, `sand` for 100. On all four `colours mint`, `race blue fortress tether`, and `north`, so that the whole land lies in the middle and nothing of his stands behind the horizon. No spires spread here.

Each planet but 98 has one lock, a single tile that is seen from far. Red takes that tile, and the key turns. What it opens is never what one thought. On 97 it is a tile of mushrooms, on 99 and 100 his own panels: spires are gone as soon as a unit of his stands there, and then nobody sees the lock any more.

## The planets

| Planet | Idea of its own | n, land | The map in words |
|---|---|---|---|
| 97 The key office | His towers are gates: a unit of his steps from one to the other in one move. Two valid forms for one house: who holds 60 % for 3 turns is the tenant. Your key fits one thing here, the cash box: the lock pays 8 ore | 4, 39 | One open hall. His land is a bow around the far side, a tower at each end of it, beside yours. The lock in the middle |
| 98 Opening hours | One door between his half and yours, and in it his shutter: a tower. His units walk through, yours do not. It is open from round 4, and in round 7 it comes down again, unless somebody stands in the door: a tower needs a free tile. Who holds the door then has the shutter | 4, 35 | Two halves, one door tile between them, his tower in it. No lock here: a counter has hours |
| 99 Please try your key | The key is a switch, and it turns once: it shuts the front door and opens the back one. Before, you get in at the front, where his units stand. After, only at the back, where nobody is: his own units walk through the front as before. You choose the moment, best with one of yours at the back already | 5, 34 | His fortress behind water with two doors. The front one, at the left, is open. The back one, at the right, is shut by a tower. The lock stands before the front door |
| 100 The right key, final | A wall of three towers without a gap: no unit of rank 1 or 2 gets through, and he comes out as he likes. The lock stands before the wall. Take that tile, and all three towers are gone | 5, 43 | His fortress takes the far half, shut by the wall. Before it open land with the lock, then yours |

| Planet | Sides, and who starts with what | Won by | How it is lost | Midway | Second visit |
|---|---|---|---|---|---|
| 97 | Blue: random, 40, 7 ore, has Tower, High tower and Gate. 12 tiles, two towers, three units beside them. Red: 8 tiles, two units, 6 ore | 60 % for 3 turns | He steps from gate to gate and is where you are not | Red takes the lock: 8 ore for Red | A third form turned up, older, and it is his: he starts with 14 tiles, six units and a third tower beside your land, plays random 80, and the cash box is empty |
| 98 | Blue: short, 60, 1 ore, can learn Rank 2. 14 tiles, four units. Red: 12 tiles, three units, 5 ore | 60 % for 3 turns | He comes through his own door while it is shut for you | Round 4: the tower in the door is gone. Round 7: a tower stands there again if the tile is free, and it belongs to the side that holds the tile. Round 10: gone for good | Short of staff: open in round 5 only, then shut until round 12. He has Rank 2 and plays greedy |
| 99 | Blue: short, 40, 8 ore, can learn nothing. 13 tiles, five units at the front door. Red: 7 tiles, three units, 6 ore | 60 % for 3 turns | You turn the key too early and stand before a shut door, or too late, and he is out | Red takes the lock: a tower stands in the front door if that tile is free, and the tower in the back door is gone | They moved the lock inside, behind the front door. He has Rank 2, a unit of it at each door, and plays greedy |
| 100 | Blue: short, 40, 4 ore, has Tower, High tower and Gate. 16 tiles, three units. Red: 8 tiles, four units, 8 ore | 60 % for 3 turns | He comes out through his own wall, and you never reach the lock | Red takes the lock: the three towers of the wall are gone | A second key is missing: the wall is shut again, the lock lies deeper in his land, and he plays greedy |

- `par` is 6, 7, 11 and 6, on the second visit 12, 11, 7 and 9. The good bot wins 98, 93, 91 and 85 of 100, on the second visit 69, 43, 42 and 51.
- On 97 a unit of his goes through a gate in his first turn, each time: R-SKL-11 is seen before Ring speaks of it.
- On 99 he has no Gate: with it he would be at the back door as soon as you open it.
- His half of 98, the fortress of 99 and the land behind the wall of 100 are each more than 40 % of the planet, so nobody wins from outside.
- A tower that the lock or the clock sets belongs to who holds the tile. Whoever has the front door of 99 when the key turns has shut him in.

## The words

Who the figures are and how each of them talks: `docs/story.md`. When: the moment of `say` in the level, `docs/play.md`, "A level as text". `midway hard`: on the second visit, in place of `midway`. Behind a name stands the mood.

### 97. The key office, entrance

Card: The wrong form is right here. / It gets you a key. To what?

| When | Who | Words |
|---|---|---|
| start | Officer, calm | Welcome to the key office. Your form, please. |
| start | Ring, low | We have only this one. At your last gate you told us it is the wrong form. |
| start | Officer, glad | For the gate, yes. Here it is the right one. Your key: a fortress in the dunes, for the swap year. |
| start | Hood, thinking | This is a fortress in the moss. And somebody is in it. |
| start | Officer, calm | With a valid form. Then form 60-3 holds: who has 60 per cent for 3 turns is the tenant. Only a tenant may hand a house back. |
| start | Ring, calm | A key that fits no door fits something. One tile here has a lock: the mushrooms that stand alone. |
| rival | Ring, thinking | His towers are gates. A unit of his steps from one of his towers to the other in one move. Watch both. |
| midway | Officer, surprised | Your key fits. Not the house. The cash box of counter 2. |
| midway | Hood, glad | Eight ore. |
| midway | Officer, low | Please do not tell counter 2. |
| midway hard | Hood, surprised | The cash box is empty. There is a receipt in it. |
| win | Officer, calm | You are the tenant. Now you may report that it is the wrong house. |
| win | Ring, angry | It is the wrong house. |
| win | Officer, calm | Noted. Please try your key on the next planets. All keys are a little mixed up this year. |
| again | Officer, calm | Good day. You have reported this house as wrong. The report is being read. Please wait in the house. |
| hardstart | Officer, calm | A third form has turned up for this house. It is ours, and it is older. |
| hardstart | Ring, low | He starts with more of it, and with a third gate. And counter 2 has emptied the cash box. |
| visit | Officer | Not your house. But you are / the tenant. Both are in order. |

### 98. Opening hours, free

Card: One door, and his shutter in / it. Open from turn 4 to 6.

| When | Who | Words |
|---|---|---|
| start | Ticket, calm | Counter 3, keys and houses. We are closed. Opening hours are turn 4 to turn 6. |
| start | Hood, calm | You are standing right there. |
| start | Ticket, calm | We are closed. Staff may pass the shutter. Visitors wait before it. |
| start | Ring, thinking | His tower shuts the only door. His units walk through it, ours do not. Hold our half until turn 4. |
| midway | Ticket, calm | Counter 3 is open. Number 1, please. |
| midway | Ring, calm | The shutter is up. In turn 7 it comes down again, if that tile is free. |
| midway | Hood, glad | I always put a foot in the door. |
| midway hard | Ticket, calm | Counter 3 is open. Number 1, please. |
| midway hard | Hood, glad | One turn. My foot is in the door already. |
| midway2 | Ticket, calm | Closing time. The shutter comes down, unless something stands in the door. That would be against the rules. |
| midway2 | Ring, calm | There is no such rule. I have read them all. |
| midway3 | Ticket, low | The shutter is stuck. It stays up. There is a form for repairs. We have sent for the form. |
| win | Ticket, calm | You hold the counter. So you are the tenant, of a fortress on the ice. Do you wish to report a wrong house? |
| win | Ring, low | Yes. |
| win | Ticket, calm | Then please take a number. We are at number 12. |
| win | Hood, glad | I have one. From your last gate. It is a little higher. |
| again | Ticket, calm | Counter 3. We are closed. You know the hours. |
| hardstart | Ticket, calm | New opening hours: turn 5. Only turn 5. We are short of staff. |
| hardstart | Ring, low | One turn. And the staff that is left has learnt Rank 2. |
| visit | Ticket | The shutter is still stuck. / The form is on its way. |

### 99. Please try your key, free

Card: The door is open. He asks / you to try your key anyway.

| When | Who | Words |
|---|---|---|
| start | Officer, calm | A fortress in the moor. Perhaps this is the one. You are required to try your key. |
| start | Ring, thinking | The front door stands open. Why would we need a key? |
| start | Officer, calm `panels` | A door that is open without a key is not in order. The lock is there, at the panels. Please. |
| start | Ring, calm `tower` | I have read the form. The key shuts the front for us and opens the back, once. His units stand in front. Send one of ours round first. |
| midway | Officer, glad | It fits. The front door is locked, the back door is open. One key, two locks. We save on keys. |
| midway | Hood, thinking | We were standing at the front. |
| midway | Officer, calm | Then please walk around. Staff may still use the front. |
| win | Officer, calm | You are the tenant. Is it the right house? |
| win | Ring, low | It stands in a moor. The key says dunes. |
| win | Officer, thinking | A moor is dunes that were rained on. There is a form that says so. |
| win | Ring, angry | Who wrote that form? |
| win | Officer, calm | Counter 2. Please keep the key. It may fit the next house. |
| again | Officer, calm | Good day. Please use the back door. The front is locked, as you know best. |
| hardstart | Officer, calm | We have moved the lock. It is inside now, behind the front door. For safety. |
| hardstart | Ring, low | So nobody opens the back before he is in at the front. And his units stand at both doors. |
| visit | Officer | Front locked, back open. / It is in the files now. |

### 100. The right key, final

Card: A fortress in the dunes, and / the last key on the board.

| When | Who | Words |
|---|---|---|
| start | Officer, calm | The last key on the board. If this one does not fit, we are out of keys. There is a form for that. |
| start | Ring, thinking | A fortress in the dunes. For once the ground fits the house. |
| start | Officer, calm | It is also counter 1. We were assigned this house ourselves. We have sent ourselves a notice to leave. |
| start | Hood, calm | And? |
| start | Officer, low | We have not answered yet. |
| start | Ring, thinking `panels` | Three towers shut his wall, and there is no gap. The lock is at the panels before it. Take that tile, and the wall opens. |
| midway | Officer, surprised | The master lock. It opens only with the first key, and that one has been missing since your first visit to our station. |
| midway | Hood, worried | Is it this one? It was shiny. I was going to put it back. |
| midway | Ring, angry | Hood. |
| win | Officer, thinking | One key was missing. An empty hook is not allowed. So we moved every key one hook to the left. |
| win | Ring, low | So every key opened the wrong house. For a whole year. |
| win | Officer, calm | The board was complete. That was the main thing. |
| win | Officer, glad | Now the right key is on the right hook. This house is yours, with all its gates, until the swap year ends. |
| win | Ring, calm | When does it end? |
| win | Officer, calm | Tomorrow at noon. |
| win | Hood, worried | Ring. Count to ten. |
| win | Ring, angry | I began at the first counter. I am at 9,214. |
| win | Officer, calm | You keep the use of the gates: a unit steps from one of your towers to another. That is Gate. No form takes it back. |
| again | Officer, calm | Good day. Please keep your hands where we can see them. Not you. The one in the cloth. |
| hardstart | Officer, worried | A key is missing again. Not the first one. The second. |
| hardstart | Hood, alarm | It was not me. I was with you the whole time. |
| hardstart | Ring, low | So the wall is shut again. And this time the lock lies deeper in his land. |
| visit | Officer | The key is on its hook. / We look every hour. |

### After a loss, on every planet
| When | Who | Words |
|---|---|---|
| loss | Officer, calm | The house goes to the other form. You may object within forty years. |
