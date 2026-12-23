// NONOS Operating System (AGPL-3.0-or-later)
//! LPIT native C-states field by field: the residency counter's register
//! and its 64-bit rate, the disabled flag as bit 0 alone; and the walk,
//! which stops at a header shorter than eight bytes, passes over a type-0
//! structure too short to be a native state, and keeps sixteen states.

use alloc::vec::Vec;

use super::build::{le16, le32, le64, table};
use crate::arch::x86_64::acpi::parser::other::lpit_entry::{states, Counter};

fn state(id: u16, flags: u32) -> Vec<u8> {
    let mut s = [0u8; 56];
    s[4..8].copy_from_slice(&le32(56));
    s[8..10].copy_from_slice(&le16(id));
    s[12..16].copy_from_slice(&le32(flags));
    (s[36], s[37], s[38], s[39]) = (1, 32, 0, 3);
    s[40..48].copy_from_slice(&le64(0x1_FE00_0000));
    s[48..56].copy_from_slice(&le64(0x12_3456_789A));
    s.to_vec()
}

fn ids(body: &[u8]) -> Vec<u16> {
    states(&table(b"LPIT", body)).iter().map(|s| s.id).collect()
}

#[test]
fn the_counter_is_read_whole() {
    let s = states(&table(b"LPIT", &state(1, 0)));
    let want = Counter {
        space: 1,
        bit_width: 32,
        bit_offset: 0,
        access_size: 3,
        address: 0x1_FE00_0000,
        frequency: 0x12_3456_789A,
    };
    assert_eq!(s[0].counter, Some(want));
}

#[test]
fn disabled_is_bit_zero_alone() {
    let s = states(&table(b"LPIT", &[state(1, 2), state(2, 1)].concat()));
    assert_eq!((s[0].disabled, s[0].counter.is_none()), (false, true));
    assert_eq!((s[1].disabled, s[1].counter.is_some()), (true, true));
}

#[test]
fn a_header_shorter_than_eight_bytes_ends_the_walk() {
    // Four bytes on, its length would read as a type-4 header of eight.
    let short = [0u8, 0, 0, 0, 4, 0, 0, 0, 8, 0, 0, 0];
    assert!(ids(&[&short[..], &state(1, 0)].concat()).is_empty());
}

#[test]
fn a_type_zero_structure_too_short_for_a_state_is_passed_over() {
    let mut short = state(1, 0);
    short.truncate(52);
    short[4..8].copy_from_slice(&le32(52));
    assert_eq!(ids(&[short, state(2, 0)].concat()), [2]);
}

#[test]
fn a_state_running_one_byte_past_the_table_ends_the_walk() {
    let mut s = state(1, 0);
    s[4..8].copy_from_slice(&le32(57));
    assert!(ids(&s).is_empty());
}

#[test]
fn sixteen_states_are_kept() {
    let body: Vec<u8> = (0..17).flat_map(|i| state(i, 0)).collect();
    assert_eq!(ids(&body).len(), 16);
}
