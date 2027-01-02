//! Commands for working on the game: `cargo x <command>`.

mod pictures;
mod play;
mod png;
mod song;
mod sounds;
mod tap;
mod times;
mod voices;
mod web;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use game::{Game, Input, Proof, Screen, languages, scenes};
use rules::{Level, planets};

const HELP: &str = "cargo x check                         all that the checks run: format, lint, tests
cargo x check long                    for the end of a milestone: the campaign on every screen
cargo x look <scene> [size] [language] [scale]
                                      a picture of a scene in .look; size: phone, lying, tablet, window, desktop, play, play-wide, banner
cargo x look all [size] [language]    every scene
                                      language: its two letters, or long, a made-up one a third wider
cargo x words <language>              what is missing or wrong in a language, each with its line
cargo x words                         one line for each language
cargo x play [planet] [matches]       bots play a galaxy, a planet or all that are finished: is it fair?
cargo x play free|skills [matches]    the same for free play, and for what its rivals learn
cargo x play weeks [matches]          the same for the planets of the weeks
THREADS=8 cargo x play ...            with more threads than 3
cargo x tap <planet> [hard] <taps>    plays by hand from the terminal
cargo x times                         milliseconds for each step of a picture
cargo x sounds                        writes the sound files
cargo x song <name>                   a song of the game as a file in .look, and how long it took
cargo x pictures                      the pictures of the achievements for the stores, in .look/stores
cargo x pictures page                 those of the App Store page in all languages, in .look/stores/page
cargo x web                           the web build, in dist
cargo x serve [port]                  the web build in a browser, http://localhost:8080
cargo x scenes                        the names of all scenes";

type Outcome = Result<(), String>;

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let outcome = match words[..] {
        ["check"] => check(),
        ["check", "long"] => cargo(&[
            "test",
            "--quiet",
            "--release",
            "--workspace",
            "--",
            "--ignored",
            "--skip",
            "towers_on_free_planets",
        ]),
        ["look", scene, ref rest @ ..] => look(scene, rest),
        ["sheet", size, at] => sheet(size, at),
        ["moment", scene, size, control] => moment(scene, size, control),
        ["words"] => {
            languages().for_each(|language| println!("{language}: {}", state(&game::prove(language))));
            Ok(())
        }
        ["words", language] => proof(language),
        ["play", ref rest @ ..] => play::run(rest),
        ["tap", ref rest @ ..] => tap::run(rest),
        ["times"] => times::run(),
        ["sounds"] => sounds::run(),
        ["song", name, ref rest @ ..] => song::run(name, rest),
        ["web"] => web::build(),
        ["serve", ref rest @ ..] => web::serve(rest.first().unwrap_or(&"8080")),
        ["pictures"] => pictures::run(),
        ["pictures", "page"] => pictures::page(),
        ["scenes"] => {
            println!("{}", scenes().join("\n"));
            Ok(())
        }
        _ => Err(HELP.into()),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn cargo(words: &[&str]) -> Outcome {
    let status = Command::new("cargo").args(words).current_dir(root()).status();
    match status {
        Ok(status) if status.success() => Ok(()),
        Ok(_) => Err(format!("failed: cargo {}", words.join(" "))),
        Err(why) => Err(format!("cargo does not start: {why}")),
    }
}

fn check() -> Outcome {
    cargo(&["fmt", "--all", "--check"])?;
    cargo(&["clippy", "--quiet", "--workspace", "--all-targets", "--", "-D", "warnings"])?;
    cargo(&["test", "--quiet", "--workspace"])
}

/// In one line how far a language is.
fn state(proof: &Proof) -> String {
    match (proof.missing.len(), proof.wrong.len()) {
        (0, 0) => "whole".into(),
        (missing, wrong) => format!("{missing} missing, {wrong} wrong"),
    }
}

fn proof(language: &str) -> Outcome {
    if !languages().any(|one| one == language) {
        return Err(format!(
            "no such language: {language}. Known: {}",
            languages().collect::<Vec<_>>().join(", ")
        ));
    }
    let proof = game::prove(language);
    proof.missing.iter().chain(&proof.wrong).for_each(|line| println!("crates/game/words/{line}"));
    println!("{language}: {}", state(&proof));
    if proof == Proof::default() { Ok(()) } else { Err(format!("{language} is not whole")) }
}

/// A planet of the map by its name or number.
fn planet(word: &str) -> Option<&'static Level> {
    let is_it = |level: &&Level| game::name(level).eq_ignore_ascii_case(word) || level.id.to_string() == word;
    planets().iter().find(is_it)
}

/// The screens of the pictures in `docs/interface`.
fn screen(size: &str) -> Result<Screen, String> {
    let (width, height, density, covered) = match size {
        "phone" => (780, 1688, 2.0, [47.0, 0.0, 34.0, 0.0]),
        "lying" => (1688, 780, 2.0, [0.0, 0.0, 21.0, 0.0]),
        "tablet" => (1640, 2360, 2.0, [24.0, 0.0, 20.0, 0.0]),
        "window" => (1170, 1490, 2.0, [0.0; 4]),
        "desktop" => (1440, 900, 1.0, [0.0; 4]),
        "play" => (1080, 1920, 3.0, [0.0; 4]), // the store page, drawn with the scale 4
        "play-wide" => (2560, 1440, 2.0, [0.0; 4]), // the same for tablets, with the scale 5
        "banner" => (1400, 500, 1.0, [0.0; 4]), // its banner before the keys are cut off, with the scale 2
        "duo-open" => (2853, 2007, 3.0, [0.0, 84.0, 34.0, 0.0]), // iPhone Duo in the App Store, with the scale 6
        "duo-closed" => (1398, 2034, 3.0, [0.0, 84.0, 34.0, 0.0]), // the same, with the scale 5
        "store-phone" => (1320, 2868, 3.0, [62.0, 0.0, 34.0, 0.0]), // the largest iPhone there, with the scale 5
        "store-pad" => (2064, 2752, 2.0, [24.0, 0.0, 20.0, 0.0]), // the largest iPad there, with the scale 7
        _ => {
            return Err(format!(
                "no such size: {size}. Known: phone, lying, tablet, window, desktop, play, play-wide, banner, duo-open, duo-closed, store-phone, store-pad"
            ));
        }
    };
    Ok(Screen { width, height, density, covered })
}

