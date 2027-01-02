//! Reads the words: a wrong line stops the build. Writes the list of all languages, and that of all names,
//! so that code that asks for a word that is not there does not build either.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::{env, fs, process};

#[path = "../kit/src/packed.rs"]
mod packed;
#[path = "src/words/read.rs"]
mod read;

/// What lies in a folder, each with its name and without the ending.
fn inside(folder: &Path) -> Vec<(String, PathBuf)> {
    let entries = fs::read_dir(folder).expect("the words are there");
    let paths = entries.map(|entry| entry.expect("a file can be read").path());
    let name = |path: &Path| path.file_stem().expect("a file has a name").to_string_lossy().into_owned();
    paths.map(|path| (name(&path), path)).collect()
}

fn main() {
    println!("cargo::rerun-if-changed=words");
    let folder = env::current_dir().expect("the build has a folder").join("words");
    let mut files = Vec::new();
    for (name, path) in inside(&folder) {
        if path.is_dir() {
            let stories = inside(&path).into_iter();
            files.extend(stories.map(|(story, path)| (format!("{name}/{story}"), path)));
        } else {
            files.push((name, path));
        }
    }
    let text = |(name, path)| (name, fs::read_to_string(path).expect("words are text"));
    let mut files: Vec<(String, String)> = files.into_iter().map(text).collect();
    files.sort();
    let wrong = |file: &str, (line, why): (usize, String)| -> ! {
        println!("cargo::error=crates/game/words/{file}.txt:{line}: {why}");
        process::exit(1)
    };
    // `en/flint` is English too.
    let language = |file: &str| file.split('/').next().unwrap_or(file).to_owned();
    // All that a language says, in one file without comments. The files as they are, for the proof.
    let mut texts: BTreeMap<String, [String; 2]> = BTreeMap::new();
    for (file, text) in &files {
        let [bare, sources] = texts.entry(language(file)).or_default();
        *bare += &read::bare(text);
        let path = folder.join(format!("{file}.txt"));
        *sources += &format!("({file:?}, include_str!({path:?})), ");
    }
    let read = files.iter().map(|(file, text)| {
        let lines = read::read(text).unwrap_or_else(|why| wrong(file, why));
        (file.as_str(), lines)
    });
    let files: Vec<_> = read.collect();
    let english = || files.iter().filter(|(file, _)| language(file) == "en");
    let mut names: BTreeMap<&str, [BTreeSet<&str>; 2]> = BTreeMap::new();
    for (_, line) in english().flat_map(|(_, lines)| lines) {
        names.entry(line.name).or_default()[0].extend(line.offers());
    }
    let offered = names.iter().map(|(name, [offered, _])| (*name, offered.iter().copied().collect()));
    let offered: Vec<(&str, Vec<&str>)> = offered.collect();
    let offered: Vec<_> = offered.iter().map(|(name, places)| (*name, places.as_slice())).collect();
    // What is wrong with another language is told by `cargo x words`, all of it at once, and by a test.
    for (file, lines) in english() {
        if let Some(why) = read::check("en", lines, &offered).into_iter().next() {
            wrong(file, why);
        }
    }
    // The code has to give all that any language asks for.
    for (_, line) in files.iter().flat_map(|(_, lines)| lines) {
        if let Some([offered, asked]) = names.get_mut(line.name) {
            asked.extend(line.places().filter(|place| offered.contains(place)));
        }
    }
    let list = names.iter().map(|(name, [_, asked])| {
        let asked: Vec<_> = asked.iter().collect();
        format!("    ({name:?}, &{asked:?}),\n")
    });
    // Each language by its own name, in the same order.
    let own = |language: &String| {
        let mut lines = files.iter().filter(|(file, _)| file == language).flat_map(|(_, lines)| lines);
        let line = lines.find(|(_, line)| line.name == "language.name");
        let (_, line) = line.unwrap_or_else(|| wrong(language, (1, "`language.name` is missing".into())));
        format!("    {:?},\n", line.text)
    };
    let own = texts.keys().map(own).collect();
    let out = env::var("OUT_DIR").expect("cargo says where");
    // A page has only English inside. It loads the language it speaks: `pack`.
    let is_web = env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|arch| arch == "wasm32");
    let languages = texts.iter().map(|(language, [bare, _])| {
        packed::keep(
            &format!("{language}.words"),
            if is_web && language != "en" { b"" } else { bare.as_bytes() },
        );
        format!("    ({language:?}, include_bytes!({:?})),\n", format!("{out}/{language}.words"))
    });
    let languages = languages.collect();
    let sources = texts.iter().map(|(language, [_, sources])| format!("    ({language:?}, &[{sources}]),\n"));
    let write = |file: &str, list: String| {
        fs::write(format!("{out}/{file}"), format!("&[\n{list}]")).expect("the list can be written");
    };
    write("names.rs", list.collect());
    write("languages.rs", languages);
    write("sources.rs", sources.collect());
    write("own.rs", own);
}
