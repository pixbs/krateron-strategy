//! Packs the shapes, each file without its comments.

use std::fs;

#[path = "../kit/src/packed.rs"]
mod packed;

fn main() {
    println!("cargo::rerun-if-changed=shapes");
    for file in fs::read_dir("shapes").expect("the shapes are there") {
        let path = file.expect("a file can be read").path();
        let text = fs::read_to_string(&path).expect("shapes are text");
        let says = text.lines().filter(|line| !line.starts_with('#'));
        let bare: String = says.flat_map(|line| [line, "\n"]).collect();
        let name = path.file_name().expect("a file has a name").to_string_lossy();
        packed::keep(&name, bare.as_bytes());
    }
}
