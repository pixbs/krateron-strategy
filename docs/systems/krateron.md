# Krateron: nobody said no

Far out, the last system, and the end of the game. Planets 129 to 132 and 46, `krateron.txt`. The voice: `docs/story.md`.

| | |
|---|---|
| Who lives there | You do. It is home: ice and basalt. Before it stands everybody you met |
| What they want | The planet. Each of them asked you for it once, and you did not say no |
| Why one goes there | It is the way home |
| The story | The way far out ends at home. Everybody you met stands before Krateron, and each says that it was promised: they asked, and you said nothing. You go through the four camps before it and take your own planet, and when Ring asks whether they have to leave, you say nothing again |
| The joke | The one who never says a word has promised one planet to fifteen guests |
| The end | Nobody has to leave. The machine switches all lights on: everybody came home. Hood: "So it is not a no" |
| Who speaks | All of them. 129: Officer, Lady, Commander, Machine. 130: Pilot, Siren, Lamp, Knight. 131: Kettle, Level, Needle. 132: Plug, Bellows, Cage, the other Ring (`other`, over its words stands Ring). 46: Lady, Officer, Machine, Commander. Ring and Hood on all five |
| Who was never met | A figure whose system was left out speaks all the same. Each says in its line who it is and what it asked for |
| The look | One planet in the look of each galaxy, the last one is home. 129, Home: each side one people in its own houses, on the moor of the Officer: it is his line. 130, Lost things: black plates in deep blue, in fog. 131, Swapped houses: each side the units of one people in the houses of another, moss in copper, the garden of Kettle's inn. 132, Far out: the largest planet, ice in garnet red: it looks like home, and the red is wrong. 46: ice and basalt in the colours of home |
| It gives | The end, on 46: the last picture, and the last look, Everybody: the three of a squad are of three peoples, and each kind of building is that of another one |
| Order | 129, then 130 to 132 in any order, all three open 46 |
| Red has for certain | Rank 2, Panels, Drill, Ram. No planet needs more. On 129 Ram is learnt at the start |

## The planets

The bots have measured them: `cargo x play krateron`. 46 was built before, and its map is as it was. Its stores are new, and its rivals think less far: with the old ones the good bot won one match in four.

