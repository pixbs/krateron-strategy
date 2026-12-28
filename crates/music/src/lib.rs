//! The songs, made while the game runs: a list of notes goes in, the song comes out. Each different note is made
//! once and laid where the list says. What the songs are and who wrote the lists down: `art/source/music`.

mod instruments;
mod list;
mod mix;
mod room;
mod sound;

pub use sound::RATE;

/// The songs by name.
pub const SONGS: [(&str, &[u8]); 1] = [("thaw", include_bytes!("../notes/thaw.notes"))];

/// A song: left and right in turn, exactly one round long, so that its last sample leads into its first.
/// None if the list is none.
pub fn song(list: &[u8]) -> Option<Vec<i16>> {
    list::List::read(list).map(|list| mix::play(&list))
}

/// Each different note of a list alone, for `compare.py`. `take`: chance makes many of each.
pub fn alone(list: &[u8], take: u64) -> Option<Vec<Vec<f32>>> {
    Some(list::List::read(list)?.kinds.iter().map(|kind| instruments::play(kind, take)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_song_is_one_round_that_leads_into_itself() {
        for (name, list) in SONGS {
            let song = song(list).expect(name);
            assert_eq!(song.len(), 2 * 144 * RATE, "{name}: as long as its list says");
            assert!(song.iter().all(|sample| sample.unsigned_abs() < 28_000), "{name}: over full strength");
            // From the last sample to the first it goes no further than between any others around them.
            let ring: Vec<i16> = song[song.len() - 2_000..].iter().chain(&song[..2_000]).copied().collect();
            let steps: Vec<u16> = ring.windows(3).map(|near| near[0].abs_diff(near[2])).collect();
            let most = steps.iter().max();
            assert!(steps[1_998..2_000].iter().max() < most, "{name}: jumps where it begins again");
        }
    }
}
