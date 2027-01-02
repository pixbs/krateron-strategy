//! Milliseconds for each step of a picture: here, and in the browser build under Node.

use std::path::PathBuf;
use std::process::Command;

use crate::{Outcome, cargo, root};

/// The other side of `crates/planet/examples/times.rs`.
const NODE: &str = "
const { readFileSync } = require('fs')
let memory
const node = {
  now: () => performance.now(),
  print: (at, length) => console.log(new TextDecoder().decode(new Uint8Array(memory.buffer, at, length))),
}
WebAssembly.instantiate(readFileSync(process.argv[1]), { node }).then(({ instance }) => {
  memory = instance.exports.memory
  instance.exports.main(0, 0)
})";

pub fn run() -> Outcome {
    let build = ["--quiet", "--release", "--package", "planet", "--example", "times"];
    println!("native");
    cargo(&[&["run"], &build[..]].concat())?;
    println!("browser build");
    cargo(&[&["build", "--target", "wasm32-unknown-unknown"], &build[..]].concat())?;
    let target = std::env::var("CARGO_TARGET_DIR").map_or_else(|_| root().join("target"), PathBuf::from);
    let built = target.join("wasm32-unknown-unknown/release/examples/times.wasm");
    // At first a browser runs code that is built in haste, half as fast. After a moment it has better code: that counts.
    match Command::new("node").args(["--no-liftoff", "-e", NODE]).arg(built).status() {
        Ok(status) if status.success() => Ok(()),
        Ok(_) => Err("failed: node".into()),
        Err(why) => Err(format!("node does not start: {why}")),
    }
}
