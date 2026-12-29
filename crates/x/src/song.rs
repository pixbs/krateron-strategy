//! The music as the game makes it, as files: for `art/source/music/compare.py`, and for whoever wants to hear it.

use std::fs;
use std::time::Instant;

use crate::{Outcome, root};

/// A song of the game, or a list in a file. `alone`: each different note by itself.
pub fn run(name: &str, rest: &[&str]) -> Outcome {
    let known = music::SONGS.iter().find(|(song, _)| *song == name);
    let list = known.map_or_else(|| fs::read(name), |(_, list)| Ok(list.to_vec())).map_err(|_| {
        format!("no such song: {name}. There are: {}", music::SONGS.map(|(song, _)| song).join(", "))
    })?;
    let stem = name.rsplit(['/', '\\']).next().unwrap_or(name).trim_end_matches(".notes");
    let folder = root().join(".look");
    fs::create_dir_all(&folder).map_err(|why| why.to_string())?;
    let no_list = || format!("not a list of notes: {name}");
    if let ["alone"] = rest {
        let mut file = Vec::new();
        for sound in music::alone(&list).ok_or_else(no_list)? {
            // How many sides, how long, and one side after the other.
            file.extend([sound.len() as u32, sound[0].len() as u32].iter().flat_map(|x| x.to_le_bytes()));
            file.extend(sound.iter().flatten().flat_map(|sample| sample.to_le_bytes()));
        }
        return fs::write(folder.join(format!("{stem}.alone")), file).map_err(|why| why.to_string());
    }
    let start = Instant::now();
    let song = music::song(&list).ok_or_else(no_list)?;
    let time = start.elapsed();
    fs::write(folder.join(format!("{stem}.wav")), wav(&song)).map_err(|why| why.to_string())?;
    println!(
        ".look/{stem}.wav: {:.1} s of music, made in {} ms",
        song.len() as f32 / 2.0 / music::RATE as f32,
        time.as_millis()
    );
    Ok(())
}

/// Stereo, 16 bit.
fn wav(samples: &[i16]) -> Vec<u8> {
    let (bytes, rate) = (samples.len() as u32 * 2, music::RATE as u32);
    let mut file = Vec::with_capacity(44 + samples.len() * 2);
    file.extend(b"RIFF");
    file.extend((36 + bytes).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16u32.to_le_bytes());
    file.extend([1u16, 2].iter().flat_map(|x| x.to_le_bytes()));
    file.extend([rate, rate * 4].iter().flat_map(|x| x.to_le_bytes()));
    file.extend([4u16, 16].iter().flat_map(|x| x.to_le_bytes()));
    file.extend(b"data");
    file.extend(bytes.to_le_bytes());
    file.extend(samples.iter().flat_map(|sample| sample.to_le_bytes()));
    file
}
