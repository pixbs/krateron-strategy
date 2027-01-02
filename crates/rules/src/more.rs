//! A sketch of 2.0: three more galaxies and the open sky. Their planets are maps of today with another ground, other
//! rivals and another name.

use crate::level::{Galaxy, Level};

/// What a planet of the sketch is like.
#[derive(Clone, Copy, Debug)]
pub struct More {
    pub title: &'static str,
    /// Two rows, `|` between them.
    pub card: &'static str,
    /// The word of a home.
    pub ground: &'static str,
    /// The races of the units and of the buildings, for each rival.
    pub looks: [[&'static str; 2]; 3],
}

/// So many solar systems and planets are made by hand, and the systems of one galaxy.
pub const SYSTEMS: usize = 24;
pub const PLANETS: usize = 102;
pub const EACH: usize = 6;

struct System {
    id: &'static str,
    title: &'static str,
    looks: [&'static str; 2],
    /// Ground, name, card.
    planets: &'static [[&'static str; 3]],
}

const fn system(
    id: &'static str,
    title: &'static str,
    looks: [&'static str; 2],
    planets: &'static [[&'static str; 3]],
) -> System {
    System { id, title, looks, planets }
}

const MORE: [System; 19] = [
    system(
        "jet",
        "Jet",
        ["keep", "tether"],
        &[
            ["lava", "The lighthouse", "He keeps a light for ships.|None has ever come."],
            ["lava", "The landing", "His lamp points inwards.|He likes to read."],
            ["lava", "The harbour", "Forty places for ships.|All of them are free."],
            ["lava", "The long night", "Something moves out there.|He has not looked up."],
            ["lava", "The lamp room", "He turns the lamp round.|It is day, and he sees you."],
        ],
    ),
    system(
        "slate",
        "Slate",
        ["saucer", "fortress"],
        &[
            ["sand", "The warning", "Great danger, she calls.|All have fled already."],
            ["sand", "The empty town", "All doors stand open. Soup|is still on the table."],
            ["sand", "Louder", "She calls again. Somebody|answers in her own voice."],
            ["sand", "The echo", "The danger has a name.|It is hers, a little later."],
        ],
    ),
    system(
        "mica",
        "Mica",
        ["saucer", "keep"],
        &[
            ["moss", "One light on", "One light was left on,|in case somebody comes home."],
            ["moss", "The hallway", "It goes out at ten.|The machine cannot stop it."],
            ["moss", "The switch", "The switch has to be here.|It was not on the last one."],
            ["lava", "The last light", "It is dark now. You hear|the machine look for it."],
        ],
    ),
    system(
        "pyrite",
        "Pyrite",
        ["keep", "saucer"],
        &[
            ["moor", "The first map", "He sells a map to his base.|It is empty: draw it."],
            ["moor", "The new map", "This one is new, he says.|It is empty too."],
            ["moor", "The same map", "You have been here before.|He says you have not."],
            ["moor", "The old map", "Old maps cost more. They|have been empty longer."],
            ["moor", "The way there", "You found his base without|a map. He is proud of you."],
        ],
    ),
    system(
        "pumice",
        "Pumice",
        ["tether", "shell"],
        &[
            ["moor", "The parcel", "A parcel for this address.|This is not the address."],
            ["sand", "Next door", "Nobody here has ordered.|He asks for a signature."],
            ["moss", "The short cut", "He is not lost. He only|does not know where he is."],
            ["ice", "The address", "It says: First steps.|The parcel was for you."],
        ],
    ),
    system(
        "onyx",
        "Onyx",
        ["fortress", "keep"],
        &[
            ["lava", "The oath", "He swore to guard a planet.|Perhaps it was this one."],
            ["lava", "The second post", "Or this one. He guards it|a little, to be sure."],
            ["lava", "The third post", "Fewer towers stand here.|He cannot be everywhere."],
            ["lava", "The fourth post", "One tower, and a note:|Back soon."],
            ["lava", "The right one", "No tower at all. This must|be the one he forgot."],
        ],
    ),
    system(
        "salt",
        "Salt",
        ["basalt", "tether"],
        &[
            ["lava", "The kitchen", "Your people came for soup.|They are still eating."],
            ["ice", "The cellar", "It is cold, and it is full.|She calls it a little."],
            ["moss", "The garden", "After the soup some air.|After the air more soup."],
            ["ice", "The dining hall", "Nobody fits through the|door any more."],
        ],
    ),
    system(
        "chalk",
        "Chalk",
        ["shell", "basalt"],
        &[
            ["pearl", "One too wide", "He has measured it twice.|One tile has to go."],
            ["pearl", "Measured again", "Smaller than the last one.|Still one tile too wide."],
            ["pearl", "Which one?", "He asks which tile it is.|Nobody wants to say."],
            ["pearl", "Nearly right", "There is little left of it.|Now it is nearly right."],
        ],
    ),
    system(
        "opal",
        "Opal",
        ["shell", "saucer"],
        &[
            ["moss", "The surprise", "They are away for a week.|She makes it beautiful."],
            ["moss", "The first wall", "It was green and calm.|She finds it a bit loud."],
            ["moss", "Half white", "She cannot decide where|the wood should go."],
            ["pearl", "Nearly done", "The owners come today.|She asks you to be quick."],
            ["pearl", "All white", "They are back. They stand|at the door, very quiet."],
        ],
    ),
    system(
        "jasper",
        "Jasper",
        ["shell", "fortress"],
        &[
            ["sand", "Her fortress", "She has so much wall now.|It needs curtains."],
            ["pearl", "His white shell", "He knocked on the wall.|The wall was soft."],
            ["sand", "Her gate", "She keeps the gate shut.|It spoils the view."],
            ["pearl", "The fence", "Both ask you for help.|Neither wants to go back."],
        ],
    ),
    system(
        "gneiss",
        "Gneiss",
        ["tether", "fortress"],
        &[
            ["moss", "Form 11", "The wrong form from before|is the right one here."],
            ["ice", "Key 4", "You may have one key.|It opens another planet."],
            ["pearl", "Key 9", "This key fits. The house|belongs to somebody else."],
            ["lava", "The key office", "All keys hang here.|No hook has a number."],
            ["sand", "The right door", "Key, door and house fit.|He stamps it three times."],
        ],
    ),
    system(
        "quartz",
        "Quartz",
        ["keep", "shell"],
        &[
            ["ice", "Tuesday", "She collects the sound of|planets. Please be quiet."],
            ["ice", "Tuesday again", "The record jumps.|Today is like yesterday."],
            ["ice", "Still Tuesday", "You know this day by now.|One thing is not the same."],
            ["ice", "More Tuesday", "Your rival knows it too.|He was here yesterday."],
            ["ice", "Wednesday", "Lift the needle, and it is|another day at last."],
        ],
    ),
    system(
        "marble",
        "Marble",
        ["fortress", "basalt"],
        &[
            ["ice", "The new wall", "He is at page two of ninety.|He built you a wall."],
            ["ice", "Two walls", "Page nine. One wall more,|so that you can answer."],
            ["ice", "Three walls", "He reads the part on walls.|It is the longest one."],
            ["ice", "Four walls", "Nobody can see you now.|He says that is the point."],
            ["ice", "The last page", "Page ninety. It says:|see page two."],
        ],
    ),
    system(
        "clay",
        "Clay",
        ["tether", "keep"],
        &[
            ["lava", "The forge", "His armour is very good.|Nobody can walk in it."],
            ["lava", "The anvil", "The next one is heavier.|He is very pleased."],
            ["lava", "The cold iron", "Nothing can hurt them.|Nothing can move them."],
            ["lava", "The last coal", "The fire is nearly out.|They would like to go home."],
        ],
    ),
    system(
        "agate",
        "Agate",
        ["shell", "tether"],
        &[
            ["moor", "The open cage", "The rarest bird of all.|The cage is empty."],
            ["moss", "The feather", "It may have been here.|Please look quietly."],
            ["sand", "The dust", "It likes places like this.|One cannot see a thing."],
            ["pearl", "The song", "Somebody sings. It is only|the wind, once more."],
            ["moor", "The nest", "Back where it all began.|Please do not scare it."],
        ],
    ),
    system(
        "coral",
        "Coral",
        ["saucer", "saucer"],
        &[
            ["moss", "Wrong number", "They take you for a cook.|It is a large order."],
            ["moor", "Please hold", "They take you for the boss.|All of them want money."],
            ["pearl", "Line three", "They take you for the lady.|You may look around."],
            ["lava", "A call for you", "This call is for you.|Nobody knows who it is."],
        ],
    ),
    system(
        "garnet",
        "Garnet",
        ["basalt", "keep"],
        &[
            ["ice", "The other ring", "Basalt had two halves.|This one has a ring too."],
            ["ice", "Its twin", "It looks like the last one.|Both say they were first."],
            ["lava", "The real ring", "It says it is the real one.|So does yours."],
            ["lava", "The other half", "Two rings, and one leader.|He would like to lie down."],
        ],
    ),
    system(
        "krateron",
        "Krateron",
        ["shell", "saucer"],
        &[
            ["moss", "The meeting", "All you met stand here.|Each was promised this."],
            ["pearl", "The promise", "Each has it in writing.|It is the same writing."],
            ["sand", "The queue", "All have taken a number.|Each number is one."],
            ["lava", "The last door", "Behind it lies the planet.|Nobody has a key that fits."],
            ["ice", "Krateron", "It was promised to you too.|So go and take it."],
        ],
    ),
    system(
        "sky",
        "Nadir",
        ["keep", "shell"],
        &[
            ["moor", "Vire", "No map has this one. He has|sold three of them."],
            ["lava", "Telm", "A light is on down there.|Please switch it off."],
            ["moss", "Ruun", "He asks for a signature.|There is no parcel."],
            ["pearl", "Ossa", "There is always one more.|He counts them all."],
        ],
    ),
];

