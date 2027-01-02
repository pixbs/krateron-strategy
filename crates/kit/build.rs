//! The characters of a language stand in one file for each file of words, so that two stories never meet in one. Here
//! they become one list, each character once.

use std::collections::BTreeMap;
use std::path::Path;
use std::{env, fs};

fn main() {
    println!("cargo::rerun-if-changed=sprites");
    let out = env::var("OUT_DIR").expect("cargo says where");
    for language in ["ja", "ko", "zh-Hans", "zh-Hant"] {
        let own = Path::new("sprites").join(format!("letters-{language}"));
        let stories = fs::read_dir(&own).expect("the stories have a folder");
        let stories = stories.map(|file| file.expect("a file can be read").path());
        let texts = stories.chain([own.with_extension("txt")]);
        let texts: Vec<_> = texts.map(|file| fs::read_to_string(file).expect("letters are text")).collect();
        let all = texts.iter().flat_map(|text| text.split("\n\n")).map(str::trim);
        let all: BTreeMap<&str, &str> = all.filter_map(|one| Some((one.split(' ').next()?, one))).collect();
        let all: Vec<&str> =
            all.into_iter().filter(|(name, _)| !name.is_empty()).map(|(_, one)| one).collect();
        fs::write(format!("{out}/letters-{language}.txt"), all.join("\n\n") + "\n")
            .expect("it can be written");
    }
}
