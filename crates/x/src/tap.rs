//! Plays a level from the terminal, tap by tap: for checks B and C in `docs/play.md`.

use std::fs;

use game::{Game, Input, Output, Sound};

use crate::{Outcome, png, root, screen};

/// Each pixel of the game is so many in the written picture, and taps are counted in those.
const ENLARGE: usize = 2;
/// Who waits longer than this has nothing to wait for but the line of help.
const CALM: f64 = 1.;

pub fn run(words: &[&str]) -> Outcome {
    let Some((level, taps)) = words.split_first() else {
        return Err("cargo x tap <level> <x,y a tap | x,y-x,y a drag | +seconds a wait> ...".into());
    };
    let mut hand = Hand::new(level)?;
    let deeds: Vec<&str> = taps.iter().flat_map(|word| word.split_whitespace()).collect();
    for (count, deed) in deeds.iter().enumerate() {
        // A wait right after a tap is a look at what it sets off.
        let watched = deeds.get(count + 1).is_some_and(|next| next.starts_with('+'));
        hand.play(deed, watched)?;
    }
    let folder = root().join(".look");
    fs::create_dir_all(&folder).map_err(|why| why.to_string())?;
    let name = format!("tap-{level}-{}", deeds.len());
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
    fn new(level: &str) -> Result<Self, String> {
        let number = level.parse().map_err(|_| format!("no such level: {level}"))?;
        let known = rules::campaign().into_iter().find(|known| known.id == number);
        let known = known.or_else(|| rules::Free::of(number).map(rules::Free::level));
        let mut game = Game::level(&known.ok_or(format!("no such level: {level}"))?, false);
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
        let mut next = Some(0.);
        while let Some(seconds) = next.filter(|seconds| *seconds < CALM) {
            let output: Output = self.game.frame(seconds.max(0.02));
            next = output.next;
        }
    }

    fn told(&self) -> String {
        let [taps, refused, undo] = self.counts;
        format!("{}\n{taps} taps, {refused} refused or nothing, {undo} undo\n", self.log.join("\n"))
    }
}
