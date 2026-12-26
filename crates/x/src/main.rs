//! Commands for working on the game: `cargo x <command>`.

mod png;

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use game::{Game, Input, Screen, scenes};

const HELP: &str = "cargo x check                         all that the checks run: format, lint, tests
cargo x look <scene> [size] [scale]   a picture of a scene in .look; size: phone, tablet, desktop
cargo x look all [size]               every scene
cargo x web                           the web build, in dist
cargo x serve [port]                  the web build in a browser, http://localhost:8080
cargo x scenes                        the names of all scenes";

type Outcome = Result<(), String>;

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let outcome = match words[..] {
        ["check"] => check(),
        ["look", scene, ref rest @ ..] => look(scene, rest),
        ["web"] => web(),
        ["serve", ref rest @ ..] => serve(rest.first().unwrap_or(&"8080")),
        ["scenes"] => {
            println!("{}", scenes().join("\n"));
            Ok(())
        }
        _ => Err(HELP.into()),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn cargo(words: &[&str]) -> Outcome {
    let status = Command::new("cargo").args(words).current_dir(root()).status();
    match status {
        Ok(status) if status.success() => Ok(()),
        Ok(_) => Err(format!("failed: cargo {}", words.join(" "))),
        Err(why) => Err(format!("cargo does not start: {why}")),
    }
}

fn check() -> Outcome {
    cargo(&["fmt", "--all", "--check"])?;
    cargo(&["clippy", "--quiet", "--workspace", "--all-targets", "--", "-D", "warnings"])?;
    cargo(&["test", "--quiet", "--workspace"])
}

/// Screen pixels, and screen pixels for each point of the system.
fn screen(size: &str) -> Result<Screen, String> {
    let (width, height, density) = match size {
        "phone" => (1170, 2532, 3.0),
        "tablet" => (1640, 2360, 2.0),
        "desktop" => (1440, 900, 1.0),
        _ => return Err(format!("no such size: {size}. Known: phone, tablet, desktop")),
    };
    Ok(Screen { width, height, density, covered: [0.0; 4] })
}

fn look(scene: &str, rest: &[&str]) -> Outcome {
    let size = *rest.first().unwrap_or(&"phone");
    let enlarge =
        rest.get(1).map_or(Ok(2), |scale| scale.parse()).map_err(|_| "the scale is a whole number")?;
    let screen = screen(size)?;
    let wanted = if scene == "all" { scenes() } else { vec![scene] };
    let folder = root().join(".look");
    fs::create_dir_all(&folder).map_err(|why| why.to_string())?;
    for scene in wanted {
        let mut game =
            Game::scene(scene).ok_or(format!("no such scene: {scene}. Known: {}", scenes().join(", ")))?;
        game.input(Input::Still(true));
        game.input(Input::Screen(screen));
        game.frame(0.0);
        let file = folder.join(format!("{scene}-{size}.png"));
        fs::write(&file, png::write(game.picture(), enlarge)).map_err(|why| why.to_string())?;
        println!(".look/{scene}-{size}.png");
    }
    Ok(())
}

fn web() -> Outcome {
    cargo(&["build", "--quiet", "--release", "--package", "web", "--target", "wasm32-unknown-unknown"])?;
    let target = std::env::var("CARGO_TARGET_DIR").map_or_else(|_| root().join("target"), PathBuf::from);
    let dist = root().join("dist");
    let copy = |from: PathBuf, name: &str| {
        fs::copy(&from, dist.join(name)).map(drop).map_err(|why| format!("{}: {why}", from.display()))
    };
    fs::create_dir_all(&dist).map_err(|why| why.to_string())?;
    copy(target.join("wasm32-unknown-unknown/release/web.wasm"), "krateron.wasm")?;
    for file in fs::read_dir(root().join("shell/web")).map_err(|why| why.to_string())?.flatten() {
        copy(file.path(), &file.file_name().to_string_lossy())?;
    }
    Ok(())
}

/// Serves `dist` to this machine only.
fn serve(port: &str) -> Outcome {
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
