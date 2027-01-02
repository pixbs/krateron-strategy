//! The songs, made while the game runs: a list of notes goes in, the song comes out. Each different note is made
//! once and laid where the list says. What the songs are and who wrote the lists down: `art/source/music`.

mod chance;
mod instruments;
mod list;
mod mix;
mod room;
mod sound;

pub use mix::Parts;
pub use sound::RATE;

/// The songs by name.
pub const SONGS: [(&str, &[u8]); 7] = [
    ("orbit", include_bytes!("../notes/orbit.notes")),
    ("thaw", include_bytes!("../notes/thaw.notes")),
    ("cloak", include_bytes!("../notes/cloak.notes")),
    ("routine", include_bytes!("../notes/routine.notes")),
    ("hold", include_bytes!("../notes/hold.notes")),
    ("even", include_bytes!("../notes/even.notes")),
    ("welcome", include_bytes!("../notes/welcome.notes")),
];

/// A song: left and right in turn, exactly one round long, so that its last sample leads into its first.
/// None if the list is none.
pub fn song(list: &[u8]) -> Option<Vec<i16>> {
    let parts = Parts::new(list::List::read(list)?);
    let mut song = Vec::with_capacity(parts.samples());
    parts.for_each(|part| song.extend(part));
    Some(song)
}

/// The song of this name. None if there is no such song.
pub fn named(name: &str) -> Option<Vec<i16>> {
    find(name).and_then(song)
}

/// The same in parts, each made when it is asked for.
pub fn parts(name: &str) -> Option<Parts> {
    find(name).and_then(list::List::read).map(Parts::new)
}

fn find(name: &str) -> Option<&'static [u8]> {
    SONGS.iter().find(|(song, _)| *song == name).map(|(_, list)| *list)
}

/// Each different note of a list alone, for `compare.py`. A sound has one side or two.
pub fn alone(list: &[u8]) -> Option<Vec<Vec<Vec<f32>>>> {
    Some(list::List::read(list)?.kinds.iter().map(instruments::play).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_song_is_one_round_that_leads_into_itself() {
        for (name, list) in SONGS {
            let song = song(list).expect(name);
            let seconds = if name == "orbit" { 126 } else { 144 };
            assert_eq!(song.len(), 2 * seconds * RATE, "{name}: as long as its list says");
            assert!(song.iter().all(|sample| sample.unsigned_abs() < 28_000), "{name}: over full strength");
            // From the last sample to the first it goes no further than between any others around them.
            let ring: Vec<i16> = song[song.len() - 2_000..].iter().chain(&song[..2_000]).copied().collect();
            let steps: Vec<u16> = ring.windows(3).map(|near| near[0].abs_diff(near[2])).collect();
            let most = steps.iter().max();
            assert!(steps[1_998..2_000].iter().max() < most, "{name}: jumps where it begins again");
        }
    }
}