/// The names of the galaxies, the open sky last.
pub const GALAXIES: [&str; 5] = ["Home", "Lost things", "Swapped houses", "Far out", "Open sky"];

pub(crate) fn add(galaxies: &mut Vec<Galaxy>, planets: &mut Vec<Level>) {
    let today = planets.clone();
    // Of two sides and not the first lessons; those with more rivals for the last galaxy; from large to small.
    let usual: Vec<&Level> = today[3..].iter().collect();
    let many: Vec<&Level> = usual.iter().filter(|level| level.rivals.len() > 1).copied().collect();
    let mut sizes = usual.clone();
    sizes.sort_by_key(|level| std::cmp::Reverse(level.first.n));
    let mut next = 201;
    for (i, one) in MORE.iter().enumerate() {
        let at = EACH + i;
        let before = |from: usize, to: usize| galaxies[from..to].iter().map(|one| one.id.clone()).collect();
        let (needs, after): (usize, Vec<String>) = match i % EACH {
            // A galaxy begins when the one before is complete.
            0 => (EACH, before(at - EACH, at)),
            5 => (3, before(at - 4, at)),
            part => (1, before(at - part, at - part + 1)),
        };
        let ids: Vec<u32> = (0..one.planets.len() as u32).map(|k| next + k).collect();
        for (k, &[ground, title, card]) in one.planets.iter().enumerate() {
            let base = match one.id {
                "pyrite" => usual[9],
                "quartz" => usual[6],
                "garnet" => many[k / 2],
                "chalk" => sizes[k * (sizes.len() - 1) / 3],
                _ if i >= 12 => many[(i * 3 + k) % many.len()],
                _ => usual[(i * 5 + k * 7 + 2) % usual.len()],
            };
            let race = |ground: &str| match ground {
                "pearl" => "shell",
                "moss" => "saucer",
                "lava" => "keep",
                "sand" => "fortress",
                "moor" => "tether",
                _ => "basalt",
            };
            let [units, buildings] = one.looks;
            let looks = match one.id {
                "coral" => [[race(ground); 2]; 3],
                "krateron" => [["shell", "shell"], ["fortress", "fortress"], ["saucer", "saucer"]],
                // In turn: what was mixed up is both ways round.
                "jasper" if k % 2 == 1 => [[buildings, units], [units, buildings], [buildings, units]],
                _ => [[units, buildings], [buildings, units], [units, buildings]],
            };
            let more = Some(More { title, card, ground, looks });
            let id = ids[k];
            // The first one, then those in the middle in any order, then the last.
            let after = match k {
                0 => Vec::new(),
                _ if k + 1 == ids.len() => ids[1..k].to_vec(),
                _ => vec![ids[0]],
            };
            let change = |level: &Level| Level {
                id,
                after: after.clone(),
                gives: None,
                says: Vec::new(),
                was: None,
                races: Vec::new(),
                hard: None,
                checked: false,
                more,
                ..level.clone()
            };
            let hard = base.hard.as_deref().map(|hard| Box::new(change(hard)));
            planets.push(Level { hard, ..change(base) });
        }
        next += ids.len() as u32;
        galaxies.push(Galaxy { id: one.id.into(), needs, after, planets: ids, title: Some(one.title) });
    }
}
