//! Reads a file of words. The build reads it too, `build.rs`, so that a wrong line never gets into the game.

/// `name place=value: text`. The line holds where each place has this value.
pub struct Line<'a> {
    pub name: &'a str,
    pub cases: Vec<(&'a str, &'a str)>,
    pub text: &'a str,
    /// The comment above it.
    pub note: &'a str,
}

/// All `{places}` of a text.
fn places(text: &str) -> impl Iterator<Item = &str> {
    text.split('{').skip(1).filter_map(|part| Some(part.split_once('}')?.0))
}

impl<'a> Line<'a> {
    /// The places its text and its cases name.
    pub fn places(&self) -> impl Iterator<Item = &'a str> {
        places(self.text).chain(self.cases.iter().map(|(place, _)| *place))
    }

    /// Those too that only the comment above names: any language may use them.
    #[allow(dead_code, reason = "the build asks")]
    pub fn offers(&self) -> impl Iterator<Item = &'a str> {
        self.places().chain(places(self.note))
    }

    /// `Room: 62 pixels, 2 rows` in the comment above: how wide a row may be in small letters, and how many there are.
    #[allow(dead_code, reason = "the proof asks")]
    pub fn room(&self) -> Option<(i32, usize)> {
        let mut words = self.note.split_once("Room: ")?.1.split(' ');
        let room = words.next()?.parse().ok()?;
        let rows = words.next().filter(|word| *word == "pixels,").and_then(|_| words.next()?.parse().ok());
        Some((room, rows.unwrap_or(1)))
    }

    /// The text with something in its places. What the game puts there is not known here: as much as two figures.
    #[allow(dead_code, reason = "the proof asks")]
    pub fn filled(text: &str) -> String {
        let parts = text.split(['{', '}']).enumerate();
        parts.map(|(i, part)| if i % 2 == 0 { part } else { "00" }).collect()
    }

    /// A key writes it below its hexagon or in it: its words stay whole, and a second row starts only between two.
    #[allow(dead_code, reason = "the proof asks")]
    pub fn is_on_key(name: &str) -> bool {
        name.starts_with("key.")
            || name.starts_with("skill.")
            || name.starts_with("seat.")
            || ["store.units", "store.buildings", "store.planet"].contains(&name)
    }

    /// Somebody says it: `planet.47.start.1.hood`.
    #[allow(dead_code, reason = "the proof asks")]
    pub fn is_said(&self) -> bool {
        matches!(self.name.split('.').collect::<Vec<_>>()[..], ["galaxy" | "planet", _, _, _, _])
    }

    fn new(line: &'a str, note: &'a str) -> Result<Self, String> {
        let (head, text) = line.split_once(": ").ok_or("no colon and blank after the name")?;
        let mut head = head.split(' ');
        let name = head.next().unwrap_or_default();
        let plain = |word: &str, more: &str| {
            let fits = |letter: char| {
                letter.is_ascii_lowercase() || letter.is_ascii_digit() || more.contains(letter)
            };
            !word.is_empty() && word.chars().all(fits)
        };
        if !plain(name, ".-") {
            return Err(format!("`{name}` is no name: small letters, figures, `.` and `-`"));
        }
        let case = |part: &'a str| {
            let case = part.split_once('=').filter(|(place, value)| plain(place, "_") && plain(value, "-"));
            case.ok_or(format!("`{part}` is no case: `units=one`"))
        };
        let line = Self { name, cases: head.map(case).collect::<Result<_, _>>()?, text, note };
        if text.trim() != text || text.is_empty() {
            return Err("no text, or a blank before or after it".into());
        }
        if text.matches('{').count() != line.places().count() - line.cases.len()
            || text.matches('}').count() != text.matches('{').count()
            || line.places().any(|place| !plain(place, "_"))
        {
            return Err("a place is `{name}`, in small letters".into());
        }
        Ok(line)
    }
}

