// NONOS Operating System (AGPL-3.0-or-later)
//! The evidence the stage finds after the kernel: each block where it was
//! put, eight-aligned whatever the kernel length, either one absent, and
//! nothing read at or past the top of what iBoot loaded.

use crate::carry::CarryError;
use crate::carry_evidence::{find, Evidence, MAX_BLOCK, RECORD, TRAILER};

const BASE: u64 = 0x100_0100_0000;

/// `after` bytes of kernel, then each block as the boot object appends it.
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

fn read(o: &[u8], after: usize, top: u64) -> Result<Evidence, CarryError> {
    find(BASE + after as u64, top, |at| {
        assert_eq!(at % 8, 0, "an unaligned read");
        assert!(at + 16 <= top, "a read past the top");
        let i = (at - BASE) as usize;
        o[i..i + 16].try_into().unwrap()
    })
}

#[test]
fn both_blocks_are_found_where_they_were_put() {
    for after in [0x1000usize, 0x1001, 0x1007] {
        let o = object(after, &[(TRAILER, &[1; 300]), (RECORD, &[2; 97])]);
        let e = read(&o, after, BASE + o.len() as u64).unwrap();
        let t = (BASE + after.next_multiple_of(8) as u64 + 16, 300);
        assert_eq!(e.trailer, Some(t));
        let r = (BASE + (t.0 - BASE + 300).next_multiple_of(8) + 16, 97);
        assert_eq!(e.record, Some(r));
        assert_eq!(e.end, BASE + o.len() as u64);
    }
}

#[test]
fn either_block_may_be_absent() {
    let o = object(0x1003, &[(RECORD, &[2; 40])]);
    let e = read(&o, 0x1003, BASE + o.len() as u64).unwrap();
    assert_eq!((e.trailer, e.record.map(|r| r.1)), (None, Some(40)));
    let o = object(0x1003, &[]);
    let e = read(&o, 0x1003, BASE + o.len() as u64).unwrap();
    assert_eq!(e, Evidence { end: BASE + 0x1003, ..Evidence::default() });
}

#[test]
fn a_kernel_ending_at_the_top_reads_nothing_after_it() {
    let o = object(0x1000, &[]);
    let e = read(&o, 0x1000, BASE + 0x1008).unwrap();
    assert_eq!(e.end, BASE + 0x1000);
}

#[test]
fn a_bad_length_or_a_block_past_the_top_is_refused() {
    let o = object(0x1000, &[(TRAILER, &[])]);
    assert_eq!(read(&o, 0x1000, BASE + o.len() as u64), Err(CarryError::BadLength));
    let mut o = object(0x1000, &[(TRAILER, &[1; 8])]);
    o[0x1008..0x1010].copy_from_slice(&(MAX_BLOCK + 1).to_le_bytes());
    assert_eq!(read(&o, 0x1000, BASE + o.len() as u64), Err(CarryError::BadLength));
    let o = object(0x1000, &[(TRAILER, &[1; 64])]);
    assert_eq!(read(&o, 0x1000, BASE + o.len() as u64 - 1), Err(CarryError::PastLoaded));
}

#[test]
fn blocks_out_of_order_are_not_taken() {
    let o = object(0x1000, &[(RECORD, &[2; 8]), (TRAILER, &[1; 8])]);
    let e = read(&o, 0x1000, BASE + o.len() as u64).unwrap();
    assert_eq!((e.trailer, e.record.map(|r| r.1)), (None, Some(8)));
    assert!(e.end < BASE + o.len() as u64, "the boot object refuses what follows");
}
