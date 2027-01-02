//! Large files lie packed in the apps. The build scripts pack them, `keep`, and whoever needs one unpacks it. It is done
//! as gzip does it, in a form of its own: what was there before is named by how long it is and how far back it stands,
//! and what comes often has the shortest code. In a page nothing is packed: Brotli packs all of it on the way.

use std::borrow::Cow;
use std::{env, fs};

/// The most bits of a code.
const MOST: u8 = 12;
/// Less is never named, and nothing longer is at once.
const SHORTEST: usize = 3;
const LONGEST: usize = 1 << 10;
/// How many symbols there are: the bytes and behind them the slots of a length, then the slots of a way back.
const BYTES: usize = 256;
const SYMBOLS: [usize; 2] = [BYTES + 20, 40];
/// Bits for the size of a file.
const SIZE: u8 = 20;
/// So many places that begin alike are looked at.
const TRIES: usize = 100;

/// Build scripts: a file for the game, where [`open`] and [`text`] find it with `include_bytes!`.
#[allow(dead_code, reason = "the builds ask")]
pub fn keep(name: &str, file: &[u8]) {
    let is_web = env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|arch| arch == "wasm32");
    let out = env::var("OUT_DIR").expect("cargo says where");
    let file = if is_web { Cow::Borrowed(file) } else { Cow::Owned(pack(file)) };
    fs::write(format!("{out}/{name}"), file).expect("it can be written");
}

/// A file that [`keep`] has written.
#[allow(dead_code, reason = "the game asks")]
pub fn open(file: &'static [u8]) -> Cow<'static, [u8]> {
    if cfg!(target_arch = "wasm32") { Cow::Borrowed(file) } else { Cow::Owned(unpack(file)) }
}

/// The same for a text that is needed until the end.
#[allow(dead_code, reason = "the game asks")]
pub fn text(file: &'static [u8]) -> &'static str {
    let file = match open(file) {
        Cow::Borrowed(file) => file,
        Cow::Owned(file) => file.leak(),
    };
    str::from_utf8(file).expect("the build has read it")
}

/// The slot of a number, and the bits that say where in the slot it is.
fn slot(number: usize) -> (usize, usize, u8) {
    if number < 4 {
        return (number, 0, 0);
    }
    let rest = number.ilog2() as u8 - 1;
    (2 * usize::from(rest) + (number >> rest), number & ((1 << rest) - 1), rest)
}

/// The symbols that have a code, in the order of their codes, each with its bits.
fn codes(lengths: &[u8]) -> impl Iterator<Item = (usize, u8)> {
    let of = move |bits| lengths.iter().enumerate().filter(move |(_, length)| **length == bits);
    (1..=MOST).flat_map(move |bits| of(bits).map(move |(symbol, _)| (symbol, bits)))
}

#[allow(dead_code, reason = "the game asks")]
pub fn unpack(packed: &[u8]) -> Vec<u8> {
    let mut bits = Bits { file: packed, held: 0, count: 0 };
    let size = bits.take(SIZE);
    // For all that the next bits can be: whose code they begin with.
    let [bytes, ways] = SYMBOLS.map(|symbols| {
        let lengths: Vec<u8> = (0..symbols).map(|_| bits.take(4) as u8).collect();
        let places = |(symbol, bits): (usize, u8)| {
            std::iter::repeat_n((symbol as u16, bits), 1_usize << (MOST - bits))
        };
        codes(&lengths).flat_map(places).collect::<Vec<_>>()
    });
    let mut file = Vec::with_capacity(size);
    while file.len() < size {
        let symbol = bits.symbol(&bytes);
        if symbol < BYTES {
            file.push(symbol as u8);
            continue;
        }
        let long = bits.number(symbol - BYTES) + SHORTEST;
        let way = bits.symbol(&ways);
        let from = file.len() - 1 - bits.number(way);
        let end = file.len() + long;
        // It can reach into itself: a row of the same.
        while file.len() < end {
            file.extend_from_within(from..file.len().min(from + end - file.len()));
        }
    }
    file
}

struct Bits<'a> {
    file: &'a [u8],
    held: u64,
    count: u8,
}

impl Bits<'_> {
    fn next(&mut self, bits: u8) -> usize {
        if self.count < bits {
            // Behind the end there is nothing.
            let (next, rest) = self.file.split_at(self.file.len().min(4));
            let mut four = [0; 4];
            four[..next.len()].copy_from_slice(next);
            self.held = self.held << 32 | u64::from(u32::from_be_bytes(four));
            self.count += 32;
            self.file = rest;
        }
        (self.held >> (self.count - bits)) as usize & ((1 << bits) - 1)
    }

    fn take(&mut self, bits: u8) -> usize {
        let next = self.next(bits);
        self.count -= bits;
        next
    }

    fn symbol(&mut self, places: &[(u16, u8)]) -> usize {
        let (symbol, bits) = places[self.next(MOST)];
        self.count -= bits;
        symbol.into()
    }

    /// Back from its [`slot`].
    fn number(&mut self, slot: usize) -> usize {
        if slot < 4 {
            return slot;
        }
        let rest = slot / 2 - 1;
        (2 + slot % 2) << rest | self.take(rest as u8)
    }
}