/// All lines, or what is wrong with one and its number. `#` starts a comment.
pub fn read(file: &str) -> Result<Vec<(usize, Line<'_>)>, (usize, String)> {
    let mut lines: Vec<(usize, Line)> = Vec::new();
    // Where the last comment stands, and where the line that is read begins.
    let (mut note, mut from) = (0..0, 0);
    for (number, whole) in (1..).zip(file.split_inclusive('\n')) {
        let line = whole.trim_end_matches(['\n', '\r']);
        if line.starts_with('#') {
            note = if note.end == from { note.start } else { from }..from + whole.len();
        } else if !line.is_empty() {
            lines.push((number, Line::new(line, &file[note.clone()]).map_err(|why| (number, why))?));
        }
        from += whole.len();
    }
    Ok(lines)
}

/// A file without its comments and free lines: all that a game needs.
#[allow(dead_code, reason = "the build asks")]
pub fn bare(file: &str) -> String {
    let says = |line: &&str| !line.is_empty() && !line.starts_with('#');
    file.lines().filter(says).flat_map(|line| [line, "\n"]).collect()
}

/// The form of a counted word: `one`, `few`, or nothing for all the rest.
/// Whole numbers by <https://raw.githubusercontent.com/unicode-org/cldr/main/common/supplemental/plurals.xml>.
pub fn form(language: &str, number: u64) -> &'static str {
    let (last, teen) = (number % 10, (11..=14).contains(&(number % 100)));
    let (one, few) = match language {
        "id" | "ja" | "ko" | "zh-Hans" | "zh-Hant" => (false, false),
        "fr" | "pt" => (number < 2, false),
        "pl" => (number == 1, (2..=4).contains(&last) && !teen),
        "ru" | "uk" => (last == 1 && !teen, (2..=4).contains(&last) && !teen),
        _ => (number == 1, false),
    };
    if one {
        "one"
    } else if few {
        "few"
    } else {
        ""
    }
}

/// What only the whole file shows: each mistake with the number of its line. `names`: those of the English files, with
/// the places each of them offers.
pub fn check(language: &str, lines: &[(usize, Line)], names: &[(&str, &[&str])]) -> Vec<(usize, String)> {
    let forms: Vec<&str> =
        ["one", "few"].into_iter().filter(|form| (0..9).any(|n| self::form(language, n) == *form)).collect();
    // The case of a word that is put into a place is the last part of its name.
    let known = |value: &str| {
        value.parse::<u32>().is_ok()
            || forms.contains(&value)
            || names.iter().any(|(name, _)| name.rsplit_once('.').is_some_and(|(_, last)| last == value))
    };
    let mut all = Vec::new();
    for (at, (number, line)) in lines.iter().enumerate() {
        let mut wrong = |why: String| all.push((*number, why));
        let alike = || lines.iter().map(|(_, other)| other).filter(|other| other.name == line.name);
        let Some((_, offered)) = names.iter().find(|(name, _)| *name == line.name) else {
            wrong(format!("`{}` is left over, English has no such name", line.name));
            continue;
        };
        if lines[..at].iter().any(|(_, other)| other.name == line.name && other.cases == line.cases) {
            wrong(format!("`{}` is there twice", line.name));
        }
        if !alike().any(|other| other.cases.is_empty()) {
            wrong(format!("`{}` needs a line without a case, for all the rest", line.name));
        }
        for place in line.places().filter(|place| !offered.contains(place)) {
            wrong(format!("`{}` has no place `{{{place}}}`", line.name));
        }
        for (place, value) in &line.cases {
            if !known(value) {
                wrong(format!("`{place}={value}`: a number, {}, or the end of a name", forms.join(", ")));
            }
            for form in forms.iter().filter(|_| forms.contains(value)) {
                if !alike().any(|other| other.cases.contains(&(place, form))) {
                    wrong(format!("`{}` has no line for `{place}={form}`", line.name));
                }
            }
        }
    }
    all
}
