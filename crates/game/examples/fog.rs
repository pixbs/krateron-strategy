//! Starts many matches in fog and plays ten ends of a turn in each: none may hang.
use std::time::Instant;

use game::{Game, Input, Key, Screen};

fn main() {
    let mut worst = (0.0, 0);
    let part: u32 = std::env::args().nth(1).and_then(|part| part.parse().ok()).unwrap_or(0);
    for planet in part * 4..part * 4 + 4 {
        for first in [4_120_000, 5_220_000] {
            let number = first + planet * 157;
            let mut game = Game::fog(number, [planet % 3, 2, planet % 3]).expect("a planet");
            game.input(Input::Screen(Screen { width: 390, height: 800, density: 1.0, covered: [0.0; 4] }));
            for _ in 0..3 {
                game.input(Input::Key(Key::End));
                for _ in 0..40 {
                    let start = Instant::now();
                    game.frame(0.1);
                    let spent = start.elapsed().as_secs_f64();
                    if spent > worst.0 {
                        worst = (spent, number);
                    }
                }
            }
        }
    }
    println!("longest frame {:.0} ms on {}", worst.0 * 1000.0, worst.1);
}
