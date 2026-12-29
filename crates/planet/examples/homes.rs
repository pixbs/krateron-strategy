//! One planet in the style of each race, for looking at: `cargo run -p planet --example homes -- <file> <words>`.
//! Words: `near`, `far`, `close`, `ice`, `pearl` and so on, `size=480x400`, `scale=3`, `n=4`, `time=0`, `lat=-30`, `lon=0`, `row=3`.

use std::fs;

use kit::{Picture, text};
use planet::build::world::{Kind, Race};
use planet::{Frame, Home, View};

#[path = "shared/planets.rs"]
mod planets;

use planets::{N, RACES, globe};

/// Race and ground, in the order of `Home::ALL`.
const NAMES: [[&str; 2]; 6] = [
    ["Basalt", "Ice, with thicker spires"],
    ["White shell", "One white skin, one line"],
    ["Saucer monument", "Mushrooms, black water"],
    ["Stealth keep", "Broken crust on hot lava"],
    ["Desert fortress", "Dunes over layered rock"],
    ["Tether", "One storm bends it all"],
];

/// The lightness of each tone from 0 to 100, from night to snow, and the contrast of the ground to its shade.
fn table() {
    let linear = |v: u8| {
        let v = f64::from(v) / 255.;
        if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    let bright = |[r, g, b]: [u8; 3]| 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
    let light = |y: f64| if y > 0.008_856 { 116. * y.cbrt() - 16. } else { 903.3 * y };
    for (name, home) in Home::ALL {
        let style = home.style();
        let tones = [0, 8, 1, 9, 2, 10, 11, 3].map(|i| light(bright(style.palette[i])));
        let of = |tone: planet::Colour| bright(style.palette[tone as usize]);
        let ratio = |a: f64, b: f64| (a.max(b) + 0.05) / (a.min(b) + 0.05);
        let line: String = tones.iter().map(|l| format!("{l:5.0}")).collect();
        println!(
            "{name}:{line}   ground to shade {:.1}, ground to sky {:.1}",
            ratio(of(style.land), of(style.shade)),
            ratio(of(style.land), of(style.sky))
        );
    }
}

/// How heavy the woods look beside those of basalt: how far they stand out over the edge of the planet, in the mean and
/// at most, in units; and the parts of a wood seen from above that are dark, middle and light. For one tile, for a large
/// wood.
fn weight() {
    use planet::build::sphere::{radius, sphere};
    use planet::build::world::Stand;
    let frame = Frame { width: 420, height: 420, above: 0., below: 0., point: 2. };
    for (name, reach) in [("one tile", 0.05), ("a large wood", 0.62)] {
        for ((home, kind), race) in Home::ALL.into_iter().zip(RACES) {
            let tiles = sphere(N);
            let middle = tiles[20].ground.up;
            let wood = |up: [f64; 3]| (0..3).map(|k| up[k] * middle[k]).sum::<f64>() > f64::cos(reach);
            let stand =
                |up| Stand { kind: if wood(up) { Kind::Spires } else { Kind::Sea }, side: 0, unit: None };
            let stands = tiles.iter().map(|t| stand(t.ground.up)).collect();
            let mut globe = planet::Globe::at_home(kind, N, stands, [Race::Basalt, race, race, race]);
            let [lat, lon] = [middle[1].asin().to_degrees(), middle[0].atan2(middle[2]).to_degrees()];
            // over the edge, from eight sides
            let (mut sum, mut most, mut wide) = (0., 0_f64, 0.);
            let sky = kind.style().sky;
            for turn in 0..8 {
                let view = View { lon: lon + 45. * f64::from(turn) + 90., lat: 0., zoom: 0. };
                let empty = {
                    let bare = tiles.iter().map(|_| Stand { kind: Kind::Sea, side: 0, unit: None }).collect();
                    planet::Globe::at_home(kind, N, bare, [Race::Basalt, race, race, race])
                        .paint(view, frame, 0., false, true)
                };
                let full = globe.paint(view, frame, 0., false, true);
                let unit = 2. * radius(N)
                    / empty
                        .tones
                        .chunks(420)
                        .filter(|row| row.iter().any(|t| *t as usize != sky as usize))
                        .count() as f64;
                for x in 0..420 {
                    let up = |p: &Picture| {
                        (0..420).filter(|y| p.tones[y * 420 + x] as usize != sky as usize).count() as f64
                    };
                    let high = (up(&full) - up(&empty)) * unit;
                    if high > 0.5 {
                        (sum, most, wide) = (sum + high, most.max(high), wide + 1.);
                    }
                }
            }
            let above = globe.paint(View { lon, lat, zoom: 0. }, frame, 0., false, true);
            let mut parts = [0.; 3];
            for (y, x) in (180..240).flat_map(|y| (180..240).map(move |x| (y, x))) {
                let place =
                    [0, 8, 1, 9, 2, 10, 11, 3].iter().position(|t| *t == above.tones[y * 420 + x] as usize);
                parts[place.unwrap_or(7) / 3] += 1. / 36.;
            }
            println!(
                "{name:>12} {home:>6}: over the edge {:4.1} at most {most:4.1}   dark {:3.0} middle {:3.0} light {:3.0}",
                sum / f64::max(wide, 1.),
                parts[0],
                parts[1],
                parts[2]
            );
        }
    }
}

/// Milliseconds to build each planet and to paint it, whole and near: the best of five.
fn times(n: usize) {
    let best = |work: &mut dyn FnMut()| {
        let once = |_| {
            let start = std::time::Instant::now();
            work();
            start.elapsed().as_secs_f64() * 1000.
        };
        (0..5).map(once).fold(f64::MAX, f64::min)
    };
    let frame = Frame { width: 260, height: 563, above: 0., below: 0., point: 2. };
    for ((name, home), race) in Home::ALL.into_iter().zip(RACES) {
        let build = best(&mut || drop(globe(n, home, race)));
        let mut globe = globe(n, home, race);
        let mut lon = 0.;
        let mut paint = |zoom| {
            best(&mut || {
                lon += 7.;
                globe.paint(View { lon, lat: -10., zoom }, frame, 0., true, true);
            })
        };
        let (whole, near) = (paint(0.), paint(1.));
        // a drill comes and goes on an empty tile
        let (mut stands, _) = planets::stands(n, race);
        let free = stands.iter().position(|s| s.kind == Kind::Empty && s.side == 0).expect("an empty tile");
        let mut up = false;
        let change = best(&mut || {
            up = !up;
            stands[free].kind = if up { Kind::Drill } else { Kind::Empty };
            globe.show(stands.clone(), Default::default());
        });
        let mut time = 0.;
        let rest = best(&mut || {
            time += 1. / 12.;
            globe.paint(View { lon: 4., lat: -10., zoom: 0. }, frame, time, true, false);
        });
        stages(n, home, race);
        println!(
            "{name:>6} n={n}: build {build:6.1}   whole {whole:5.1}   near {near:5.1}   at rest {rest:5.1}   a new building {change:5.1}"
        );
    }
}

fn stages(n: usize, home: Home, race: Race) {
    use planet::build::{city, homes, land, mesh::Maker, net, panels, spires, world::World};
    let (stands, races) = planets::stands(n, race);
    let time = |name: &str, work: &mut dyn FnMut()| {
        let start = std::time::Instant::now();
        work();
        print!("{name} {:.0}  ", start.elapsed().as_secs_f64() * 1000.);
    };
    let mut world = None;
    time("world", &mut || world = Some(World { home, ..World::of(n, &stands, races) }));
    let mut world = world.expect("built");
    time("net", &mut || net::Net::default().plan(&mut world));
    let mut maker = Maker::default();
    if home != Home::Ice {
        time("water", &mut || drop(homes::water(&world, &mut maker)));
        time("land", &mut || homes::land(&world, &mut maker));
    } else {
        time("land", &mut || land::land(&world, &mut maker));
    }
    time("city", &mut || city::build(&world, &mut maker));
    time("panels", &mut || panels::panels(&world, &mut maker));
    let before = maker.mesh.faces.len();
    time("spires", &mut || spires::spires(&world, &mut maker));
    time("settle", &mut || planet::build::units::settle(&mut world, &maker.mesh));
    let mut per = vec![0; world.tiles.len()];
    maker.mesh.faces[before..].iter().for_each(|f| per[usize::from(f.tile)] += 1);
    print!("most on a tile {}  ", per.iter().max().unwrap());
    println!("faces {} of them wood {}", maker.mesh.faces.len(), maker.mesh.faces.len() - before);
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    if words == ["table"] {
        return table();
    }
    if words == ["weight"] {
        return weight();
    }
    if words.first().is_some_and(|word| word == "times") {
        return times(words.get(1).map_or(N, |n| n.parse().expect("a size")));
    }
    let value =
        |name: &str| words.iter().find_map(|w| w.strip_prefix(name)?.strip_prefix('=').map(str::to_owned));
    let number = |name, usual: f64| value(name).map_or(usual, |v| v.parse().expect("a number"));
    let has = |word: &str| words.iter().any(|w| w == word);
    let (width, height) = value("size").map_or((300, 300), |v| {
        let (w, h) = v.split_once('x').expect("width x height");
        (w.parse().expect("a width"), h.parse().expect("a height"))
    });
    let zoom = number("zoom", if has("far") { 0. } else { 1. });
    let view = View { lon: number("lon", 0.), lat: number("lat", if zoom > 0. { -30. } else { 0. }), zoom };
    let named = Home::ALL.iter().any(|(name, _)| has(name));
    let chosen: Vec<(Home, Race)> = Home::ALL
        .iter()
        .zip(RACES)
        .filter(|((name, _), _)| if named { has(name) } else { *name != "ice" })
        .map(|((_, home), race)| (*home, race))
        .collect();
    let n = number("n", N as f64) as usize;
    let time = number("time", 0.) as f32;
    let frame = Frame { width, height, above: 0., below: 0., point: number("point", 2.) };
    let pictures: Vec<Picture> = std::thread::scope(|scope| {
        let work: Vec<_> = chosen
            .iter()
            .map(|(home, race)| {
                scope.spawn(move || {
                    let mut picture = globe(n, *home, *race).paint(view, frame, time, time > 0., true);
                    let ([race, ground], [ink, quiet]) = (NAMES[*home as usize], picture.ink());
                    let y = 8;
                    text::line(&mut picture, race, 8, y, false, ink);
                    text::line(&mut picture, ground, 8, y + 13, false, quiet);
                    picture
                })
            })
            .collect();
        work.into_iter().map(|w| w.join().expect("a picture")).collect()
    });
    let row = number("row", if chosen.len() > 3 { 3. } else { chosen.len() as f64 }) as usize;
    let scale = number("scale", 2.) as usize;
    fs::write(&words[0], sheet(&pictures, row, scale)).expect("the file can be written");
}

/// Pictures side by side in true colour.
fn sheet(pictures: &[Picture], row: usize, scale: usize) -> Vec<u8> {
    let (w, h) = (pictures[0].width, pictures[0].height);
    let (across, down) = (row.min(pictures.len()), pictures.len().div_ceil(row));
    let (width, height) = (w * across * scale, h * down * scale);
    let mut rows = Vec::with_capacity((width * 3 + 1) * height);
    for y in 0..height {
        rows.push(0);
        for x in 0..width {
            let (px, py) = (x / scale, y / scale);
            let at = py / h * row + px / w;
            let rgb =
                pictures.get(at).map_or([12, 10, 30], |p| p.palette[p.tones[py % h * w + px % w] as usize]);
            rows.extend(rgb);
        }
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let head = [&(width as u32).to_be_bytes()[..], &(height as u32).to_be_bytes(), &[8, 2, 0, 0, 0]].concat();
    chunk(&mut out, b"IHDR", &head);
    chunk(&mut out, b"IDAT", &stored(&rows));
    chunk(&mut out, b"IEND", &[]);
    out
}
fn chunk(out: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend(name);
    out.extend(data);
    let sum = crc(&out[start..]);
    out.extend(sum.to_be_bytes());
}

/// The zlib form without compression: blocks of at most 65,535 bytes as they are.
fn stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let mut blocks = data.chunks(0xffff).peekable();
    while let Some(block) = blocks.next() {
        out.push(u8::from(blocks.peek().is_none()));
        out.extend((block.len() as u16).to_le_bytes());
        out.extend((!(block.len() as u16)).to_le_bytes());
        out.extend(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for byte in data {
        a = (a + u32::from(*byte)) % 65521;
        b = (b + a) % 65521;
    }
    out.extend((b << 16 | a).to_be_bytes());
    out
}

fn crc(data: &[u8]) -> u32 {
    !data.iter().fold(!0, |sum: u32, byte| {
        (0..8).fold(
            sum ^ u32::from(*byte),
            |sum, _| if sum & 1 == 1 { sum >> 1 ^ 0xedb8_8320 } else { sum >> 1 },
        )
    })
}
