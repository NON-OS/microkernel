// NONOS Operating System (AGPL-3.0-or-later)
//! The trackpad firmware the stage finds after the boot evidence: each
//! block where the installer put it, either one absent, and whatever does
//! not hold not taken, without a stop and without a read past the top.

use crate::carry_firmware::{find, Firmware, MANIFEST, TRACKPAD};
use crate::firmware_modules::{
    MAX_FILE, MAX_MANIFEST, MODULE_KIND_FIRMWARE_MANIFEST, MODULE_KIND_PAD_FIRMWARE,
};

const BASE: u64 = 0x100_0100_0000;

/// `after` bytes, then each block as the installer appends it.
fn object(after: usize, blocks: &[([u8; 8], &[u8])]) -> Vec<u8> {
    let mut o = vec![0xEEu8; after];
    for (magic, b) in blocks {
        o.resize(o.len().next_multiple_of(8), 0);
        o.extend_from_slice(magic);
        o.extend_from_slice(&(b.len() as u64).to_le_bytes());
        o.extend_from_slice(b);
    }
    o
}

fn read(o: &[u8], after: usize, top: u64) -> Firmware {
    find(BASE + after as u64, top, |at| {
        assert_eq!(at % 8, 0, "an unaligned read");
        assert!(at + 16 <= top, "a read past the top");
        let i = (at - BASE) as usize;
        o[i..i + 16].try_into().unwrap()
    })
}

/// The bytes of a block found.
fn of(o: &[u8], block: Option<(u64, u64)>) -> Option<&[u8]> {
    block.map(|(at, len)| &o[(at - BASE) as usize..][..len as usize])
}

#[test]
fn both_blocks_are_found_where_they_were_put() {
    for after in [0x1000usize, 0x1001, 0x1007] {
        let o = object(after, &[(MANIFEST, &[1; 301]), (TRACKPAD, &[2; 97])]);
        let f = read(&o, after, BASE + o.len() as u64);
        assert_eq!(of(&o, f.manifest), Some(&[1; 301][..]));
        assert_eq!(of(&o, f.trackpad), Some(&[2; 97][..]));
        assert_eq!(f.end, BASE + o.len() as u64);
    }
}

#[test]
fn either_block_may_be_absent_and_other_bytes_are_not_one() {
    let o = object(0x1003, &[(TRACKPAD, &[2; 40])]);
    let f = read(&o, 0x1003, BASE + o.len() as u64);
    assert_eq!((f.manifest, of(&o, f.trackpad)), (None, Some(&[2; 40][..])));
    for blocks in [&[][..], &[(*b"NONOSBTR", &[3; 40][..])]] {
        let o = object(0x1003, blocks);
        let f = read(&o, 0x1003, BASE + o.len() as u64);
        assert_eq!(f, Firmware { end: BASE + 0x1003, ..Firmware::default() });
    }
}

#[test]
fn a_block_that_does_not_hold_is_not_kept() {
    let whole = object(0x1000, &[(MANIFEST, &[1; 8]), (TRACKPAD, &[2; 64])]);
    let top = BASE + whole.len() as u64;
    let first = Some((BASE + 0x1010, 8));
    let f = read(&whole, 0x1000, top - 1);
    assert_eq!((f.manifest, f.trackpad, f.end), (first, None, BASE + 0x1018), "past the top");
    for bad in [0, MAX_FILE + 1, u64::MAX] {
        let mut o = whole.clone();
        o[0x1020..0x1028].copy_from_slice(&bad.to_le_bytes());
        let f = read(&o, 0x1000, top);
        assert_eq!((f.manifest, f.trackpad, f.end), (first, None, BASE + 0x1018), "{bad}");
    }
    for bad in [0, MAX_MANIFEST + 1] {
        let mut o = whole.clone();
        o[0x1008..0x1010].copy_from_slice(&bad.to_le_bytes());
        let none = Firmware { end: BASE + 0x1000, ..Firmware::default() };
        assert_eq!(read(&o, 0x1000, top), none, "{bad}");
    }
}

#[test]
fn a_block_as_long_as_its_limit_is_taken_and_one_longer_is_not() {
    let (m, t) = (vec![1; MAX_MANIFEST as usize + 1], vec![2; MAX_FILE as usize + 1]);
    let found = |m: &[u8], t: &[u8]| {
        let o = object(0x1000, &[(MANIFEST, m), (TRACKPAD, t)]);
        let f = read(&o, 0x1000, BASE + o.len() as u64);
        (f.manifest.map(|b| b.1), f.trackpad.map(|b| b.1))
    };
    let (most, longest) = (&m[1..], &t[1..]);
    assert_eq!(found(most, longest), (Some(MAX_MANIFEST), Some(MAX_FILE)));
    assert_eq!(found(most, &t), (Some(MAX_MANIFEST), None));
    assert_eq!(found(&m, longest), (None, None));
}

#[test]
fn an_address_at_the_end_of_memory_is_not_wrapped() {
    let f = find(u64::MAX - 3, u64::MAX, |_| panic!("read"));
    assert_eq!(f, Firmware { end: u64::MAX - 3, ..Firmware::default() });
}

/// The kinds of module of the handoff, src/boot/handoff/types and
/// nonos-bootloader/src/handoff/types, are 1 to 12.
#[test]
fn the_kinds_are_of_no_other_module() {
    assert_eq!((MODULE_KIND_FIRMWARE_MANIFEST, MODULE_KIND_PAD_FIRMWARE), (13, 14));
}
