// NONOS Operating System (AGPL-3.0-or-later)
//! The firmware suit header is read from a file the driver did not write.
//! The real cut B suit parses, but none of its truncations does, and
//! neither does the suit with one byte more: the sections and signatures
//! must end exactly at the suit's end. Over seeded corruptions of its
//! header words, and over bytes that are not a suit at all, the parse
//! never panics, and every header it accepts places its sections one
//! after another from the header's end to the suit's end, none past it.

use super::fw_tests::suit_b;
use crate::fw::header::{parse, Header, MAX_SECTIONS};

fn xorshift(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

/// The sections of `h` lie in order inside `suit`, the first at or past
/// the header as sent, each starting where the one before it ended.
fn in_order_inside(h: &Header, suit: &[u8]) {
    assert!(h.count >= 1 && h.count <= MAX_SECTIONS);
    let mut at = h.sections[0].offset;
    assert!(at >= h.sent_len, "the first section starts past the header");
    for s in &h.sections[..h.count] {
        assert_eq!(s.offset, at, "each section starts where the last ended");
        at = s.offset.checked_add(s.len).expect("no overflow");
        assert!(at <= suit.len(), "a section past the suit's end");
    }
}

#[test]
fn the_real_suit_parses_and_no_truncation_or_overrun_of_it_does() {
    let suit = suit_b();
    let h = parse(suit).expect("the cut B suit");
    in_order_inside(&h, suit);
    for n in 0..suit.len() {
        assert_eq!(parse(&suit[..n]), None, "cut to {n} bytes");
    }
    let mut longer = suit.to_vec();
    longer.push(0);
    assert_eq!(parse(&longer), None, "one byte past its sections");
}

#[test]
fn a_corrupted_header_is_refused_or_still_keeps_its_sections_inside() {
    let suit = suit_b();
    let head = 32 + 16 * MAX_SECTIONS + 8;
    let mut accepted = 0;
    for seed in 1..100_000u64 {
        let mut s = seed;
        let mut bad = suit.to_vec();
        for _ in 0..1 + xorshift(&mut s) % 4 {
            let at = (xorshift(&mut s) as usize) % head.min(bad.len());
            bad[at] = xorshift(&mut s) as u8;
        }
        if let Some(h) = parse(&bad) {
            in_order_inside(&h, &bad);
            accepted += 1;
        }
    }
    assert!(accepted > 0, "some corruptions leave a header that still parses");
}

#[test]
fn bytes_that_are_not_a_suit_never_panic_and_never_overrun() {
    for seed in 1..100_000u64 {
        let mut s = seed;
        let len = (xorshift(&mut s) % 400) as usize;
        let mut b: Vec<u8> = (0..len).map(|_| xorshift(&mut s) as u8).collect();
        if len >= 32 && seed % 2 == 0 {
            // Format 0, a plausible section count, no dynamic header.
            b[15] = 0;
            b[25] = 1 + (xorshift(&mut s) % MAX_SECTIONS as u64) as u8;
            b[30] &= !1;
        }
        if let Some(h) = parse(&b) {
            in_order_inside(&h, &b);
        }
    }
}
