//! The pictures the stores want, in `.look/stores`: `cargo x pictures`. Which, how large and why: `docs/achievements.md`.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use game::{Control, Game, Input, Screen, languages};
use kit::sprite::{Paint, Sheet};
use kit::{Picture, Tone};

use crate::{Outcome, drawn, planet, png, root, screen};

/// The achievements and the two leaderboards, 64 pixels each, as text: `badges.py` beside it draws them.
const BADGES: &str = "art/source/achievements/look/badges.txt";
/// A letter of that text for each tone, in the order of [`Tone::ALL`].
const LETTERS: &str = "nsgwryebdtpf";
/// The picture of the week in pixels of the game.
const WIDE: i32 = 480;
const HIGH: i32 = 270;
/// The planet of the week: a scene of a planet alone, and the screen that makes it as large as it is wanted here.
const WEEK: (&str, Screen) =
    ("planet-3", Screen { width: 420, height: 240, density: 1.0, covered: [0.0; 4] });

/// The nine of iPhone and iPad. A number is a planet of the map: [`shown`].
const NINE: &[&str] =
    &["title", "53 1", "fight", "fog-lava", "80", "space-galaxies", "free-two", "skills-all", "80 1"];
/// The eight of Google Play, for phones and for tablets.
const EIGHT: &[&str] =
    &["fight", "53 1", "fog-lava", "80", "space-galaxies", "free-two", "skills-all", "80 1"];
/// The pages of both stores: a folder for each, Apple's name for a screen, our size, its scenes in the order they stand
/// there. iPhone Duo has one set for both of its displays.
const PAGE: [(&str, &str, &str, &[&str]); 6] = [
    ("page", "APP_IPHONE_67", "store-phone", NINE),
    ("page", "APP_IPAD_PRO_3GEN_129", "store-pad", NINE),
    (
        "page",
        "APP_IPHONE_DUO",
        "duo-open",
        &["title", "53 1", "fight", "fog-lava", "space-galaxies", "free-two", "skills-all"],
    ),
    ("page", "APP_IPHONE_DUO", "duo-closed", &["80", "80 1", "home-saucer"]),
    ("google-play", "phone", "play", EIGHT),
    ("google-play", "tablet", "play-wide", EIGHT),
];

/// The pictures of both pages in every language, or in one to look at, in folders as `scripts/stores/page.mjs` reads them.
pub fn page(only: Option<&str>) -> Outcome {
    let stores = root().join(".look/stores");
    for store in ["page", "google-play"].map(|store| stores.join(store)).iter().filter(|store| store.exists())
    {
        fs::remove_dir_all(store).map_err(|why| why.to_string())?;
    }
    for language in languages().filter(|language| only.is_none_or(|only| only == *language)) {
        for (at, (store, place, size, scenes)) in PAGE.into_iter().enumerate() {
            let screen = screen(size)?;
            for (i, scene) in scenes.iter().enumerate() {
                let mut game = shown(scene, language)?;
                let bytes = drawn(&mut game, screen, screen.scale() as usize);
                let name = format!("{}{:02}-{}", at + 1, i + 1, scene.replace(' ', "-"));
                save(&stores.join(store).join(language).join(place), &name, &bytes)?;
            }
        }
        println!("{language}: {}", PAGE.iter().map(|(.., scenes)| scenes.len()).sum::<usize>());
    }
    Ok(())
}

/// A scene by its name, or a planet of the map by its number, once its first talk is over. `53 1`: after one line of
/// it, when the second one speaks.
fn shown(scene: &str, language: &str) -> Result<Game, String> {
    game::speak(language);
    if !scene.starts_with(|letter: char| letter.is_ascii_digit()) {
        return Game::scene(scene).ok_or(format!("no such scene: {scene}"));
    }
    let (number, lines) = scene.split_once(' ').unwrap_or((scene, ""));
    let level = planet(number).ok_or(format!("no such planet: {scene}"))?;
    let all = level.says.iter().filter(|say| say.moment == "start").count();
    let mut game = Game::level(level, false);
    game.input(Input::Still(true));
    game.frame(0.0);
    for _ in 0..lines.parse().unwrap_or(all) {
        // While somebody speaks the first key is the one that goes on.
        let key = game.controls().into_iter().next().ok_or(format!("no key: {scene}"))?;
        press(&mut game, &key);
    }
    Ok(game)
}