/// A symbol of one of the two tables, and the bits behind its code.
type Said = (usize, usize, (usize, u8));

/// So many bytes, as they stood so far back. 0 back: the byte itself.
type Step = (usize, usize);

fn say(file: &[u8], at: usize, (long, back): Step) -> impl Iterator<Item = Said> {
    let of = |table, first, number| {
        let (slot, rest, bits) = slot(number);
        (table, first + slot, (rest, bits))
    };
    let said = match back {
        0 => [Some((0, file[at].into(), (0, 0))), None],
        _ => [Some(of(0, BYTES, long - SHORTEST)), Some(of(1, 0, back - 1))],
    };
    said.into_iter().flatten()
}

#[allow(dead_code, reason = "the builds ask")]
pub fn pack(file: &[u8]) -> Vec<u8> {
    assert!(file.len() < 1 << SIZE, "too large a file to pack");
    let known = known(file);
    // What a symbol costs is a guess first, then that of the round before.
    let mut lengths = SYMBOLS.map(|symbols| vec![7; symbols]);
    let mut said: Vec<Said> = Vec::new();
    for _ in 0..3 {
        said = shortest(file, &known, &lengths);
        let mut counts = SYMBOLS.map(|symbols| vec![0; symbols]);
        said.iter().for_each(|(table, symbol, _)| counts[*table][*symbol] += 1);
        lengths = counts.map(self::lengths);
    }
    let firsts = lengths.each_ref().map(|lengths| {
        let mut firsts = vec![0; lengths.len()];
        let mut place = 0;
        for (symbol, bits) in codes(lengths) {
            firsts[symbol] = place >> (MOST - bits);
            place += 1 << (MOST - bits);
        }
        firsts
    });
    let sizes = lengths.iter().flatten().map(|length| (usize::from(*length), 4));
    let said = said
        .into_iter()
        .flat_map(|(table, symbol, rest)| [(firsts[table][symbol], lengths[table][symbol]), rest]);
    let (mut packed, mut held, mut count) = (Vec::new(), 0_u64, 0);
    // The last ones push out what is left.
    for (number, bits) in [(file.len(), SIZE)].into_iter().chain(sizes).chain(said).chain([(0, 7)]) {
        held = held << bits | number as u64;
        count += bits;
        while count >= 8 {
            count -= 8;
            packed.push((held >> count) as u8);
        }
    }
    packed
}

