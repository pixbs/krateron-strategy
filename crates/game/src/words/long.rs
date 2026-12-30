//! A made-up language, for looks and tests only: English a third wider, with long words and marks above and below.
//! What has room for it has room for German and Russian.

use kit::text::{BREAK, width};

/// The lines of an English file in it.
pub fn long(file: &str) -> String {
    let line = |line: &str| match line.split_once(": ").filter(|_| !line.starts_with('#')) {
        Some((name, text)) => {
            format!("{name}: {}\n", text.split('|').map(stretched).collect::<Vec<_>>().join("|"))
        }
        None => format!("{line}\n"),
    };
    file.lines().map(line).collect()
}

/// A part of a word that can grow, or what stays as it is, and what is behind it.
struct Part {
    letters: String,
    grows: bool,
    behind: String,
}

fn stretched(text: &str) -> String {
    let mut parts: Vec<Part> = Vec::new();
    let mut joined = false;
    for word in text.split(' ') {
        let letters = word.trim_end_matches(|letter: char| !letter.is_alphabetic());
        let grows = letters.len() > 1 && letters.chars().all(char::is_alphabetic);
        // Two short words are one long one.
        joined = !joined
            && grows
            && parts.last().is_some_and(|last| {
                last.grows && last.behind == " " && last.letters.len() + letters.len() < 13
            });
        if let Some(last) = parts.last_mut().filter(|_| joined) {
            last.behind = BREAK.into();
        }
        let (letters, signs) = word.split_at(if grows { letters.len() } else { word.len() });
        parts.push(Part { letters: letters.into(), grows, behind: format!("{signs} ") });
    }
    for part in parts.iter_mut().filter(|part| part.grows) {
        part.letters = part.letters.chars().map(marked).collect();
    }
    let whole = |parts: &[Part]| {
        let all: String = parts.iter().flat_map(|part| [&*part.letters, &*part.behind]).collect();
        all.trim_end().to_owned()
    };
    let growing: Vec<usize> = (0..parts.len()).filter(|at| parts[*at].grows).collect();
    for (at, letter) in growing.iter().cycle().zip("ênşönğäç".chars().cycle()) {
        if width(&whole(&parts), false) >= width(text, false) * 27 / 20 {
            break;
        }
        parts[*at].letters.push(letter);
    }
    // A long one can break too.
    for part in parts.iter_mut().filter(|part| part.grows && part.letters.chars().count() > 6) {
        let (half, _) = part.letters.char_indices().nth(part.letters.chars().count() / 2).expect("a letter");
        part.letters.insert(half, BREAK);
    }
    whole(&parts)
}

fn marked(letter: char) -> char {
    match letter {
        'a' => 'ä',
        'c' => 'ç',
        'e' => 'ê',
        'g' => 'ğ',
        'o' => 'ö',
        's' => 'ş',
        'u' => 'û',
        'A' => 'Ä',
        'E' => 'Ê',
        'O' => 'Ö',
        'S' => 'Ş',
        'U' => 'Ü',
        other => other,
    }
}