fn press(game: &mut Game, key: &Control) {
    let scale = game.scale() as f32;
    let [x, y] = [0, 1].map(|i| (key.place[i] + key.place[i + 2] / 2) as f32 * scale);
    game.input(Input::Press { id: 1, x, y });
    game.frame(0.05);
    game.input(Input::Release { id: 1, x, y });
    game.frame(0.0);
    game.frame(0.0);
}

pub fn run() -> Outcome {
    let text = fs::read_to_string(root().join(BADGES)).map_err(|why| format!("{BADGES}: {why}"))?;
    let stores = root().join(".look/stores");
    let mut count = 0;
    for block in text.split("\n\n") {
        let (id, badge) = badge(block)?;
        // Of a leaderboard Apple shows the middle only, 624 high: 64 pixels of 9 fit into it.
        let apple = if id.starts_with("board.") { amid(&badge, 9, 1024) } else { png::write(&badge, 16) };
        save(&stores.join("apple"), id, &apple)?;
        save(&stores.join("google"), id, &png::write(&badge, 8))?;
        count += 1;
    }
    save(&stores.join("apple"), "week", &png::write(&framed(&space()?)?, 8))?;
    println!(".look/stores: {count} for apple and for google, and week.png");
    Ok(())
}

fn save(folder: &Path, id: &str, bytes: &[u8]) -> Outcome {
    fs::create_dir_all(folder).map_err(|why| why.to_string())?;
    fs::write(folder.join(format!("{id}.png")), bytes).map_err(|why| format!("{id}: {why}"))
}

fn badge(block: &str) -> Result<(&str, Picture), String> {
    let mut rows = block.lines();
    let id = rows.next().and_then(|head| head.split(' ').next()).ok_or("a picture without a name")?;
    let rows: Vec<&str> = rows.collect();
    let mut picture = Picture::new(rows.first().map_or(0, |row| row.len()), rows.len(), Tone::Night);
    for (y, row) in rows.iter().enumerate() {
        for (x, letter) in row.chars().enumerate() {
            let tone = LETTERS.find(letter).ok_or(format!("{id}: no tone {letter}"))?;
            picture.set(x as i32, y as i32, Tone::ALL[tone]);
        }
    }
    Ok((id, picture))
}

/// A picture in the middle of a square of night, each of its pixels so many screen pixels.
fn amid(badge: &Picture, enlarge: usize, side: usize) -> Vec<u8> {
    let mut square = Picture::new(side, side, Tone::Night);
    let [left, top] = [badge.width, badge.height].map(|length| (side - length * enlarge) / 2);
    for (i, tone) in badge.tones.iter().enumerate() {
        let [x, y] = [left + i % badge.width * enlarge, top + i / badge.width * enlarge];
        square.fill(x as i32, y as i32, enlarge as i32, enlarge as i32, *tone);
    }
    png::write(&square, 1)
}

/// The pixels of a hexagon on its point, as `kit::shape` and `badges.py` have it.
fn hexagon([x, y]: [i32; 2], radius: i32) -> HashSet<[i32; 2]> {
    let reach = f64::from(radius);
    let inside = |i: f64, j: f64| i.abs() <= reach * 0.866 && j.abs() + i.abs() * 0.5774 <= reach;
    let all = (0..2 * radius).flat_map(|i| (0..2 * radius).map(move |j| [i, j]));
    let middle = reach - 0.5;
    all.filter(|[i, j]| inside(f64::from(*i) - middle, f64::from(*j) - middle))
        .map(|[i, j]| [x - radius + i, y - radius + j])
        .collect()
}

/// Lines around a shape, each as thick as said: its border, taken off again and again. Gives what is left inside.
fn lines(picture: &mut Picture, mut left: HashSet<[i32; 2]>, bands: &[(Tone, usize)]) -> HashSet<[i32; 2]> {
    for &(tone, thick) in bands {
        for _ in 0..thick {
            let around = |[x, y]: [i32; 2]| [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]];
            let edge: Vec<_> = left
                .iter()
                .copied()
                .filter(|at| around(*at).iter().any(|near| !left.contains(near)))
                .collect();
            for [x, y] in edge {
                picture.set(x, y, tone);
                left.remove(&[x, y]);
            }
        }
    }
    left
}

