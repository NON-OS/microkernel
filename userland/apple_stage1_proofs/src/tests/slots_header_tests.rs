// NONOS Operating System (AGPL-3.0-or-later)
//! The header of the boot area: the whole copy with the higher sequence wins, a
//! torn or unknown one is never read, encoding reads back, and the recorded
//! floor flags older kernels and only rises, into the other copy.

use super::slots_tests::{bytes, floored, slot, NEW, OLD};
use crate::slots::*;
use crate::slots_write::*;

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
