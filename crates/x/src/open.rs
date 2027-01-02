//! Each planet as it opens, as sheets of pictures, never to merge.

use std::fs;

use game::{Game, Input, Key};

use crate::{Outcome, png, root, screen};

type Shot = (usize, usize, Vec<u8>);

struct Walk {
    game: Game,
    language: &'static str,
}

impl Walk {
    fn open(saved: &str, size: &str, language: &'static str) -> Self {
        let mut game = Game::new(Some(saved));
        game.input(Input::Screen(screen(size).expect("there is such a screen")));
        let mut new = Self { game, language };
        new.wait(2.5);
        new
    }

    fn names(&self) -> Vec<String> {
        game::speak("en");
        let all = self.game.controls();
        game::speak(self.language);
        all.into_iter().filter(|control| control.on).map(|control| control.name).collect()
    }

    fn has(&self, name: &str) -> bool {
        self.names().iter().any(|known| known.starts_with(name))
    }

    fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds / 0.05).round() as usize {
            self.game.frame(0.05);
        }
    }

    fn until(&mut self, names: &[&str]) -> bool {
        for _ in 0..400 {
            if names.iter().any(|name| self.has(name)) {
                return true;
            }
            self.wait(0.1);
        }
        false
    }

    fn press(&mut self, name: &str) -> bool {
        game::speak("en");
        let at = self.game.controls().iter().position(|one| one.on && one.name.starts_with(name));
        game::speak(self.language);
        match at {
            Some(at) => self.game.input(Input::Control(at)),
            None => println!("   no {name}: {:?}", self.names()),
        }
        at.is_some()
    }

    fn shot(&mut self, label: &str) -> Shot {
        self.game.input(Input::Hover { x: 0., y: 0. });
        self.game.frame(0.);
        let picture = self.game.picture();
        let mut rgba = Vec::new();
        picture.rgba(&mut rgba);
        println!("{label}: {}", self.game.said().replace('\n', " / "));
        (picture.width, picture.height, rgba)
    }
}

/// The save of somebody who has won so many planets in the order of the map.
fn won(count: usize) -> String {
    let all = rules::planets()[..count].iter().map(|planet| format!("best {} 90\n", planet.id));
    let told = ["land", "unit", "energy", "skills", "rank2", "rank3", "bases", "panels", "drill", "tower", "high", "harvest", "crossing", "again", "deep"];
    let heard: String = told.iter().map(|one| format!(" did-{one}")).collect();
    format!("rules 13\nmap 2\nheard win31 week service did-drag{heard}\n{}", all.collect::<String>())
}

fn sheet(name: &str, across: usize, shots: &[Shot]) -> Outcome {
    let folder = root().join(".look/open");
    fs::create_dir_all(&folder).map_err(|why| why.to_string())?;
    let (wide, high) = (shots[0].0 + 6, shots[0].1 + 6);
    let (width, height) = (wide * across, high * shots.len().div_ceil(across));
    let mut rows = Vec::with_capacity((width * 3 + 1) * height);
    for y in 0..height {
        rows.push(0);
        for x in 0..width {
            let (px, py) = (x % wide, y % high);
            let shot = shots.get(y / high * across + x / wide).filter(|(w, h, _)| px < *w && py < *h);
            rows.extend(shot.map_or([255, 0, 255], |(w, _, rgba)| {
                let at = (py * w + px) * 4;
                [rgba[at], rgba[at + 1], rgba[at + 2]]
            }));
        }
    }
    fs::write(folder.join(format!("{name}.png")), png::colours(width, height, &rows)).map_err(|why| why.to_string())?;
    println!(".look/open/{name}.png");
    Ok(())
}

/// Two sheets for each solar system: near on the map and as the match opens; the first words, the card once it is won, the
/// first words of the second visit.
pub fn run(size: &str, language: &'static str, wanted: &[&str]) -> Outcome {
    game::speak(language);
    let all = rules::planets();
    for galaxy in rules::galaxies() {
        if !wanted.is_empty() && !wanted.contains(&&*galaxy.id) {
            continue;
        }
        let ids: Vec<u32> = galaxy.planets.to_vec();
        let (mut near, mut opens, mut talks, mut cards, mut again) = (vec![], vec![], vec![], vec![], vec![]);
        for id in &ids {
            let at = all.iter().position(|planet| planet.id == *id).expect("it is on the map");
            let mut walk = Walk::open(&won(at), size, language);
            walk.game.input(Input::Key(Key::Accept));
            walk.wait(4.);
            near.push(walk.shot(&format!("{id} near")));
            if !walk.until(&["Play"]) {
                println!("   {id} has no Play: {:?}", walk.names());
            }
            walk.press("Play");
            walk.until(&["Skip", "End turn"]);
            walk.wait(6.);
            talks.push(walk.shot(&format!("{id} talk")));
            if walk.has("Skip") {
                walk.press("Skip");
            }
            walk.until(&["End turn"]);
            walk.wait(3.);
            opens.push(walk.shot(&format!("{id} opens {:?}", walk.names().len())));
            // Once it is won.
            let mut walk = Walk::open(&format!("{}start {id}\n", won(at + 1)), size, language);
            walk.game.input(Input::Key(Key::Accept));
            walk.wait(4.);
            // The next planet is near: its sun, and there this one.
            walk.press("Back");
            walk.wait(2.5);
            let name = game_name(id);
            if !walk.press(&name) {
                walk.press("Galaxy");
                walk.wait(2.5);
                walk.press(&system(&galaxy.id));
                walk.wait(3.);
                walk.press(&name);
            }
            walk.wait(3.);
            cards.push(walk.shot(&format!("{id} won")));
            walk.press("Second visit");
            walk.until(&["Skip", "End turn"]);
            walk.wait(6.);
            again.push(walk.shot(&format!("{id} second visit")));
        }
        let across = ids.len();
        near.extend(opens);
        talks.extend(cards);
        talks.extend(again);
        sheet(&format!("{}-{size}-{language}-opens", galaxy.id), across, &near)?;
        sheet(&format!("{}-{size}-{language}-words", galaxy.id), across, &talks)?;
    }
    Ok(())
}

