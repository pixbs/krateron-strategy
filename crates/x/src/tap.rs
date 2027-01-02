//! Plays a level from the terminal, tap by tap: for checks B and C in `docs/play.md`.

use std::fs;

use game::{Game, Input, Output, Sound};

use crate::{Outcome, planet, png, root, screen};

/// Each pixel of the game is so many in the written picture, and taps are counted in those.
const ENLARGE: usize = 2;
/// Who waits longer than this has nothing to wait for but the line of help.
const CALM: f64 = 1.;
/// And nobody waits longer than this: the light of a high tower never stands still.
const LONGEST: f64 = 30.;

pub fn run(words: &[&str]) -> Outcome {
    let Some((level, rest)) = words.split_first() else {
        return Err("cargo x tap <planet> [hard] <x,y a tap | x,y-x,y a drag | +seconds a wait> ...".into());
    };
    let (hard, taps) = match rest {
        ["hard", taps @ ..] => (true, taps),
        taps => (false, taps),
    };
    let mut hand = Hand::new(level, hard)?;
    let deeds: Vec<&str> = taps.iter().flat_map(|word| word.split_whitespace()).collect();
    for (count, deed) in deeds.iter().enumerate() {
        // A wait right after a tap is a look at what it sets off.
        let watched = deeds.get(count + 1).is_some_and(|next| next.starts_with('+'));
        hand.play(deed, watched)?;
    }
    let folder = root().join(".look");
    fs::create_dir_all(&folder).map_err(|why| why.to_string())?;
    let name = format!("tap-{level}{}-{}", if hard { "-hard" } else { "" }, deeds.len());
    let write = |ending: &str, data: &[u8]| {
        fs::write(folder.join(format!("{name}.{ending}")), data).map_err(|why| why.to_string())
    };
    write("png", &png::write(hand.game.picture(), ENLARGE))?;
    write("log", hand.told().as_bytes())?;
    println!(".look/{name}.png");
    Ok(())
}

struct Hand {
    game: Game,
    log: Vec<String>,
    /// Taps, those that did nothing, and undo.
    counts: [u32; 3],
}

impl Hand {
    /// A planet of the map, a level of 1.1, a free planet, one of the open sky, from 100000 on, or that of a week: 9000000
    /// and its number.
    fn new(word: &str, hard: bool) -> Result<Self, String> {
        let number = word.parse().ok();
        let old = || rules::campaign().into_iter().find(|level| Some(level.id) == number);
        let free = || rules::Free::of(number?).map(rules::Free::level);
        let sky = || rules::sky::Place::of(number?).map(rules::sky::Place::level);
        let week = number.and_then(|number: u32| number.checked_sub(rules::WEEK));
        let level =
            planet(word).cloned().or_else(old).or_else(free).or_else(sky).or_else(|| week.map(rules::weekly));
        let mut level = level.ok_or(format!("no such planet: {word}"))?;
        if hard {
            level = *level.hard.ok_or(format!("{word} is not played hard"))?;
        }
        let mut game = Game::level(&level, hard);
        if let Some(week) = week {
            // In its last second, so that the try counts.
            game.time((game::week::ends(week) - 1) as f64);
        }
        game.input(Input::Still(true));
        game.input(Input::Screen(screen("phone")?));
        let mut hand = Self { game, log: Vec::new(), counts: [0; 3] };
        hand.rest();
        Ok(hand)
    }

    fn play(&mut self, deed: &str, watched: bool) -> Outcome {
        let wrong = || format!("`{deed}` is no tap, no drag and no wait");
        if let Some(seconds) = deed.strip_prefix('+') {
            self.wait(seconds.parse().map_err(|_| wrong())?);
            self.log.push(deed.into());
            return Ok(());
        }
        let place = |word: &str| {
            let (x, y) = word.split_once(',')?;
            Some([x.parse::<f32>().ok()?, y.parse::<f32>().ok()?])
        };
        let (from, to) = deed.split_once('-').unwrap_or((deed, deed));
        let (Some(from), Some(to)) = (place(from), place(to)) else { return Err(wrong()) };
        let under = self.under(from);
        let scale = self.game.scale() as f32 / ENLARGE as f32;
        let at = |part: f32| [0, 1].map(|i| (from[i] + (to[i] - from[i]) * part) * scale);
        let [x, y] = at(0.);
        self.game.input(Input::Press { id: 1, x, y });
        self.game.frame(0.05);
        for step in 1..=5 {
            let [x, y] = at(step as f32 / 5.);
            self.game.input(Input::Move { id: 1, x, y });
            self.game.frame(0.02);
        }
        let [x, y] = at(1.);
        self.game.input(Input::Release { id: 1, x, y });
        let first = self.game.frame(0.);
        let answer = if from != to {
            "drag"
        } else if first.sounds.contains(&Sound::No) {
            "refused"
        } else if first.sounds.is_empty() && first.save.is_none() {
            "nothing"
        } else {
            "done"
        };
        self.counts[0] += u32::from(from == to);
        self.counts[1] += u32::from(matches!(answer, "refused" | "nothing"));
        self.counts[2] += u32::from(under == "Undo" && answer == "done");
        self.log.push(format!("{deed} {answer}: {under}"));
        if !watched {
            self.rest();
        }
        Ok(())
    }

    /// The name of what is pressed there.
    fn under(&self, place: [f32; 2]) -> String {
        let [x, y] = place.map(|length| length as i32 / ENLARGE as i32);
        let far = |[left, top, width, height]: [i32; 4]| {
            (left + width / 2 - x).pow(2) + (top + height / 2 - y).pow(2)
        };
        let controls = self.game.controls().into_iter().filter(|control| {
            let [left, top, width, height] = control.place;
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        });
        controls.min_by_key(|control| far(control.place)).map_or("-".into(), |control| control.name)
    }

    fn wait(&mut self, mut seconds: f64) {
        while seconds > 0. {
            let step = seconds.min(0.05);
            self.game.frame(step);
            seconds -= step;
        }
    }

    /// Until it is the player's turn and nothing moves.
    fn rest(&mut self) {
        let (mut next, mut passed) = (Some(0.), 0.);
        while let Some(seconds) = next.filter(|seconds| *seconds < CALM && passed < LONGEST) {
            let step = seconds.max(0.02);
            let output: Output = self.game.frame(step);
            (next, passed) = (output.next, passed + step);
        }
    }

    fn told(&self) -> String {
        let [taps, refused, undo] = self.counts;
        format!("{}\n{taps} taps, {refused} refused or nothing, {undo} undo\n", self.log.join("\n"))
    }
}
