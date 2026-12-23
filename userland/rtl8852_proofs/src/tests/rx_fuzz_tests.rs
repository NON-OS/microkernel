// NONOS Operating System (AGPL-3.0-or-later)
//! The receive buffers are written by the chip, so every word in them is
//! hostile. Over seeded buffers, half of them shaped like a whole frame,
//! the frame reader and the report reader never read past what the chip
//! says it wrote, and a frame comes out only when it is one whole, good
//! 802.11 frame that fits the caller's room, byte for byte as it lay in
//! the buffer.

use crate::ring::bd::{RXBD_FS, RXBD_INFO_SIZE, RXBD_LS, RXBD_WRITE_SIZE};
use crate::rx::desc::{LONG, SHORT, TYPE_WIFI};
use crate::rx::frame::{take, FCS_LEN, MIN_FRAME};
use crate::rx::rpp::reports;

fn xorshift(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// What a buffer holds, read here from the bytes themselves: the length the
/// chip says it wrote, and for a descriptor that fits in it, where the
/// packet starts, its size, its type and whether it is good.
struct Read {
    whole: bool,
    written: usize,
    desc: Option<(usize, usize, u8, bool)>,
}

fn read(buf: &[u8]) -> Read {
    let info = le32(buf, 0);
    let whole = info & RXBD_FS != 0 && info & RXBD_LS != 0;
    let written = ((info & RXBD_WRITE_SIZE) as usize).min(buf.len());
    let at = RXBD_INFO_SIZE;
    let desc = (written >= at + 16).then(|| {
        let (w0, w3) = (le32(buf, at), le32(buf, at + 12));
        let rxd = if w0 & 0x8000_0000 != 0 { LONG } else { SHORT };
        let data = at + ((w0 >> 28) & 0x7) as usize * 8 + rxd;
        let good = w3 & 0x600 == 0;
        (written >= at + rxd).then_some((
            data,
            (w0 & 0x3fff) as usize,
            ((w0 >> 24) & 0xf) as u8,
            good,
        ))
    });
    Read { whole, written, desc: desc.flatten() }
}

/// A buffer of up to 300 bytes; on even seeds its info word and descriptor
/// are shaped like one whole frame of a plausible size.
fn buffer(seed: u64) -> Vec<u8> {
    let mut s = seed;
    let len = RXBD_INFO_SIZE + (xorshift(&mut s) % 300) as usize;
    let mut buf: Vec<u8> = (0..len).map(|_| xorshift(&mut s) as u8).collect();
    if seed.is_multiple_of(2) && len >= RXBD_INFO_SIZE + SHORT {
        let wrote = (xorshift(&mut s) % (len as u64 + 8)) as u32;
        buf[..4].copy_from_slice(&(RXBD_FS | RXBD_LS | wrote).to_le_bytes());
        let size = (xorshift(&mut s) % 280) as u32;
        let w0 = le32(&buf, 4) & !(0xf << 24 | 0x3fff) | size;
        buf[4..8].copy_from_slice(&w0.to_le_bytes());
        let w3 = le32(&buf, 16) & !0x600;
        buf[16..20].copy_from_slice(&w3.to_le_bytes());
    }
    buf
}

#[test]
fn a_frame_comes_out_only_whole_good_in_bounds_and_byte_for_byte() {
    let (mut taken, mut out) = (0, [0u8; 128]);
    for seed in 1..200_000u64 {
        let buf = buffer(seed);
        let r = read(&buf);
        let Ok((n, _)) = take(&buf, &mut out) else { continue };
        let (data, size, ty, good) = r.desc.expect("a frame came from a descriptor");
        assert!(r.whole && ty == TYPE_WIFI && good, "seed {seed}: not a whole good frame");
        assert!(size >= MIN_FRAME && data + size <= r.written, "seed {seed}: out of bounds");
        assert_eq!(n, size - FCS_LEN, "seed {seed}: the frame without its FCS");
        assert_eq!(&out[..n], &buf[data..data + n], "seed {seed}: copied as it lay");
        taken += 1;
    }
    assert!(taken > 100, "the shaped buffers reach the copy: {taken}");
}

#[test]
fn the_report_reader_counts_whole_words_inside_what_was_written() {
    for seed in 1..200_000u64 {
        let buf = buffer(seed);
        let r = read(&buf);
        let mut words = Vec::new();
        let n = reports(&buf, |_| words.push(()));
        assert_eq!(n, words.len(), "seed {seed}: every report handed over");
        let want = match (r.whole, r.desc) {
            (true, Some((data, ..))) if data <= r.written => (r.written - data) / 4,
            _ => 0,
        };
        assert_eq!(n, want, "seed {seed}: whole words from the data to the end");
    }
}
