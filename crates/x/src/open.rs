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

/// What somebody with the save of 1.5.0 sees, as one sheet.
pub fn save(name: &str, size: &str, language: &'static str) -> Outcome {
    game::speak(language);
    let text = fs::read_to_string(root().join(format!("crates/game/tests/old/{name}.save"))).map_err(|why| why.to_string())?;
    let mut walk = Walk::open(&text, size, language);
    let mut shots = vec![walk.shot("title")];
    println!("{:?}", walk.names());
    walk.game.input(Input::Key(Key::Accept));
    walk.wait(4.);
    shots.push(walk.shot("first key"));
    println!("{:?}", walk.names());
    if walk.has("Pause") && walk.has("End turn") {
        walk.press("Pause");
        walk.wait(1.);
        shots.push(walk.shot("pause"));
        walk.press("Map");
        walk.wait(3.);
    }
    shots.push(walk.shot("map"));
    println!("{:?}", walk.names());
    for key in ["Back", "Galaxy"] {
        if walk.has(key) {
            walk.press(key);
            walk.wait(3.);
            shots.push(walk.shot(key));
            println!("{:?}", walk.names());
        }
    }
    for key in ["Lost things", "Home"] {
        if walk.has(key) {
            walk.press(key);
            walk.wait(3.);
            shots.push(walk.shot(key));
        }
    }
    walk.press("Coins");
    walk.wait(2.);
    shots.push(walk.shot("store"));
    walk.game.input(Input::Key(Key::Back));
    walk.wait(2.);
    walk.press("Free play");
    walk.wait(3.);
    shots.push(walk.shot("free play"));
    sheet(&format!("save-{name}-{size}-{language}"), 5, &shots)
}
