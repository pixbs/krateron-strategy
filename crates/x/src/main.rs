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
        ["sketch", which, size, way, ref rest @ ..] => sketch(which, size, way, rest),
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

/// SKETCH: one of the five screens after some touches, `drag:50,50,20,80`, `tap:50,50`, `zoom:3`, `wait:2`, in hundredths
/// of the screen; `shot` writes a picture.
fn sketch(which: &str, size: &str, way: &str, rest: &[&str]) -> Outcome {
    let screen = screen(size)?;
    Game::switch(0, way == "b");
    let mut game = Game::sketch(which.parse().map_err(|_| "no number")?).ok_or("no such screen")?;
    game.input(Input::Screen(screen));
    let wait = |game: &mut Game, seconds: f64| (0..(seconds * 60.) as usize).for_each(|_| drop(game.frame(1. / 60.)));
    wait(&mut game, 1.);
    let (w, h) = (screen.width as f32 / 100., screen.height as f32 / 100.);
    let mut count = 0;
    for word in rest {
        let (what, numbers) = word.split_once(':').unwrap_or((word, ""));
        let n: Vec<f32> = numbers.split(',').filter_map(|n| n.parse().ok()).collect();
        match what {
            "drag" => {
                let at = |t: f32| ((n[0] + (n[2] - n[0]) * t) * w, (n[1] + (n[3] - n[1]) * t) * h);
                let (x, y) = at(0.);
                game.input(Input::Press { id: 1, x, y });
                for i in 1..=30 {
                    let (x, y) = at(i as f32 / 30.);
                    game.input(Input::Move { id: 1, x, y });
                    game.frame(1. / 60.);
                }
                wait(&mut game, 0.3);
                let (x, y) = at(1.);
                game.input(Input::Release { id: 1, x, y });
            }
            "tap" => {
                let (x, y) = (n[0] * w, n[1] * h);
                game.input(Input::Press { id: 1, x, y });
                wait(&mut game, 0.1);
                game.input(Input::Release { id: 1, x, y });
            }
            "zoom" => game.input(Input::Wheel { x: 50. * w, y: 45. * h, notches: n[0] }),
            "wait" => wait(&mut game, n[0].into()),
            "follow" => Game::switch(1, n[0] > 0.),
            "name" => {
                let at = game.controls().iter().position(|control| control.name.replace(' ', "-") == numbers);
                let names = || game.controls().iter().map(|control| control.name.clone()).collect::<Vec<_>>();
                let at = at.ok_or_else(|| format!("no {numbers} in {:?}", names()))?;
                game.input(Input::Control(at));
                wait(&mut game, 1.);
            }
            "way" => Game::switch(0, n[0] > 0.),
            "slide" => (0..20).for_each(|_| {
                game.input(Input::Slide { right: n[0] * w / 20., down: n[1] * h / 20. });
                game.frame(1. / 60.);
            }),
            _ => {
                count += 1;
                let file = root().join(".look").join(format!("s{which}-{size}-{way}-{count}.png"));
                fs::create_dir_all(root().join(".look")).map_err(|why| why.to_string())?;
                fs::write(&file, png::write(game.picture(), 2)).map_err(|why| why.to_string())?;
            }
        }
    }
    Ok(())
}

/// A scene that stands still, on this screen, as the bytes of a file.
fn draw(scene: &str, screen: Screen, enlarge: usize) -> Result<Vec<u8>, String> {
    let mut game =
        Game::scene(scene).ok_or(format!("no such scene: {scene}. Known: {}", scenes().join(", ")))?;
    game.input(Input::Still(true));
    game.input(Input::Screen(screen));
    game.frame(0.0);
    let picture = game.picture();
    Ok(if enlarge == screen.scale() as usize {
        png::cut(picture, enlarge, screen.width as usize, screen.height as usize)
    } else {
        png::write(picture, enlarge)
    })
}