fn look(scene: &str, rest: &[&str]) -> Outcome {
    let (mut size, mut enlarge, mut spoken) = ("phone", 3, "");
    for word in rest {
        match word.parse() {
            Ok(scale) => enlarge = scale,
            Err(_) if *word == "long" => {
                game::speak_long();
                spoken = word;
            }
            Err(_) if languages().any(|language| language == *word) => {
                game::speak(word);
                spoken = word;
            }
            Err(_) => size = word,
        }
    }
    let screen = screen(size)
        .map_err(|why| format!("{why}. Languages: {}", languages().collect::<Vec<_>>().join(", ")))?;
    let ending = if spoken.is_empty() { size.to_owned() } else { format!("{size}-{spoken}") };
    let wanted = if scene == "all" { scenes() } else { vec![scene] };
    let folder = root().join(".look");
    fs::create_dir_all(&folder).map_err(|why| why.to_string())?;
    for scene in wanted {
        let bytes = draw(scene, screen, enlarge)?;
        let file = folder.join(format!("{scene}-{ending}.png"));
        fs::write(&file, bytes).map_err(|why| why.to_string())?;
        println!(".look/{scene}-{ending}.png");
    }
    Ok(())
}

/// The four skies that stand still, side by side.
fn sheet(size: &str, at: &str) -> Outcome {
    let mut all: Option<kit::Picture> = None;
    for (i, look) in ["chart", "trails", "suns", "meteors"].into_iter().enumerate() {
        let mut game = Game::scene(&format!("{look}-{at}")).ok_or("no such scene")?;
        game.input(Input::Still(true));
        game.input(Input::Screen(screen(size)?));
        (0..3).for_each(|_| drop(game.frame(0.05)));
        let one = game.picture();
        let mut wide =
            all.unwrap_or_else(|| kit::Picture::new(one.width * 2, one.height * 2, kit::Tone::Night));
        for (k, tone) in one.tones.iter().enumerate() {
            let (x, y) = (k % one.width + i % 2 * one.width, k / one.width + i / 2 * one.height);
            wide.set(x as i32, y as i32, *tone);
        }
        all = Some(wide);
    }
    let file = root().join(format!(".look/sheet-{size}-{at}.png"));
    fs::write(file, png::write(&all.expect("four pictures"), 2)).map_err(|why| why.to_string())
}

/// A control is pressed, and a picture every 0.17 seconds after it.
fn moment(scene: &str, size: &str, control: &str) -> Outcome {
    let mut game = Game::scene(scene).ok_or("no such scene")?;
    game.input(Input::Screen(screen(size)?));
    if let Ok(way) = std::env::var("WAY") {
        game.sketch(0, way.parse().map_err(|_| "a number")?);
    }
    (0..20).for_each(|_| drop(game.frame(0.05)));
    let names: Vec<String> = game.controls().into_iter().map(|control| control.name).collect();
    let at = control.parse().ok().or_else(|| names.iter().position(|name| name == control));
    game.input(Input::Control(at.ok_or(format!("no {control}: {names:?}"))?));
    let mut all: Option<kit::Picture> = None;
    for at in 0..10 {
        let one = game.picture().clone();
        let mut wide =
            all.unwrap_or_else(|| kit::Picture::new(one.width * 5, one.height * 2, kit::Tone::Night));
        for (i, tone) in one.tones.iter().enumerate() {
            let (x, y) = (i % one.width + at % 5 * one.width, i / one.width + at / 5 * one.height);
            wide.set(x as i32, y as i32, *tone);
        }
        all = Some(wide);
        (0..6).for_each(|_| drop(game.frame(0.017)));
    }
    let file =
        root().join(format!(".look/moment-{scene}-{size}-{}.png", std::env::var("WAY").unwrap_or_default()));
    fs::write(file, png::write(&all.expect("ten pictures"), 1)).map_err(|why| why.to_string())
}

/// A scene that stands still, on this screen, as the bytes of a file.
fn draw(scene: &str, screen: Screen, enlarge: usize) -> Result<Vec<u8>, String> {
    let mut game =
        Game::scene(scene).ok_or(format!("no such scene: {scene}. Known: {}", scenes().join(", ")))?;
    game.input(Input::Still(true));
    game.input(Input::Screen(screen));
    // The far planet stands in the second picture.
    (0..4).for_each(|_| drop(game.frame(0.05)));
    let picture = game.picture();
    Ok(if enlarge == screen.scale() as usize {
        png::cut(picture, enlarge, screen.width as usize, screen.height as usize)
    } else {
        png::write(picture, enlarge)
    })
}