/// For each place what stood there before: the longest, and what is shorter but nearer.
fn known(file: &[u8]) -> Vec<Vec<Step>> {
    const NONE: usize = usize::MAX;
    // The last place that begins with these bytes, and for each place the one before it.
    let mut last = vec![NONE; 1 << 16];
    let mut before = vec![NONE; file.len()];
    let find = |at: usize| {
        let mut steps = Vec::new();
        let Some(begins) = file[at..].first_chunk::<SHORTEST>() else { return steps };
        let key = begins.iter().fold(0, |key, byte| key << 5 ^ usize::from(*byte));
        let rest = &file[at..file.len().min(at + LONGEST)];
        let (mut other, mut best) = (std::mem::replace(&mut last[key & 0xffff], at), SHORTEST - 1);
        before[at] = other;
        for _ in 0..TRIES {
            if other == NONE || best == rest.len() {
                break;
            }
            if file[other + best] == rest[best] {
                let long = rest.iter().zip(&file[other..]).take_while(|(one, other)| one == other).count();
                if long > best {
                    steps.push((long, at - other));
                    best = long;
                }
            }
            other = before[other];
        }
        steps
    };
    (0..file.len()).map(find).collect()
}

/// The way through the file that costs the fewest bits.
fn shortest(file: &[u8], known: &[Vec<Step>], lengths: &[Vec<u8>; 2]) -> Vec<Said> {
    // What nobody has used so far would get a long code.
    let bits = |(table, symbol, (_, rest)): Said| match lengths[table][symbol] {
        0 => u32::from(MOST + rest),
        length => u32::from(length + rest),
    };
    // From each place to the end, and the first step.
    let mut costs = vec![0; file.len() + 1];
    let mut steps = vec![(1, 0); file.len()];
    for at in (0..file.len()).rev() {
        let mut shorter = SHORTEST - 1;
        // Of a long one only the last few lengths.
        let lengths = known[at].iter().flat_map(|(long, back)| {
            let from = (shorter + 1).max(long.saturating_sub(16));
            shorter = *long;
            (from..=*long).map(|long| (long, *back))
        });
        let all = [(1, 0)].into_iter().chain(lengths);
        let costs_of = |step: Step| say(file, at, step).map(bits).sum::<u32>() + costs[at + step.0];
        let best = all.map(|step| (costs_of(step), step)).min_by_key(|(cost, _)| *cost);
        (costs[at], steps[at]) = best.expect("a byte can always be said");
    }
    let mut said = Vec::new();
    let mut at = 0;
    while at < file.len() {
        said.extend(say(file, at, steps[at]));
        at += steps[at].0;
    }
    said
}

/// The bits for each symbol, after Huffman: the two rarest share all but their last bit, and so on.
fn lengths(mut counts: Vec<u32>) -> Vec<u8> {
    loop {
        let mut lengths = vec![0; counts.len()];
        let used = counts.iter().enumerate().filter(|(_, count)| **count > 0);
        let mut groups: Vec<(u32, Vec<usize>)> = used.map(|(symbol, count)| (*count, vec![symbol])).collect();
        if let [(_, only)] = &groups[..] {
            lengths[only[0]] = 1;
        }
        while groups.len() > 1 {
            groups.sort_by_key(|(count, _)| std::cmp::Reverse(*count));
            let [one, other] = [0; 2].map(|_| groups.pop().expect("there are two"));
            let both = [one.1, other.1].concat();
            both.iter().for_each(|symbol| lengths[*symbol] += 1);
            groups.push((one.0 + other.0, both));
        }
        if lengths.iter().all(|length| *length <= MOST) {
            return lengths;
        }
        // Too long a code: the rare ones count for more.
        counts.iter_mut().for_each(|count| *count = count.div_ceil(2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_packed_comes_back() {
        let mut number = 1_u32;
        let chance = (0..5000).map(|_| {
            number = number.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (number >> 16) as u8
        });
        let files = [
            Vec::new(),
            b"a".to_vec(),
            b"aaaaaaaaaa".repeat(1000),
            "Der Mond, der Mond.".into(),
            chance.collect(),
            include_bytes!("packed.rs").to_vec(),
        ];
        for file in files {
            assert!(unpack(&pack(&file)) == file, "{} bytes", file.len());
        }
        assert!(pack(include_bytes!("packed.rs")).len() * 5 < include_bytes!("packed.rs").len() * 2);
    }
}
