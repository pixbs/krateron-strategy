# Salt: the inn

Planets 80 to 83, the first system of the third galaxy, "Swapped houses". Kettle speaks. It gives Ember.

A line has 136 letters at most. A card and a `visit` are two rows of 30 letters at most, ` / ` between them. Numbers are first guesses for the bots to measure.

| | |
|---|---|
| Who lives there | Kettle runs the inn of the station. Her guests this year are basalt: some of ours, who got the key to the inn in the swap |
| What she wants | Nobody leaves hungry. So nobody leaves |
| Why one goes | Ours went in for one meal, nine days ago. You fetch them |
| The story | Our people got the key to an inn and sat down for one meal. Kettle cooks for people who wait forty years at the gate, so every guest is too full to get up, and she is glad of each new one, you too. You go through her three rooms and get our people up, and then all of them sit down in the hall for her farewell dinner |
| The joke | The kindest host is the hardest to leave: every no is heard as "a little more" |
| The end | You sit through her whole menu, the first guests who ever did. She lets all of them go with something warm for the way, and they book the same table for next year |
| The look | Units basalt, houses tether, one set of colours: copper. Four rooms of one inn, so four grounds: the kitchen on hot black plates, the stove itself. The cellar in ice, cold and dark. The garden in moss. The hall on white skin, one smooth laid table (assumed; ice if that pair fails its test) |
| Order | 80 first, then 81 and 82 in any order, 83 last |

In a level: `ground lava` for 80, `ice` for 81, `moss` for 82, `pearl` for 83, and `colours copper` on all four. The new sets of colours come with #898.

## The planets

| Planet | Idea of its own | n, land | The map in words |
|---|---|---|---|
| 80 The kitchen | Her guests are rank 2 from nine days of soup: nobody can take them, and they are too full to fight. But each eats 2 energy, and each of her panels gives 2. Rank 1 takes a panel, and one guest gets up | 3, 26 | Two round lands, a wide bridge of plates between them, lava all around. Hers: the base in the middle, six panels in a ring around it, the guests beside them, never on them |
| 81 The cellar | Three store rooms, each a small land of hers with a base of its own. Each base that falls pays 6 ore out of its jars: one room pays for the next | 4, 33 | One long aisle from your base to the far wall. Three rooms off it, each behind one door tile, each with a base, three tiles and a unit |
| 82 The back garden | Who sits still is overgrown. Mushrooms spread fast onto every free tile without a unit, on anybody's land, and a tile under them feeds nobody. Midway it rains, and they come up everywhere at once. You weed your land while you take theirs | 4, 37 | Two wide lands and a meadow between them, one pond. Twelve tiles of mushrooms at the start, most of them around her guests |
| 83 The hall, final | A dinner in nine courses. Nobody asks for land: a base of yours stands for 9 rounds, then all may get up. Each course comes in through two doors, larger than the one before. The waiters have eaten too: without energy they stay one turn more | 4, 30 | One long table: a band of land, your base in the middle, a door to her kitchen at each end |

| Planet | Sides, and who starts with what | Won by | How it is lost | Midway | Second visit |
|---|---|---|---|---|---|
| 80 | Blue, her guests: random, hostility 0. Four units of rank 2, six panels, 4 ore. Red: 4 tiles, three units of rank 1, 4 ore, little energy | 60 % for 2 turns | They sit down on every free tile and have 60 % first | Round 4: 10 energy for Red. She has sent soup | She has cooked again and the guests came back rested: hostility 40, six of rank 2. The soup of round 4 goes to them |
| 81 | Blue: short, 40, can learn Rank 2. Three lands, each a base, three tiles, one unit, 4 ore. Red: 5 tiles at the end of the aisle, two units, 6 ore | 60 % for 3 turns | The rooms grow together along the aisle and shut you in at its end | Each of the three bases that falls: 6 ore for Red. Three times, each with its jar | The shelves are full again and the guests sit on the jars: two units a room, one of rank 2, and a jar pays 4 |
| 82 | Blue: random, 20. 9 tiles, four units. Red: 10 tiles, two units, 5 ore. Spires spread at 25 % | 60 % for 3 turns | Your land grows over, your units go dark, the guests sit on what is left | Round 5: mushrooms on a third of all free tiles | It rained for a week: they spread at 50 %, and it rains in rounds 3 and 6 |
| 83 | Blue: short, 60, has Bright panels and Ember, a land with a base behind each door. Waves through both doors: round 2 two of rank 1, round 4 four, round 6 two of rank 1 and two of rank 2, round 8 four of rank 2. Red: 9 tiles, three units, one of rank 2, 6 ore | A base stands after 9 rounds | The last base falls, or Blue has 60 % for 3 turns | Round 5: she only speaks. That was the soup | A new menu: 12 rounds, the first wave in round 1, the last two of rank 2 only |

## The words

Who the figures are and how each of them talks: `docs/story.md`. When: the moment of `say` in the level, `docs/play.md`, "A level as text". Behind a name stands the mood.

### 80. The kitchen, entrance

Card: Our people went in for a meal. / They are still at the table.

