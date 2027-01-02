// NONOS Operating System (AGPL-3.0-or-later)
//! What one entry of the tables lets through, and which registers belong to
//! which stream.

use crate::dart::pte::{self, Access};
use crate::dart::regs::*;

const PA: u64 = 0x9_0000_0000;

#[test]
fn a_page_lets_through_what_it_was_given_for_and_no_more() {
    for bits in 1..8u8 {
        let a = Access { read: bits & 1 != 0, write: bits & 2 != 0, cached: bits & 4 != 0 };
        let e = pte::page(PA, a);
        match a.read || a.write {
            true => assert_eq!(pte::access(e.unwrap()), a),
            false => assert_eq!(e, None),
        }
    }
}

/// Linux, drivers/iommu/io-pgtable-dart.c: APPLE_DART2_PTE_PROT_NO_CACHE is
/// bit 1, NO_WRITE bit 2 and NO_READ bit 3.
#[test]
fn the_bits_of_an_entry_are_those_linux_writes() {
    let entry = |read, write, cached| pte::page(PA, Access { read, write, cached });
    assert_eq!(entry(true, true, true), Some(0x000f_ff00_9000_0001));
    assert_eq!(entry(true, true, false), Some(0x000f_ff00_9000_0003));
    assert_eq!(entry(true, false, true), Some(0x000f_ff00_9000_0005));
    assert_eq!(entry(false, true, true), Some(0x000f_ff00_9000_0009));
    assert_eq!(pte::table(PA), Some(0x9000_0001));
}

#[test]
fn each_stream_has_registers_of_its_own_and_is_known_by_them() {
    for sid in 0..=u8::MAX {
        assert_eq!(stream_of(tcr(sid)), Some((true, sid)));
        assert_eq!(stream_of(ttbr(sid)), Some((false, sid)));
    }
    let words: Vec<u64> = (0..8).map(|w| enable_word(w).offset()).collect();
    assert_eq!(words, [0xc00, 0xc04, 0xc08, 0xc0c, 0xc10, 0xc14, 0xc18, 0xc1c]);
    assert!(words.iter().all(|&o| (0..=255).all(|s| o != tcr(s).offset())));
}
