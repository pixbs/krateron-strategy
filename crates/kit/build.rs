//! The characters of a language stand in one file for each file of words, so that two stories never meet in one. Here
//! they become one list, each character once. The poses of the figures are packed here too.

use std::collections::BTreeMap;
use std::path::Path;
use std::{env, fs};

#[path = "src/packed.rs"]
mod packed;

include!("src/names.rs");

/// `ring.bin` becomes `ring.poses`, `middle/ring.bin` becomes `middle-ring.poses`.
fn poses(folder: &Path, before: &str) {
    for file in fs::read_dir(folder).expect("the figures have a folder") {
        let path = file.expect("a file can be read").path();
        let name = path.file_stem().expect("a file has a name").to_string_lossy();
        if path.is_dir() {
            poses(&path, &format!("{name}-"));
        } else {
            packed::keep(&format!("{before}{name}.poses"), &fs::read(&path).expect("a file can be read"));
        }
    }
}

fn main() {
    println!("cargo::rerun-if-changed=sprites");
    println!("cargo::rerun-if-changed=src/names.rs");
    poses(Path::new("sprites/characters"), "");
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
        let those = |has: &dyn Fn(&str) -> bool| {
            let those = all.iter().filter(|(one, _)| !one.is_empty() && has(one)).map(|(_, one)| *one);
            those.collect::<Vec<_>>().join("\n\n") + "\n"
        };
        fs::write(format!("{out}/name-{language}.txt"), those(&|one| name.contains(one)))
            .expect("it can be written");
        let all = if is_web { String::new() } else { those(&|_| true) };
        packed::keep(&format!("{language}.letters"), all.as_bytes());
    }
}
