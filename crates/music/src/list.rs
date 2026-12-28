//! A song as it was written down by `art/source/music/notes.py`, which says what each number is.

/// The instruments, in the order of `PLAYERS` there.
#[derive(Clone, Copy)]
pub enum Who {
    Keys,
    Stone,
    Glass,
}

const PLAYERS: [Who; 3] = [Who::Keys, Who::Stone, Who::Glass];

/// Notes that sound alike are one kind: it is made once and played many times.
pub struct Kind {
    pub who: Who,
    pub stem: usize,
    pub strength: f32,
    pub freq: f32,
    pub seconds: f32,
    /// Two numbers that each instrument reads its own way.
    pub a: u8,
    pub b: u8,
}

pub struct Note {
    /// The sample at which it starts.
    pub at: i64,
    pub kind: usize,
    pub sides: [f32; 2],
}

/// The notes of an instrument, how loud it is, and how much of it goes into the room.
pub struct Stem {
    pub volume: f32,
    pub room: f32,
}

pub struct List {
    /// The samples of one round.
    pub count: usize,
    pub lift: f32,
    pub before: f32,
    pub after: f32,
    pub stems: Vec<Stem>,
    pub kinds: Vec<Kind>,
    pub notes: Vec<Note>,
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (first, rest) = self.0.split_first_chunk()?;
        self.0 = rest;
        Some(*first)
    }

    fn byte(&mut self) -> Option<u8> {
        self.take().map(|[byte]| byte)
    }

    fn short(&mut self) -> Option<u16> {
        self.take().map(u16::from_le_bytes)
    }

    fn real(&mut self) -> Option<f32> {
        self.take().map(f32::from_le_bytes)
    }

    fn side(&mut self) -> Option<f32> {
        let level = self.byte()?;
        Some(if level == 0 { 0.0 } else { 10f32.powf((f32::from(level) - 216.0) / 80.0) })
    }

    fn kind(&mut self) -> Option<Kind> {
        let who = self.byte()?;
        Some(Kind {
            who: *PLAYERS.get(usize::from(who & 31))?,
            stem: usize::from(who >> 5),
            strength: 2f32.powf((f32::from(self.byte()?) - 128.0) / 12.0),
            freq: f32::from(self.short()?) / 64.0,
            seconds: f32::from(self.short()?) / 1_000.0,
            a: self.byte()?,
            b: self.byte()?,
        })
    }
}

impl List {
    /// None if it is no list.
    pub fn read(bytes: &[u8]) -> Option<List> {
        let mut from = Reader(bytes);
        let count = u32::from_le_bytes(from.take()?) as usize;
        let [stems, kinds, notes] = [from.byte()?.into(), from.short()?, from.short()?];
        let [lift, before, after] = [from.real()?, from.real()?, from.real()?];
        let stems = (0..stems)
            .map(|_| Some(Stem { volume: from.real()?, room: from.real()? }))
            .collect::<Option<Vec<_>>>()?;
        let kinds = (0..kinds).map(|_| from.kind()).collect::<Option<Vec<_>>>()?;
        let mut at = 0;
        let notes = (0..notes)
            .map(|_| {
                at += i64::from(from.short()?);
                Some(Note { at, kind: from.short()?.into(), sides: [from.side()?, from.side()?] })
            })
            .collect::<Option<Vec<_>>>()?;
        let whole = notes.iter().all(|note| note.kind < kinds.len())
            && kinds.iter().all(|kind| kind.stem < stems.len());
        whole.then_some(List { count, lift, before, after, stems, kinds, notes })
    }
}
