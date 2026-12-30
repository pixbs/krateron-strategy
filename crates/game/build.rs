//! Reads the words: a wrong line stops the build. Writes the list of all languages, and that of all names,
//! so that code that asks for a word that is not there does not build either.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::{env, fs, process};

#[path = "src/words/read.rs"]
mod read;

fn main() {
    println!("cargo::rerun-if-changed=words");
    let folder = env::current_dir().expect("the build has a folder").join("words");
    let entries = fs::read_dir(&folder).expect("the words are there");
    let file = |path: PathBuf| {
        let name = path.file_stem().expect("a file has a name").to_string_lossy().into_owned();
        (name, fs::read_to_string(path).expect("words are text"))
    };
    let mut files: Vec<_> = entries.map(|entry| file(entry.expect("a file can be read").path())).collect();
    files.sort();
    let wrong = |file: &str, (line, why): (usize, String)| -> ! {
        println!("cargo::error=crates/game/words/{file}.txt:{line}: {why}");
        process::exit(1)
    };
    // `en-story` is English too.
    let language = |file: &str| file[..2].to_owned();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for (file, _) in &files {
        let path = folder.join(format!("{file}.txt"));
        *texts.entry(language(file)).or_default() += &format!("include_str!({path:?}), ");
    }
    let read = files.iter().map(|(file, text)| {
        let lines = read::read(text).unwrap_or_else(|why| wrong(file, why));
        (file.as_str(), lines)
    });
    let files: Vec<_> = read.collect();
    let english = files.iter().filter(|(file, _)| language(file) == "en");
    let mut names: BTreeMap<String, BTreeSet<String>> = english
        .flat_map(|(_, lines)| lines)
        .map(|(_, line)| (line.name.to_owned(), BTreeSet::new()))
        .collect();
    let known: Vec<String> = names.keys().cloned().collect();
    let known: Vec<&str> = known.iter().map(String::as_str).collect();
    for (file, lines) in &files {
        read::check(&language(file), lines, &known).unwrap_or_else(|why| wrong(file, why));
        for (_, line) in lines {
            names.get_mut(line.name).expect("checked").extend(line.places().map(str::to_owned));
        }
    }
    let names: Vec<_> =
        names.iter().map(|(name, places)| (name, places.iter().collect::<Vec<_>>())).collect();
    let list = names.iter().map(|(name, places)| format!("    ({name:?}, &{places:?}),\n"));
    let texts = texts.iter().map(|(language, texts)| format!("    ({language:?}, &[{texts}]),\n"));
    let out = env::var("OUT_DIR").expect("cargo says where");
    let write = |file: &str, list: String| {
        fs::write(format!("{out}/{file}"), format!("&[\n{list}]")).expect("the list can be written");
    };
    write("names.rs", list.collect());
    write("languages.rs", texts.collect());
}
