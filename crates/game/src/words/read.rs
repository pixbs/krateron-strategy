//! Reads a file of words. The build reads it too, `build.rs`, so that a wrong line never gets into the game.

/// `name place=value: text`. The line holds where each place has this value.
pub struct Line<'a> {
    pub name: &'a str,
    pub cases: Vec<(&'a str, &'a str)>,
    pub text: &'a str,
}

impl<'a> Line<'a> {
    /// The places its text and its cases name.
    pub fn places(&self) -> impl Iterator<Item = &'a str> {
        let text = self.text.split('{').skip(1).filter_map(|part| Some(part.split_once('}')?.0));
        text.chain(self.cases.iter().map(|(place, _)| *place))
    }

    fn new(line: &'a str) -> Result<Self, String> {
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
        let line = Self { name, cases: head.map(case).collect::<Result<_, _>>()?, text };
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
    for (number, line) in (1..).zip(file.lines()) {
        if !line.is_empty() && !line.starts_with('#') {
            lines.push((number, Line::new(line).map_err(|why| (number, why))?));
        }
    }
    Ok(lines)
}

/// The form of a counted word: `one`, `few`, or nothing for all the rest.
/// Whole numbers by <https://raw.githubusercontent.com/unicode-org/cldr/main/common/supplemental/plurals.xml>.
pub fn form(language: &str, number: u64) -> &'static str {
    let (last, teen) = (number % 10, (11..=14).contains(&(number % 100)));
    let (one, few) = match language {
        "id" | "ja" | "ko" => (false, false),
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

/// What only the whole file shows. `names`: those of the English one.
#[allow(dead_code, reason = "the build asks")]
pub fn check(language: &str, lines: &[(usize, Line)], names: &[&str]) -> Result<(), (usize, String)> {
    let forms: Vec<&str> =
        ["one", "few"].into_iter().filter(|form| (0..9).any(|n| self::form(language, n) == *form)).collect();
    // The case of a word that is put into a place is the last part of its name.
    let known = |value: &str| {
        value.parse::<u32>().is_ok()
            || forms.contains(&value)
            || names.iter().any(|name| name.rsplit_once('.').is_some_and(|(_, last)| last == value))
    };
    for (at, (number, line)) in lines.iter().enumerate() {
        let wrong = |why: String| Err((*number, why));
        let alike = || lines.iter().map(|(_, other)| other).filter(|other| other.name == line.name);
        if !names.contains(&line.name) {
            return wrong(format!("the English file has no `{}`", line.name));
        }
        if lines[..at].iter().any(|(_, other)| other.name == line.name && other.cases == line.cases) {
            return wrong(format!("`{}` is there twice", line.name));
        }
        if !alike().any(|other| other.cases.is_empty()) {
            return wrong(format!("`{}` needs a line without a case, for all the rest", line.name));
        }
        for (place, value) in &line.cases {
            if !known(value) {
                return wrong(format!(
                    "`{place}={value}`: a number, {}, or the end of a name",
                    forms.join(", ")
                ));
            }
            for form in forms.iter().filter(|_| forms.contains(value)) {
                if !alike().any(|other| other.cases.contains(&(place, form))) {
                    return wrong(format!("`{}` has no line for `{place}={form}`", line.name));
                }
            }
        }
    }
    Ok(())
}