| When | Who | Words |
|---|---|---|
| start | Ring, calm | Once a year all peoples change houses. This year some of ours got the key to an inn. They went in for one meal, nine days ago. |
| start | Kettle, glad | Guests! Sit down, sit down. You are thin. All three of you. |
| start | Ring, calm | I am a ring. |
| start | Kettle, glad | A thin ring. The soup is coming. |
| start | Ring, thinking | She feeds her guests from those panels. Rank 1 can take a panel. Take one, and a guest gets up. |
| claim | Ring, calm | Nine days of soup made them rank 2. You cannot take them, and they are too full to fight. But each eats 2 energy. |
| midway | Kettle, glad | Your units look thin. I have sent them soup. Do not thank me. |
| midway | Ring, thinking | She gave us 10 energy. We did not order that. |
| midway | Hood, glad | I did. |
| win | Kettle, surprised | They are getting up. Was something wrong with the soup? |
| win | Ring, calm | Nothing was wrong. They have to go home. |
| win | Kettle, worried | On an empty stomach? The others are in the cellar and in the garden. I will pack something. |
| again | Kettle, glad | You again. Good. You are still thin. The stove is on. |
| hardstart | Kettle, glad | I have cooked again. The smell went round, and every chair is taken. |
| hardstart | Ring, low | They came back by themselves. They are rested, so this time they push back. |
| visit | Kettle | Mind the plates. They are hot. / They are also the floor. |

### 81. The cellar, free

Card: The rest went down for a jar. / The cellar has three rooms.

| When | Who | Words |
|---|---|---|
| start | Ring, calm | The others went down to the cellar for one jar. It is cold and dark and all ice. They say it is like home. |
| start | Kettle, worried | Do not open the jars down there. They are for the guests. |
| start | Ring, calm | We are the guests. |
| start | Kettle, glad | Then open them. |
| start | Ring, thinking | Ours sit in three store rooms, each with a base. Rank 2 walks into a base. Each one that falls pays us 6 ore from its jars. |
| midway | Kettle, worried | That was the plum jar. Forty years old. Is it still good? |
| midway | Hood, glad | It is very good. |
| midway2 | Kettle, surprised | The pickles. Nobody ever finds the pickles. |
| midway3 | Kettle, thinking | The last shelf. I had forgotten that one. What is in it? |
| midway3 | Hood, glad | More plums. |
| win | Kettle, low | Three rooms, and every jar open. Forty years of plums. |
| win | Hood, calm | Thirty-nine. One year was pickles. |
| win | Kettle, glad | You counted. Nobody ever counts. Now come up, all of you. You must be hungry. |
| again | Kettle, glad | The shelves are full again. I could not look at them empty. |
| hardstart | Kettle, worried | I filled the shelves again. This time the guests sit right on the jars. |
| hardstart | Ring, low | Two units in each room now, one of them rank 2. And the new jars are small: 4 ore. |
| visit | Kettle | I put a jar aside for you. / It has your name on it. |

### 82. The back garden, free

Card: They went out for some air. / Mushrooms grew around them.

| When | Who | Words |
|---|---|---|
| start | Kettle, calm | The ones who could still walk went out into the garden. For some air. That was a week ago. |
| start | Hood, surprised | One of them has a mushroom on his head. |
| start | Kettle, glad | That is a good one. Do not pick it. It is not ready. |
| start | Ring, thinking | Mushrooms spread fast here. A tile under them feeds nobody. A unit that ends its move on them clears them. |
| start | Ring, calm | They will not get up while the garden is theirs. Take it, and weed our land as you go: who sits still here is overgrown. |
| midway | Kettle, glad | Rain. Good for the mushrooms. Now they all come up at once. |
| midway | Ring, worried | On our land too. Clear the tiles that feed your units first. |
| win | Kettle, surprised | You weeded the whole garden. Nobody has done that since they sat down. |
| win | Kettle, glad | And all you picked is in the pot now. So you stay for dinner. |
| win | Ring, calm | We take our people and go. |
| win | Hood, glad | After dinner. |
| again | Kettle, calm | It has grown over again. A garden does that when nobody weeds it. |
| hardstart | Kettle, glad | It has rained for a week. You should see the mushrooms. |
| hardstart | Ring, low | They spread twice as fast now. And it will rain twice. |
| visit | Kettle | The mushrooms are ready now. / You may pick one. |

### 83. The hall, final

Card: Her farewell dinner for all. / Nine courses. Nobody gets up.

| When | Who | Words |
|---|---|---|
| start | Kettle, glad | All of you at one table at last. Nobody goes home without the farewell dinner. Nine courses. |
| start | Hood, worried | Has anybody ever reached the last one? |
| start | Kettle, calm | This is the inn of a station. My guests wait forty years for their gate. I do not know small meals. |
| start | Ring, thinking | Nobody asks for land here. Keep a base standing for 9 rounds, and all of ours may get up. |
| start | Ring, calm | Each course comes in through the two doors, and each is larger than the one before. |
| rival | Ring, thinking | Her waiters have eaten too. Without energy they stay one turn more before they go dark. |
| midway | Kettle, glad | That was the soup. |
| midway | Hood, alarm | All of that was the soup? |
| win | Kettle, surprised | The last course. Nobody has ever reached the last course. |
| win | Kettle, low | Then you are full. Then you will all go now. |
| win | Ring, calm | Our people have booked the same table for next year. All of them. |
| win | Kettle, glad | All of them! Then take this for the way. It keeps a unit lit for one turn more without energy. |
| win | Ring, glad | That is Ember. From now on you can learn it. |
| win | Hood, glad | I will carry it. |
| win | Ring, calm | No. |
| again | Kettle, glad | Your table is free. It is always free. I give it to nobody else. |
| hardstart | Kettle, glad | A new menu. Twelve courses. I wrote it for you. |
| hardstart | Ring, low | Then it is 12 rounds. And the first course is on its way already. |
| visit | Kettle | Your chair is still warm. / I kept it so. |

### After a loss, on every planet
| When | Who | Words |
|---|---|---|
| loss | Kettle, glad | You are staying? Good. I will lay one more place. |
