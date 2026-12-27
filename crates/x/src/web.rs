//! The web build, and a small server to look at it.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;

use crate::{Outcome, cargo, root};

/// Into `dist`: what ci.yml puts online.
pub fn build() -> Outcome {
    cargo(&["build", "--quiet", "--release", "--package", "web", "--target", "wasm32-unknown-unknown"])?;
    let target = std::env::var("CARGO_TARGET_DIR").map_or_else(|_| root().join("target"), PathBuf::from);
    let dist = root().join("dist");
    let copy = |from: PathBuf, name: &str| {
        fs::copy(&from, dist.join(name)).map(drop).map_err(|why| format!("{}: {why}", from.display()))
    };
    fs::create_dir_all(dist.join("sounds")).map_err(|why| why.to_string())?;
    copy(target.join("wasm32-unknown-unknown/release/web.wasm"), "krateron.wasm")?;
    for (from, to) in [("shell/web", ""), ("shell/sounds", "sounds/")] {
        for file in fs::read_dir(root().join(from)).map_err(|why| why.to_string())?.flatten() {
            copy(file.path(), &format!("{to}{}", file.file_name().to_string_lossy()))?;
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