/// The planet of the week for its challenge and its activity, 480 x 270, eight screen pixels each: in the white
/// hexagon with the key of the week, as its achievements, the lines three times as thick as the hexagon is as large.
/// Around it the space of the map. All of it lies in the middle 366 x 191, which Apple always shows.
fn framed(space: &Picture) -> Result<Picture, String> {
    let (scene, screen) = WEEK;
    let mut game = Game::scene(scene).ok_or(format!("no such scene: {scene}"))?;
    game.input(Input::Still(true));
    game.input(Input::Screen(screen));
    game.frame(0.0);
    let near = game.picture();
    // Its sky is all that hangs together with the corners.
    let (wide, high) = (near.width as i32, near.height as i32);
    let mut sky = HashSet::new();
    let mut next = vec![[0, 0], [wide - 1, 0], [0, high - 1], [wide - 1, high - 1]];
    while let Some([x, y]) = next.pop() {
        if near.at(x, y) == Some(near.sky) && sky.insert([x, y]) {
            next.extend([[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]);
        }
    }
    let planet: Vec<[i32; 2]> =
        (0..high).flat_map(|y| (0..wide).map(move |x| [x, y])).filter(|at| !sky.contains(at)).collect();
    let span = |i: usize| {
        planet.iter().fold([i32::MAX, i32::MIN], |[least, most], at| [least.min(at[i]), most.max(at[i])])
    };

    // Space without its planet: what lies at the right of it.
    let mut picture = cut(space, [space.width as i32 - WIDE / 2, space.height as i32 / 2]);
    let middle = [WIDE / 2, HIGH / 2];
    let window = lines(&mut picture, hexagon(middle, 95), &[(Tone::Snow, 6), (Tone::Night, 3)]);
    window.iter().for_each(|[x, y]| picture.set(*x, *y, Tone::Night));
    let from = [0, 1].map(|i| middle[i] - (span(i)[0] + span(i)[1] + 1) / 2);
    for &[x, y] in &planet {
        let at = [x + from[0], y + from[1]];
        if !window.contains(&at) {
            return Err(format!("{scene} does not fit into its hexagon"));
        }
        picture.set(at[0], at[1], near.at(x, y).unwrap_or(Tone::Night));
    }
    let key = [middle[0] + 56, middle[1] + 54];
    let inside = lines(&mut picture, hexagon(key, 20), &[(Tone::Night, 1)]);
    inside.iter().for_each(|[x, y]| picture.set(*x, *y, Tone::Shade));
    let sign = Sheet::SignsBig.sprite("again").ok_or("no sign again")?;
    let ink = Paint { ink: Some(Tone::Snow), ..Paint::default() };
    sign.draw(&mut picture, key[0] - sign.width / 2, key[1] - sign.height / 2, ink);
    Ok(picture)
}

/// What the game draws when Play is tapped at a planet of the map, before its day comes: the planet near, in
/// space, and nothing of the interface. On a screen so large that the planet has room on every side.
fn space() -> Result<Picture, String> {
    let mut game = Game::scene("space-hard").ok_or("no such scene: space-hard")?;
    game.input(Input::Screen(Screen { width: 1000, height: 550, density: 1.0, covered: [0.0; 4] }));
    game.frame(0.0);
    let play = game.controls().into_iter().find(|control| control.name == "Play").ok_or("no key Play")?;
    press(&mut game, &play);
    Ok(game.picture().clone())
}

/// A part of a picture as large as the picture of the week, around this middle.
fn cut(from: &Picture, [x, y]: [i32; 2]) -> Picture {
    let mut picture = Picture::new(WIDE as usize, HIGH as usize, Tone::Night);
    for (i, j) in (0..WIDE).flat_map(|i| (0..HIGH).map(move |j| (i, j))) {
        picture.set(i, j, from.at(x - WIDE / 2 + i, y - HIGH / 2 + j).unwrap_or(Tone::Night));
    }
    picture
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_of_the_pages_can_be_drawn() {
        for scene in PAGE.iter().flat_map(|(.., scenes)| *scenes) {
            assert!(shown(scene, "en").is_ok(), "{scene}");
        }
    }
}
