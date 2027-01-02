//! Words that leave the screen or lie on each other: on every screen a scene shows, in the widest language.

use std::sync::Mutex;

use kit::key::inside;
use kit::text::{self, Written};

use crate::words::{in_each, in_widest, word};
use crate::{Game, Input, Screen};

const fn screen(width: u32, height: u32, density: f32, covered: [f32; 4]) -> Screen {
    Screen { width, height, density, covered }
}

const SCREENS: [Screen; 4] = [
    screen(780, 1688, 2.0, [47.0, 0.0, 34.0, 0.0]),
    screen(1640, 2360, 2.0, [24.0, 0.0, 20.0, 0.0]),
    screen(1440, 900, 1.0, [0.0; 4]),
    screen(1170, 1490, 2.0, [0.0; 4]),
];

/// Those that show parts of the game side by side, two people one after the other, or a moment on the way.
const PARTS: [&str; 9] = [
    "colours",
    "galaxy-swipe",
    "keys",
    "letters",
    "line",
    "shown",
    "talk-answer",
    "talk-bought",
    "talk-other",
];

/// What stands wrong among these lines. Signs and numbers may stand close.
fn wrong(lines: &[Written], [width, height]: [i32; 2]) -> Vec<String> {
    let mut all = Vec::new();
    let mut seen: Vec<&Written> = Vec::new();
    for line in
        lines.iter().filter(|(text, _)| text.chars().filter(|letter| letter.is_alphabetic()).count() > 1)
    {
        let near = |other: &&Written| {
            other.0 == line.0 && (0..2).all(|side| (other.1[side] - line.1[side]).abs() <= 2)
        };
        // The drawings of a word with a line around it are one.
        if seen.iter().any(near) {
            continue;
        }
        let (text, [x, y, wide, high]) = line;
        // Nobody sees the names of the next galaxy before it comes.
        if x + wide <= 0 || *x >= width || y + high <= 0 || *y >= height {
            continue;
        }
        if *x < 0 || x + wide > width || *y < 0 || y + high > height {
            all.push(format!("`{text}` leaves the screen"));
        }
        for (other, [u, v, w, h]) in &seen {
            if *x < u + w + 2 && *u < x + wide + 2 && *y < v + h && *v < y + high {
                all.push(format!("`{text}` lies on `{other}`"));
            }
        }
        seen.push(line);
    }
    all
}

/// Each screen has a thread of its own.
fn look(scenes: &[&str], languages: fn(&dyn Fn())) {
    let faults = Mutex::new(Vec::new());
    std::thread::scope(|threads| {
        for screen in SCREENS {
            let faults = &faults;
            threads.spawn(move || {
                languages(&|| {
                    for scene in scenes {
                        let mut game = Game::scene(scene).unwrap();
                        game.input(Input::Still(true));
                        game.input(Input::Screen(screen));
                        let lines = text::written(|| {
                            game.frame(0.0);
                        });
                        let size = [game.picture.width as i32, game.picture.height as i32];
                        let wrong = wrong(&lines, size).into_iter();
                        faults
                            .lock()
                            .unwrap()
                            .extend(wrong.map(|fault| format!("{scene} {size:?}: {fault}")));
                    }
                });
            });
        }
    });
    let faults = faults.into_inner().unwrap();
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn no_word_leaves_the_screen_or_lies_on_another() {
    look(
        &[
            "title-done",
            "map-first",
            "space-gate",
            "map-closed",
            "map-tower",
            "pause",
            "pause-map",
            "free",
            "guide",
            "skills",
            "build",
            "goal",
            "lesson",
            "win-all",
            "loss",
        ],
        |test| in_widest(test),
    );
}

/// The kit breaks the word of a key only at a blank, and the proof lets no key have a mark for a break. So what is left
/// is room: each of these words is whole on the screen and lies on no other.
#[test]
fn no_word_of_a_key_is_broken_in_any_language() {
    look(
        &[
            "settings",
            "pause",
            "pause-map",
            "free",
            "free-number",
            "free-planet",
            "build",
            "again",
            "skills-all",
            "store",
            "store-all",
        ],
        |test| in_each(test),
    );
}

#[test]
#[ignore = "the end of a milestone"]
fn no_word_of_any_scene_leaves_the_screen_or_lies_on_another() {
    let scenes = crate::scenes().into_iter();
    look(
        &scenes.filter(|scene| !PARTS.iter().any(|part| scene.starts_with(part))).collect::<Vec<_>>(),
        |test| in_each(test),
    );
}

/// Two rows between the sign and the price.
#[test]
fn what_can_be_bought_has_room_in_its_hexagon() {
    in_each(|| {
        let ranks = [word!("key.rank", rank = 2), word!("key.rank", rank = 3)];
        let words = [
            word!("key.unit"),
            word!("key.panels"),
            word!("key.drill"),
            word!("key.tower"),
            word!("key.high-tower"),
            word!("key.move-again"),
            &ranks[0],
            &ranks[1],
        ];
        for word in words {
            let (first, second) = text::whole(word, inside(32));
            let wide = text::width(first, false).max(second.map_or(0, |second| text::width(second, false)));
            assert!(wide <= inside(32), "{word}: {wide}");
        }
    });
}
