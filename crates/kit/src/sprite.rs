//! Sprites from their text files, and the other tones of the same drawing.

use std::sync::LazyLock;

use crate::{Picture, Tone};

/// One file of `crates/kit/sprites`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    Letters,
    LettersBig,
    /// What stands on a column besides tiles and units: Whin, the towers, the tops of the skills.
    Figures,
    Signs,
    SignsBig,
    Tiles,
    Title,
    Units,
}

/// In the order of [`Sheet`].
const FILES: [&str; 8] = [
    include_str!("../sprites/letters.txt"),
    include_str!("../sprites/letters-big.txt"),
    include_str!("../sprites/figures.txt"),
    include_str!("../sprites/signs.txt"),
    include_str!("../sprites/signs-big.txt"),
    include_str!("../sprites/tiles.txt"),
    include_str!("../sprites/title.txt"),
    include_str!("../sprites/units.txt"),
];

static SHEETS: LazyLock<[Vec<Sprite>; 8]> =
    LazyLock::new(|| FILES.map(|file| parse(file).expect("the tests read every file")));

impl Sheet {
    /// Its sprites, in the order of the file.
    pub fn sprites(self) -> &'static [Sprite] {
        &SHEETS[self as usize]
    }

    /// None where the file has no sprite of this name.
    pub fn sprite(self, name: &str) -> Option<&'static Sprite> {
        self.sprites().iter().find(|sprite| sprite.name == name)
    }
}

/// The same drawing in other tones: the table in `crates/kit/sprites/README.md`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    #[default]
    Plain,
    Dark,
    Out,
    Off,
    OffOnNight,
    /// On a slim column: its skill is learnt, or cannot be learnt now.
    Learnt,
    Closed,
}

impl Look {
    /// None for the character that is nothing.
    fn tone(self, character: u8, side: u8) -> Option<Tone> {
        use Tone::{Glacier as G, Night as N, Shade as S, Snow as W};
        let column = b"nsgwo".iter().position(|known| *known == character)?;
        let tones = match self {
            Look::Plain => [N, S, G, W, Tone::side(side)],
            Look::Dark => [N, N, N, S, N],
            Look::Out => [S, S, G, W, S],
            Look::Off => [S, S, G, G, S],
            Look::OffOnNight => [N, N, S, S, S],
            Look::Learnt => [N, S, G, Tone::side(side), Tone::side(side)],
            Look::Closed => [N, S, S, G, S],
        };
        Some(tones[column])
    }
}

/// How a sprite is drawn.
#[derive(Clone, Copy, Debug, Default)]
pub struct Paint {
    /// Whose colour `o` is, as in [`Tone::side`].
    pub side: u8,
    pub look: Look,
    /// One tone for all that is there: letters and many signs are ink.
    pub ink: Option<Tone>,
}

#[derive(Debug)]
pub struct Sprite {
    pub name: &'static str,
    pub width: i32,
    pub height: i32,
    rows: Vec<&'static [u8]>,
}

impl Sprite {
    /// The tone of one pixel of the drawing. None where there is nothing, and outside it.
    pub fn tone(&self, x: i32, y: i32, paint: Paint) -> Option<Tone> {
        let row = self.rows.get(usize::try_from(y).ok()?)?;
        let character = *row.get(usize::try_from(x).ok()?)?;
        let tone = paint.look.tone(character, paint.side)?;
        Some(paint.ink.unwrap_or(tone))
    }

    /// With its upper left corner at `x`, `y`. What falls outside the picture is cut off.
    pub fn draw(&self, picture: &mut Picture, x: i32, y: i32, paint: Paint) {
        for row in 0..self.height {
            for column in 0..self.width {
                if let Some(tone) = self.tone(column, row, paint) {
                    picture.set(x + column, y + row, tone);
                }
            }
        }
    }
}

/// The sprites of a file, or what is wrong with it and on which line.
fn parse(file: &'static str) -> Result<Vec<Sprite>, String> {
    let wrong = |at: usize, what: &str| format!("line {}: {what}", at + 1);
    let mut lines = file.lines().enumerate();
    let mut sprites: Vec<Sprite> = Vec::new();
    while let Some((at, head)) = lines.next() {
        let parts: Vec<&str> = head.split(' ').collect();
        let [name, width, height] = parts[..] else {
            return Err(wrong(at, "a head is `name width height`"));
        };
        let (Ok(width), Ok(height)) = (width.parse::<u8>(), height.parse::<u8>()) else {
            return Err(wrong(at, "width and height are numbers"));
        };
        if sprites.iter().any(|sprite| sprite.name == name) {
            return Err(wrong(at, "this name is taken"));
        }
        let mut rows = Vec::new();
        for _ in 0..height {
            let Some((at, row)) = lines.next() else {
                return Err(wrong(at, "rows are missing"));
            };
            if row.len() != usize::from(width) {
                return Err(wrong(at, "the row is not as wide as the head says"));
            }
            if !row.bytes().all(|character| b".nsgwo".contains(&character)) {
                return Err(wrong(at, "the characters are `.nsgwo`"));
            }
            rows.push(row.as_bytes());
        }
        if let Some((at, line)) = lines.next()
            && !line.is_empty()
        {
            return Err(wrong(at, "an empty line ends a sprite"));
        }
        sprites.push(Sprite { name, width: width.into(), height: height.into(), rows });
    }
    Ok(sprites)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_is_whole() {
        for (number, file) in FILES.into_iter().enumerate() {
            let sprites = parse(file).unwrap_or_else(|why| panic!("file {number} of `FILES`, {why}"));
            assert!(!sprites.is_empty(), "file {number} of `FILES` is empty");
        }
    }

    #[test]
    fn a_broken_file_names_its_line() {
        for (file, line) in [
            ("a 2 1\nnn\n\nb 2\nnn\n", "line 4:"),
            ("a 2 2\nnn\nn\n", "line 3:"),
            ("a 2 1\nnx\n", "line 2:"),
            ("a 2 1\nnn\nnn\n", "line 3:"),
            ("a 2 2\nnn\n", "line 1:"),
        ] {
            let why = parse(file).unwrap_err();
            assert!(why.starts_with(line), "{why}");
        }
    }

    #[test]
    fn a_sprite_takes_the_side_and_the_look_and_is_cut_at_the_edges() {
        let sprite = &parse("a 3 2\nnow\n.gs\n").unwrap()[0];
        let drawn = |paint| {
            let mut picture = Picture::new(2, 2, Tone::Glacier);
            sprite.draw(&mut picture, -1, 0, paint);
            picture.tones
        };
        use Tone::{Glacier, Shade, Snow};
        assert_eq!(drawn(Paint { side: 3, ..Paint::default() }), [Tone::Blue, Snow, Glacier, Shade]);
        assert_eq!(drawn(Paint { look: Look::Off, ..Paint::default() }), [Shade, Glacier, Glacier, Shade]);
    }
}
