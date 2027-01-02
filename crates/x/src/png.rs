//! Writes a picture as PNG: twelve colours, four bits a pixel, not compressed. With windows to other planets: twelve more for
//! each, eight bits.

use kit::Picture;

pub fn write(picture: &Picture, enlarge: usize) -> Vec<u8> {
    cut(picture, enlarge, picture.width * enlarge, picture.height * enlarge)
}

/// As a screen of this size shows it: without what hangs over it above and at the right.
pub fn cut(picture: &Picture, enlarge: usize, width: usize, height: usize) -> Vec<u8> {
    let mut rows = Vec::with_capacity((width / 2 + 2) * height);
    let end = picture.height * enlarge;
    let windows = picture.palettes().count() > 1;
    for y in end - height..end {
        let row = &picture.tones[y / enlarge * picture.width..][..picture.width];
        rows.push(0);
        if windows {
            let first = y / enlarge * picture.width;
            let tone = |x: usize| row[x] as u8 + 12 * picture.palette_of(first + x);
            rows.extend((0..width).map(|x| tone(x / enlarge)));
            continue;
        }
        for x in (0..width).step_by(2) {
            let left = row[x / enlarge] as u8;
            let right = if x + 1 < width { row[(x + 1) / enlarge] as u8 } else { 0 };
            rows.push(left << 4 | right);
        }
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut head = Vec::new();
    head.extend((width as u32).to_be_bytes());
    head.extend((height as u32).to_be_bytes());
    head.extend([if windows { 8 } else { 4 }, 3, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &head);
    let palettes: Vec<_> = picture.palettes().copied().flatten().flatten().collect();
    chunk(&mut out, b"PLTE", &palettes);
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

/// Any colours, three bytes a pixel, each row with a 0 before it.
pub fn colours(width: usize, height: usize, rows: &[u8]) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut head = Vec::new();
    head.extend((width as u32).to_be_bytes());
    head.extend((height as u32).to_be_bytes());
    head.extend([8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &head);
    chunk(&mut out, b"IDAT", &stored(rows));
    chunk(&mut out, b"IEND", &[]);
    out
}