| Planet | The idea of the match | The map | Who starts with what | Goal | How it is lost | Midway |
|---|---|---|---|---|---|---|
| 129 The line | A line that winds. Four lanes lie one above the other with water between them, and each is open to the next one at one end only. Red is the last. Each side touches only the one before it and the one behind. Go through them one at a time, and look back | n 6, 68 land, moor. Seen from the side on which the rows of tiles are straight, so the lanes are. A neck of two tiles between each pair. From the front: Blue, Yellow, Green, Red | Red: three units, one of rank 2, 12 ore, Ram. Green (saucer, the Machine): plays random, half mindless as it is. Yellow (white shell, the Lady), Blue (tether, the Officer): play short, hostility 40. Three units and 6 ore each, all can learn Rank 2 | 55 % for 3 turns | Red stands in its neck and waits its turn. Those in front grow into each other, and the winner comes back down the line | `when land 40`: the two tiles of the front neck are Blue's, each with a tower: a barrier of the Commander |
| 130 Three lights | Fog, and Red begins in three places: three small lands far apart, each with a base and a store of its own. Find each other: lands that join share one store. Midway the fog goes, and then the others see the thin places too | n 6, 65 land, black plates, `fog`. A cross: Red's three lands of three tiles at its west, south and east end, Blue at the north end behind three towers, Yellow in the middle | Red: a unit and 1 ore in each land. Yellow (the Pilot's people): five units that wander, plays random, hostility 20. Blue (the Knight's guard): two units, 14 ore, Rank 2, plays greedy, hostility 40 | 60 % for 3 turns | The three lands fall one by one before they meet | `when land 40`: `fog off` |
| 131 Moving day | The swap. Four sides sit around a pond, and each has a home and beside it a house. When round 5 begins each house goes to the next side, with all that is built on it: Red's to Yellow, Yellow's to Green, Green's to Blue, Blue's to Red. The houses are not alike. Red gives away a garden with three tiles of panels and gets three drills, so it leaves them whole. The new house is joined to the new owner by one door and lies wide open to the old one, who wants to go back | n 6, 66 land, moss. A wreath around the pond, and four walls of water run from the pond outwards, each with a door at its outer end: a wheel with four arms. North the attic full of spires, Yellow's. West the garden, Red's. South the workshop, Blue's. East an empty house, Green's | Red, Yellow, Green, Blue: a base at home, two units, 6 ore. All three play short, hostility 40, and can learn Rank 2. Blue has the three drills, and so four rich turns | 45 % for 3 turns | Red breaks the drills while they are Blue's, or does not hold them against him after the change | `when round 5`: the four houses change sides. `when land 35`: 6 energy for Red |
| 132 The presents | Red sits in the middle, and the three camps lie around it. Three presents that nobody asked for, and each is a load. Round 2: an armour, a unit of rank 3 for Red that eats 2 energy and 1 ore a turn. Round 4: a second home, six tiles that found a base, on the far side of the planet at the end of a long line of single tiles. Round 6: twelve spires on the free tiles around Red's first base | n 7, 91 land, ice. The largest planet there is. A round land in the middle, all of it Red's, three round camps that touch it, and a line that runs out between two of them and around the ball: a balloon on a string | Red: three units, one of rank 2, 11 ore. Yellow (tether in houses of the keep, the customers of Bellows), Green (white shell in houses of the tether, the watchers): play greedy. Blue (basalt, the other half): plays short. Three units and 6 ore each, hostility 40, can learn Rank 2 | 50 % for 3 turns | Red feeds the armour, guards the far home and weeds the spires, and takes no land | `when round 2`, `when round 4`, `when round 6`: the three presents |
| 46 Krateron (final) | Four sides, and each rival has a chain of its own. Yellow: Panels, Crossing, Again. Green: Drill, Harvest, Deep drill. Blue: Rank 2, Rank 3, and the most ore. Blue is the one who wins if nobody stops him, and the other two are in his way too | `krateron.txt` as it is: n 6, 85 land, ice | Green's chain is what Galena gave and Blue's is what Amber gave. So Green is the saucer of the Machine, Blue the tether of the Officer, Yellow the white shell of the Lady: the three neighbours one met first. Red 12 ore, Blue 17, plays greedy, hostility 50. Yellow and Green 5, play random, hostility 20 | 60 % for 3 turns | Red waits, and Blue comes with rank 2 before turn 12 | `when land 30` and `when land 45`: somebody only speaks |

## The second visit

| Planet | Why there is trouble again | What is other on the map |
|---|---|---|
| 129 | The line was formed again, there were complaints about pushing | A barrier of towers stands on each neck from the start, each that of the side behind it. The Machine is wide awake, Yellow and Blue have Rank 2 |
| 130 | He found another book | The fog stays to the end, and both rivals start with more |
| 131 | The keys were mixed up once more | When round 8 begins all houses go back again. Red has 12 ore |
| 132 | The presents were too small | Two units of rank 3, more spires, and the far home comes without a unit. Red has only the tiles around its base, the camps have 10 ore |
| 46 | A form has turned up: the planet goes to who holds it for five turns | 60 % for 5 turns, Blue starts with 42 ore, Yellow and Green with 1, and all three think |

## The words

`card` and `visit` have two rows of 30 letters, ` / ` is the break. All other lines: 136 letters at most. The words that stand in `krateron.txt` today go: they tell the story that was turned down.

### The beginning, and after a loss

| When | Who, mood | Words |
|---|---|---|
| begin | Ring, glad | One more sun, and we are home. Krateron is the planet in the middle. |
| begin | Hood, surprised | Why is there a line? |
| begin | Ring, worried | Everybody we ever met is here. And all of them say the same thing: it was promised to them. |
| loss | Officer, calm | Your number was called. You were not there. Please take a new one. |

### 129. The line

| When | Who, mood | Words |
|---|---|---|
| card | | A line before your own home. / You are the last in it. |
| start | Officer, calm | Welcome to the line for Krateron. You are number 9,215. Please wait behind the machine. |
| start | Ring, angry | We live there. |
| start | Officer, calm | Then you will know the way when your number is called. |
| start | Ring, thinking | One behind the other, and each side touches only its neighbours. Go through them one at a time. |
| midway | Commander, glad | Good morning. A barrier, so that nobody pushes in. You have the ram with you? Good. I brought my questions, page three. |
| win | Officer, surprised | You are at the front. That is not how a line works. |
| win | Lady, calm | Krateron was promised to us. One asked for the view, and nobody said no. |
| win | Officer, calm | To us as well. Silence counts as a yes. It is on the form. |
| win | Machine, calm | Question to the planet: is it home? No answer. Wait in line. |
| win | Ring, thinking | You all asked the one who leads us. That one has never said a word. |
| win | Hood, glad | I asked once too. I am still here. |
| again | Officer, calm | Good day. You were at the front once. That was noted. Please join the line at the back. |
| hardstart | Officer, calm | The line was formed again. There were complaints about pushing. You are last, and there are barriers. |
| visit | Officer | Number 9,216, please. / Nobody? Next. |

### 130. Three lights

| When | Who, mood | Words |
|---|---|---|
| card | | Fog. Your people are in it, / in three places. Find them. |
| start | Pilot, calm | This is your pilot. Krateron is straight ahead, and we are on time. We camp here for now. I said that we land there. Nobody said no. |
| start | Siren, alarm | Attention. Attention. Somebody is in the fog. In three places. |
| start | Ring, calm | That is us. Our people came to meet us and lost each other in the fog: three places, three bases. Find the other two. |
| midway | Lamp, calm | Is it dark? I brought a book for the wait. One moment. There. Now I have lost my place. |
| win | Knight, calm | Halt. I have sworn to guard one planet. I am almost sure it is yours. I asked, and nobody said no. So I guard it. |
| win | Ring, calm | From whom? |
| win | Knight, thinking | I did not ask that. |
| win | Siren, worried | Attention. I called: is anybody there? Nobody answered. So it is empty, and I may have it. |
| win | Hood, low | We were all there. We are only quiet. |
| again | Pilot, calm | This is your pilot. We never left. Krateron is straight ahead, as it was yesterday. We are on time. |
| hardstart | Lamp, calm | Forgive the dark. I found another book. You know the way by now, I think. |
| visit | Lamp | Three lights, all yours. / I read by a fourth. |

### 131. Moving day

| When | Who, mood | Words |
|---|---|---|
| card | | Today all change houses. / Yours goes to the next one. |
| start | Kettle, glad | Sit down, sit down. Everybody waits here for Krateron. And once a year everybody changes houses: that is today. Soup? |
| start | Level, calm | Good day. I survey. I counted the tiles of Krateron, and I asked if I may count them once more from inside. Nobody said no. |
| start | Ring, thinking | They camp on our way home. When turn 5 begins, the house beside each home goes to the next side, with all that is built on it. |
| start | Ring, calm | Our garden goes to Yellow. Take the units out of it in time. Blue's three drills come to us. Leave them whole. |
| midway | Kettle, glad | Keys, everybody. Each house goes to the next guest. No pushing. There is soup after. |
| midway2 | Kettle, calm | Soup for the ones in front. You are thin. My guests are always too full to leave. You will see. |
| win | Needle, calm | Quiet, please. I am recording Krateron. I asked if I may. Nobody said no. Nobody said no. Nobody said no. |
| win | Hood, worried | It is stuck. |
| win | Ring, calm | It is right, three times. Nobody did say no. |
| win | Kettle, glad | And I asked if I may open an inn there. You looked at the soup. I took that for a yes. |
| again | Kettle, glad | You are back. Sit down. The houses stay where they are until next year. The soup is the same one. |
| hardstart | Kettle, worried | The keys are mixed up again. Today everybody changes twice. Eat first. |
| visit | Kettle | There is soup. There is / always soup. Sit down. |

### 132. The presents

| When | Who, mood | Words |
|---|---|---|
| card | | Everybody has a present. / None is what it looks like. |
| start | Plug, glad | You are through. They say: welcome, you are nearly home. Everybody here has a present for you, and a small question. |
| start | Hood, thinking | They want the planet. These are not presents. |
| start | Ring, calm | Their camps lie all round us. Three presents will come, and each one is a load. |
| midway | Bellows, glad | My present. An armour. I made it lighter, a little. Nothing can happen to who is in it. The armour still eats. |
| midway2 | Plug, glad | My present. A second home, with a line to it. It is on the far side of the planet. You are through. |
| midway3 | Other, calm | My present. Twelve spires for the tiles around your base. They are counted. Please do not walk into them. |
| win | Cage, low | I have no present. Only a question. My bird may be on Krateron. I asked if I may wait there and not look. Nobody said no. |
| win | Bellows, calm | I asked if the planet wants armour. All of it. Nobody said no. |
| win | Other, calm | I am Ring. Ring lives on Krateron. So I live there. I asked nobody. It is obvious. |
| win | Ring, calm | It is not. |
| win | Hood, low | A whole planet, and not one present for me. |
| again | Plug, glad | They say: welcome home again. There are more presents. I said you cannot wait. |
| hardstart | Plug, calm | They say the presents were too small. These are larger. I said you are delighted. |
| visit | Plug | The presents are still here. / Nobody took them back. |

### 46. Krateron

| When | Who, mood | Words |
|---|---|---|
| card | | Home. Three have moved in. / You never said no. |
| start | Ring, low | Home. Somebody has moved the columns. |
| start | Lady, calm | A little to the left. They stood in the view. |
| start | Officer, calm | Your number has not been called. Please wait outside your planet. |
| start | Machine, calm | Light found. Home found. Plant. Water. Plant. |
| start | Ring, calm | Three of them live here now, and the Officer has the most ore. It is your home. Take your time. |
| midway | Commander, glad | Good morning. You attack your own home. May I watch? Do not mind the one with the notepad. |
| midway2 | Machine, calm | Question to the people: is it home? No answer. Go on. |
| win | Ring, glad | Home. All of it is ours again. |
| win | Commander, glad | A fine attack. May we come in now? Through the door. You have one, I looked. |
| win | Ring, calm | They all still stand outside. Each asked you for this planet, and you said nothing. |
| win | Officer, calm | Silence counts as a yes. It is on the form. |
| win | Ring, calm | Then say no now, and they go home. |
| win | Hood, low | Not a word. |
| win | Machine, calm | Question to the people: is it home? No answer. |
| win | Machine, surprised | No answer is not a no. Home found. |
| win | Machine, glad | Lights on. All of them. Reason: everybody came home. |
| win | Lady, calm | It is a little full. One will get used to it. |
| win | Ring, glad | Half of our people left us once. Look at it now. You never said a word, and they all came. |
| win | Hood, glad | So it is not a no. I will show them their rooms. The good one is mine. |
| again | Ring, calm | Home. It is full, and it is loud. The three at the front want to play for it once more. Let them. |
| hardstart | Officer, calm | A form has turned up. The planet goes to who holds it for five turns. We filed it this morning. |
| visit | Ring | Home. A full house. / The light is on for you. |
