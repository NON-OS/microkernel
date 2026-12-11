// NONOS Operating System (AGPL-3.0-or-later)
//! The slots of the boot area: the whole header copy with the higher sequence
//! wins and a torn one is never read; an update on trial runs before the
//! kernel it replaces, which stays as the fallback; a spent trial, a bad
//! slot, one outside the area or over the headers, or a second slot over
//! the same bytes, is never offered; and any bytes at all are read without
//! a panic and never yield a slot outside the area. The recorded floor:
//! a kernel below it is flagged, it only rises, each raise goes to the copy
//! not being read, and a raise torn by power loss leaves the old header.

use crate::slots::*;
use crate::slots_write::*;

const AREA: u64 = 64 << 20;

fn slot(start: u64, len: u64, generation: u64, tries: u8, state: u8) -> [u8; 64] {
    let mut s = [0u8; 64];
    s[..8].copy_from_slice(&start.to_le_bytes());
    s[8..16].copy_from_slice(&len.to_le_bytes());
    s[16..24].copy_from_slice(&generation.to_le_bytes());
    (s[24], s[25]) = (tries, state);
    s[32..].copy_from_slice(&[generation as u8; 32]);
    s
}

fn bytes(sequence: u64, a: [u8; 64], b: [u8; 64]) -> Vec<u8> {
    floored(sequence, 0, a, b)
}

fn floored(sequence: u64, floor: u64, a: [u8; 64], b: [u8; 64]) -> Vec<u8> {
    let mut h = MAGIC.to_vec();
    h.extend_from_slice(&sequence.to_le_bytes());
    h.extend_from_slice(&floor.to_le_bytes());
    h.extend_from_slice(&a);
    h.extend_from_slice(&b);
    let sum = *blake3::hash(&h).as_bytes();
    h.extend_from_slice(&sum);
    assert_eq!(h.len(), HEADER_LEN);
    h
}

const OLD: u64 = 2 * HEADER_SPAN;
const NEW: u64 = 32 << 20;

fn tried(a: [u8; 64], b: [u8; 64]) -> Vec<usize> {
    let h = header(&bytes(1, a, b)).unwrap();
    let (o, n) = order(&h, AREA);
    o[..n].iter().map(|s| s.unwrap()).collect()
}

#[test]
fn an_update_on_trial_runs_first_and_the_good_kernel_stays_the_fallback() {
    assert_eq!(tried(slot(OLD, 4096, 7, 0, 2), slot(NEW, 4096, 8, 3, 1)), [1, 0]);
    assert_eq!(tried(slot(NEW, 4096, 9, 2, 1), slot(OLD, 4096, 8, 0, 2)), [0, 1]);
}

#[test]
fn a_spent_trial_a_bad_slot_or_an_empty_one_is_never_offered() {
    assert_eq!(tried(slot(OLD, 4096, 7, 0, 2), slot(NEW, 4096, 8, 0, 1)), [0]);
    assert_eq!(tried(slot(OLD, 4096, 7, 0, 3), slot(NEW, 4096, 8, 1, 2)), [1]);
    assert_eq!(tried(slot(OLD, 4096, 7, 9, 0), slot(NEW, 4096, 8, 9, 3)), Vec::<usize>::new());
}

#[test]
fn a_slot_outside_the_area_or_over_the_headers_is_never_offered() {
    for (start, len) in [
        (0, 4096),
        (HEADER_SPAN, 4096),
        (OLD + 1, 4096),
        (AREA - 4096, 8192),
        (OLD, 0),
        (OLD, MAX_IMAGE + 1),
        (u64::MAX - 4095, 4096),
    ] {
        assert_eq!(
            tried(slot(start, len, 9, 1, 2), slot(NEW, 4096, 1, 0, 3)),
            Vec::<usize>::new(),
            "{start:#x}+{len:#x}"
        );
    }
}

#[test]
fn two_slots_over_the_same_bytes_are_never_both_offered() {
    assert_eq!(tried(slot(OLD, 8192, 7, 0, 2), slot(OLD + 4096, 4096, 8, 1, 1)), [1]);
}

#[test]
fn the_whole_copy_with_the_higher_sequence_is_the_header() {
    let a = bytes(5, slot(OLD, 4096, 1, 0, 2), [0; 64]);
    let b = bytes(6, slot(NEW, 4096, 2, 0, 2), [0; 64]);
    assert_eq!(current(&a, &b).unwrap().sequence, 6);
    assert_eq!(current(&b, &a).unwrap().sequence, 6);
    let mut torn = b.clone();
    torn[40] ^= 1;
    assert_eq!(current(&a, &torn).unwrap().sequence, 5, "a torn copy is never read");
    let mut both = a.clone();
    both[0] = b'X';
    assert_eq!(current(&both, &torn), None);
}