fn game_name(id: &u32) -> String {
    let planet = rules::planets().iter().find(|planet| planet.id == *id).expect("it is on the map");
    game::speak("en");
    game::name(planet).to_string()
}

fn system(id: &str) -> String {
    let mut name = id.to_owned();
    name[..1].make_ascii_uppercase();
    name
}


/// The twelve planets of a galaxy of the open sky: near on the map, the first words, the match as it opens.
pub fn sky(size: &str, language: &'static str, galaxy: u32) -> Outcome {
    game::speak(language);
    let made = rules::planets().len();
    let (mut near, mut talks, mut opens) = (vec![], vec![], vec![]);
    for at in 0..12 {
        let first = 100_000 + galaxy * 12;
        let before: String = (0..at).map(|one| format!("best {} 90\n", first + one)).collect();
        let text = format!("{}sky {galaxy}\n{before}", won(made));
        let mut walk = Walk::open(&text, size, language);
        if at == 0 {
            near.push(walk.shot("title"));
        }
        walk.game.input(Input::Key(Key::Accept));
        walk.wait(4.);
        let shot = walk.shot(&format!("{} near", first + at));
        if at == 0 {
            near.clear();
            let back = ["Back", "Galaxy"].map(|key| {
                walk.press(key);
                walk.wait(2.5);
                walk.shot(key)
            });
            sheet(&format!("sky{galaxy}-{size}-{language}-map"), 2, &back)?;
            walk = Walk::open(&text, size, language);
            walk.game.input(Input::Key(Key::Accept));
            walk.wait(4.);
        }
        near.push(shot);
        if !walk.until(&["Play"]) {
            println!("   no Play: {:?}", walk.names());
        }
        walk.press("Play");
        walk.until(&["Skip", "End turn"]);
        walk.wait(6.);
        talks.push(walk.shot(&format!("{} talk", first + at)));
        if walk.has("Skip") {
            walk.press("Skip");
        }
        walk.until(&["End turn"]);
        walk.wait(3.);
        opens.push(walk.shot(&format!("{} opens", first + at)));
    }
    for (name, shots) in [("near", near), ("talk", talks), ("opens", opens)] {
        sheet(&format!("sky{galaxy}-{size}-{language}-{name}"), 6, &shots)?;
    }
    Ok(())
}

/// The last planet is won, and what comes then, until the first planet of the open sky.
pub fn end(size: &str, language: &'static str) -> Outcome {
    game::speak(language);
    let mut walk = Walk::open(&won(rules::planets().len() - 1), size, language);
    walk.game.tester();
    walk.game.input(Input::Key(Key::Accept));
    walk.wait(4.);
    let mut shots = vec![walk.shot("near")];
    walk.press("Play");
    walk.until(&["Skip", "End turn"]);
    walk.wait(4.);
    if walk.has("Skip") {
        walk.press("Skip");
    }
    walk.until(&["End turn"]);
    walk.wait(3.);
    shots.push(walk.shot("opens"));
    for key in ["Pause", "Test", "Win"] {
        walk.press(key);
        walk.wait(0.8);
    }
    for step in 0..40 {
        walk.wait(4.);
        shots.push(walk.shot(&format!("step {step} {:?}", walk.names())));
        if walk.has("Map") && !walk.has("Skip") {
            break;
        }
        walk.game.input(Input::Key(Key::Accept));
    }
    walk.wait(4.);
    shots.push(walk.shot(&format!("receipt {:?}", walk.names())));
    walk.game.input(Input::Key(Key::Accept));
    for part in 0..14 {
        walk.wait(0.3);
        shots.push(walk.shot(&format!("flight {part}")));
    }
    walk.wait(5.);
    shots.push(walk.shot(&format!("after {:?}", walk.names())));
    for (at, shots) in shots.chunks(12).enumerate() {
        sheet(&format!("end-{size}-{language}-{at}"), 6, shots)?;
    }
    Ok(())
}
