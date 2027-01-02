//! Never to merge: the times of 1.5.0 and of now, in turn on one machine.

use std::path::Path;
use std::process::Command;

#[test]
fn beside() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for round in 0..3 {
        for (name, folder) in [("1.5.0", "old150"), ("now", ".")] {
            println!("##### {name}, round {round}");
            let out = Command::new("cargo")
                .args(["run", "--quiet", "--release", "-p", "x", "--", "times"])
                .env("CARGO_TARGET_DIR", root.join("target").join(name))
                .current_dir(root.join(folder))
                .output()
                .unwrap();
            println!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        }
    }
}
