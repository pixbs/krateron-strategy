//! The characters of a language stand in one file for each file of words, so that two stories never meet in one. Here
//! they become one list, each character once.

use std::collections::BTreeMap;
use std::path::Path;
use std::{env, fs};

include!("src/names.rs");

fn main() {
    println!("cargo::rerun-if-changed=sprites");
    println!("cargo::rerun-if-changed=src/names.rs");
    // A page brings the characters with the words of its language.
    let is_web = env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|arch| arch == "wasm32");
    let out = env::var("OUT_DIR").expect("cargo says where");
    for (language, name) in NAMES {
        let own = Path::new("sprites").join(format!("letters-{language}"));
        let stories = fs::read_dir(&own).expect("the stories have a folder");
        let stories = stories.map(|file| file.expect("a file can be read").path());
        let texts = stories.chain([own.with_extension("txt")]);
        let texts: Vec<_> = texts.map(|file| fs::read_to_string(file).expect("letters are text")).collect();
        let all = texts.iter().flat_map(|text| text.split("\n\n")).map(str::trim);
        let all: BTreeMap<&str, &str> = all.filter_map(|one| Some((one.split(' ').next()?, one))).collect();
        let all: Vec<&str> = all
            .into_iter()
            .filter(|(one, _)| !one.is_empty() && (!is_web || name.contains(one)))
            .map(|(_, one)| one)
            .collect();
        fs::write(format!("{out}/letters-{language}.txt"), all.join("\n\n") + "\n")
            .expect("it can be written");
    }
}
