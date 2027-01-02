//! The web build, and a small server to look at it.

use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;

use game::{Game, Input, Screen};

use crate::{Outcome, cargo, png, root};

/// Into `dist`: what ci.yml and release.yml put online.
pub fn build() -> Outcome {
    cargo(&["build", "--quiet", "--release", "--package", "web", "--target", "wasm32-unknown-unknown"])?;
    let target = std::env::var("CARGO_TARGET_DIR").map_or_else(|_| root().join("target"), PathBuf::from);
    let dist = root().join("dist");
    let copy = |from: PathBuf, name: &str| {
        fs::copy(&from, dist.join(name)).map(drop).map_err(|why| format!("{}: {why}", from.display()))
    };
    for folder in ["sounds", "words"] {
        fs::create_dir_all(dist.join(folder)).map_err(|why| why.to_string())?;
    }
    // English is inside.
    for language in game::languages().filter(|language| *language != "en") {
        let file = dist.join(format!("words/{language}.txt"));
        fs::write(file, game::pack(language)).map_err(|why| why.to_string())?;
    }
    copy(target.join("wasm32-unknown-unknown/release/web.wasm"), "krateron.wasm")?;
    fs::create_dir_all(root().join(".look")).map_err(|why| why.to_string())?;
    fs::copy(dist.join("krateron.wasm"), root().join(".look/coral.wasm")).map_err(|why| why.to_string())?;
    for (from, to) in [("shell/web", ""), ("shell/sounds", "sounds/")] {
        for file in fs::read_dir(root().join(from)).map_err(|why| why.to_string())?.flatten() {
            copy(file.path(), &format!("{to}{}", file.file_name().to_string_lossy()))?;
        }
    }
    copy(root().join("shell/android/src/main/res/drawable-xxxhdpi/icon.png"), "icon.png")?;
    copy(root().join("LICENSE-LETTERS"), "letters-licence.txt")?;
    fs::write(dist.join("share.png"), share()?).map_err(|why| why.to_string())?;
    fs::write(dist.join("version.txt"), version()?).map_err(|why| why.to_string())?;
    // A preview, all that GitHub builds without a tag, has no service worker, so that nobody looks at an old build.
    let preview = std::env::var("GITHUB_REF_TYPE").is_ok_and(|built| built != "tag");
    let worker = dist.join("sw.js");
    let done = if preview { fs::remove_file(worker) } else { stamp(&dist, &worker) };
    done.map_err(|why| format!("sw.js: {why}"))
}

/// The version and the commit that was built.
fn version() -> Result<String, String> {
    let commit = Command::new("git").args(["rev-parse", "HEAD"]).current_dir(root()).output();
    let commit = commit.ok().filter(|commit| commit.status.success()).ok_or("git names no commit")?;
    Ok(format!("{} {}", env!("CARGO_PKG_VERSION"), String::from_utf8_lossy(&commit.stdout)))
}

/// The picture for sharing the address: the first start, for it has no keys.
fn share() -> Result<Vec<u8>, String> {
    let screen = Screen { width: 1200, height: 630, density: 1.0, covered: [0.0; 4] };
    let mut game = Game::new(None);
    game.input(Input::Still(true));
    game.input(Input::Screen(screen));
    game.frame(0.0);
    Ok(png::write(game.picture(), screen.scale() as usize))
}

/// Tells the service worker what to keep, and under which version: a sum over all of it.
fn stamp(dist: &Path, worker: &Path) -> std::io::Result<()> {
    let mut names = Vec::new();
    list(dist, "", &mut names)?;
    // The game never asks for these, and a new commit alone is no new game.
    names.retain(|name| {
        !["sw.js", "share.png", "version.txt", "letters-licence.txt"].contains(&name.as_str())
    });
    names.sort();
    let mut sum = DefaultHasher::new();
    let script = fs::read_to_string(worker)?;
    script.hash(&mut sum);
    for name in &names {
        (name, fs::read(dist.join(name))?).hash(&mut sum);
    }
    // Asked for as the folder: hosts send `index.html` on to it, and a start may not be sent on.
    // Of the languages it keeps only those that were spoken.
    let files: Vec<&str> = names
        .iter()
        .filter(|name| !name.starts_with("words/"))
        .map(|name| if name == "index.html" { "./" } else { name.as_str() })
        .collect();
    let script = script
        .replace("const VERSION = ''", &format!("const VERSION = '{:016x}'", sum.finish()))
        .replace("const FILES = []", &format!("const FILES = {files:?}"));
    fs::write(worker, script)
}

/// All files below `folder`, as addresses.
fn list(folder: &Path, under: &str, names: &mut Vec<String>) -> std::io::Result<()> {
    for file in fs::read_dir(folder)? {
        let file = file?;
        let name = format!("{under}{}", file.file_name().to_string_lossy());
        if file.file_type()?.is_dir() {
            list(&file.path(), &format!("{name}/"), names)?;
        } else if !file.file_name().to_string_lossy().starts_with('.') {
            names.push(name);
        }
    }
    Ok(())
}

/// Serves `dist` to this machine only.
pub fn serve(port: &str) -> Outcome {
    let listener = TcpListener::bind(format!("127.0.0.1:{port}")).map_err(|why| why.to_string())?;
    println!("http://localhost:{port}");
    for stream in listener.incoming().flatten() {
        // A browser that hangs up early is no reason to stop.
        let _ = answer(stream);
    }
    Ok(())
}

fn answer(mut stream: TcpStream) -> std::io::Result<()> {
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line)?;
    let path = line.split([' ', '?']).nth(1).unwrap_or("/").trim_start_matches('/');
    let name = if path.is_empty() { "index.html" } else { path };
    let kind = match name.rsplit('.').next() {
        Some("html") => "text/html",
        Some("js") => "text/javascript",
        Some("wasm") => "application/wasm",
        Some("webmanifest") => "application/manifest+json",
        Some("png") => "image/png",
        Some("txt") => "text/plain",
        _ => "application/octet-stream",
    };
    let file = if name.contains("..") { None } else { fs::read(root().join("dist").join(name)).ok() };
    let (status, body) = file.map_or(("404 Not Found", Vec::new()), |file| ("200 OK", file));
    let length = body.len();
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {length}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n"
    )?;
    stream.write_all(&body)
}
