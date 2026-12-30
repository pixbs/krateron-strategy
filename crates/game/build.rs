//! Reads the words: a wrong line stops the build. Writes the list of all names, so that code that asks for a word
//! that is not there does not build either.

use std::collections::{BTreeMap, BTreeSet};
use std::{env, fs, process};

#[path = "src/words/read.rs"]
mod read;

fn main() {
    println!("cargo::rerun-if-changed=words");
    let folder = env::current_dir().expect("the build has a folder").join("words");
    let entries = fs::read_dir(&folder).expect("the words are there");
    let mut files: Vec<_> = entries.map(|entry| entry.expect("a file can be read").path()).collect();
    // English first: it has all names.
    files.sort_by_key(|file| (!file.ends_with("en.txt"), file.clone()));
    let mut names: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for file in &files {
        let language = file.file_stem().expect("a file has a name").to_string_lossy();
        let text = fs::read_to_string(file).expect("words are text");
        let wrong = |(line, why)| -> ! {
            println!("cargo::error=crates/game/words/{language}.txt:{line}: {why}");
            process::exit(1)
        };
        let lines = read::read(&text).unwrap_or_else(|why| wrong(why));
        if language == "en" {
            names.extend(lines.iter().map(|(_, line)| (line.name.to_owned(), BTreeSet::new())));
        }
        let known: Vec<&str> = names.keys().map(String::as_str).collect();
        read::check(&language, &lines, &known).unwrap_or_else(|why| wrong(why));
        for (_, line) in &lines {
            names.get_mut(line.name).expect("checked").extend(line.places().map(str::to_owned));
        }
    }
    let names: Vec<_> =
        names.iter().map(|(name, places)| (name, places.iter().collect::<Vec<_>>())).collect();
    let list = names.iter().map(|(name, places)| format!("    ({name:?}, &{places:?}),\n"));
    let list = format!("&[\n{}]", list.collect::<String>());
    fs::write(format!("{}/names.rs", env::var("OUT_DIR").expect("cargo says where")), list)
        .expect("the list can be written");
}