#[test]
fn an_unknown_state_or_padding_makes_a_copy_unreadable() {
    let mut s = slot(OLD, 4096, 1, 0, 2);
    s[25] = 4;
    assert_eq!(header(&bytes(1, s, [0; 64])), None);
    let mut p = slot(OLD, 4096, 1, 0, 2);
    p[30] = 1;
    assert_eq!(header(&bytes(1, p, [0; 64])), None);
    assert_eq!(header(&bytes(1, slot(OLD, 4096, 1, 0, 2), [0; 64])[..HEADER_LEN - 1]), None);
}

#[test]
fn the_image_is_held_to_the_length_and_hash_the_header_names() {
    let image = vec![0x5au8; 4096];
    let mut s = slot(OLD, 4096, 1, 0, 2);
    s[32..].copy_from_slice(blake3::hash(&image).as_bytes());
    let h = header(&bytes(1, s, [0; 64])).unwrap();
    assert!(image_holds(&h.slots[0], &image));
    assert!(!image_holds(&h.slots[0], &image[..4095]));
    let mut other = image.clone();
    other[100] ^= 1;
    assert!(!image_holds(&h.slots[0], &other));
}

/// Any bytes: a header made whole by its own hash over random contents, and
/// raw random copies. Nothing panics, and every slot offered lies past the
/// headers and inside the area.
#[test]
fn any_header_bytes_are_read_safely() {
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    for _ in 0..20_000 {
        let mut raw = vec![0u8; HEADER_LEN];
        for b in raw.iter_mut() {
            *b = next() as u8;
        }
        raw[..8].copy_from_slice(&MAGIC);
        for at in [SLOT_AT + 25, SLOT_AT + 64 + 25] {
            raw[at] %= 5;
        }
        for at in (SLOT_AT + 26..SLOT_AT + 32).chain(SLOT_AT + 64 + 26..SLOT_AT + 64 + 32) {
            raw[at] = if next() % 8 == 0 { 1 } else { 0 };
        }
        let sum = *blake3::hash(&raw[..HASHED]).as_bytes();
        raw[HASHED..].copy_from_slice(&sum);
        let area = next() % (1 << 34);
        for copy in [&raw[..], &raw[..next() as usize % HEADER_LEN]] {
            if let Some(h) = current(copy, &raw) {
                assert_eq!(header(&encode(&h)), Some(h), "what is read encodes back");
                let (o, n) = order(&h, area);
                for i in o[..n].iter().flatten() {
                    let s = h.slots[*i];
                    assert!(
                        s.start >= 2 * HEADER_SPAN && s.start + s.len <= area && s.len <= MAX_IMAGE
                    );
                }
            }
        }
    }
}

/// The header the kernel writes is the header the stage reads, field for
/// field, and its bytes are those of the layout: the floor at 16, the slots from 24.
#[test]
fn an_encoded_header_reads_back_and_matches_the_layout() {
    let raw = floored(9, 42, slot(OLD, 4096, 7, 0, 2), slot(NEW, 8192, 8, 3, 1));
    let h = header(&raw).unwrap();
    assert_eq!((h.sequence, h.floor), (9, 42));
    assert_eq!(encode(&h).to_vec(), raw);
    assert_eq!(header(&encode(&h)), Some(h));
}

/// A kernel below the recorded floor is flagged; at or above it, not.
#[test]
fn a_kernel_below_the_recorded_floor_is_flagged() {
    let h = header(&floored(1, 5, slot(OLD, 4096, 7, 0, 2), [0; 64])).unwrap();
    assert!(below_recorded(&h, 4));
    assert!(!below_recorded(&h, 5) && !below_recorded(&h, 6));
}

/// The floor only rises, each raise moves the sequence on and goes to the
/// copy not holding the current header, and a raise torn mid-write leaves
/// the header it replaced.
#[test]
fn the_floor_only_rises_into_the_other_copy() {
    let h = header(&floored(4, 5, slot(OLD, 4096, 7, 0, 2), [0; 64])).unwrap();
    assert_eq!(raised(&h, 5), None);
    assert_eq!(raised(&h, 3), None);
    let up = raised(&h, 6).unwrap();
    assert_eq!((up.sequence, up.floor, up.slots), (5, 6, h.slots));
    assert_ne!(write_at(up.sequence), write_at(h.sequence));
    assert_eq!(raised(&Header { sequence: u64::MAX, ..h }, 9), None);
    let mut area = vec![0u8; 2 * HEADER_SPAN as usize];
    let put = |area: &mut Vec<u8>, at: u64, b: &[u8]| {
        area[at as usize..at as usize + b.len()].copy_from_slice(b);
    };
    put(&mut area, write_at(h.sequence), &encode(&h));
    let new = encode(&up);
    put(&mut area, write_at(up.sequence), &new[..HEADER_LEN / 2]);
    let read = |a: &[u8]| current(&a[..HEADER_LEN], &a[HEADER_SPAN as usize..]);
    assert_eq!(read(&area), Some(h), "torn: the old header stands");
    put(&mut area, write_at(up.sequence), &new);
    assert_eq!(read(&area), Some(up));
}
