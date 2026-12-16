// NONOS Operating System (AGPL-3.0-or-later)
//! The riscv64 entry format against the rules of the Privileged Architecture, for
//! every subset of the neutral flags and addresses across the width of the PPN.

use super::flags::*;
use super::riscv64::*;

const NEUTRAL: [u64; 11] = [
    PRESENT,
    WRITABLE,
    USER,
    WRITE_THROUGH,
    NO_CACHE,
    ACCESSED,
    DIRTY,
    HUGE,
    GLOBAL,
    DEVICE,
    NO_EXECUTE,
];
const V: u64 = 1;
const R: u64 = 2;
const W: u64 = 4;
const X: u64 = 8;
const U: u64 = 16;
const G: u64 = 32;
const A: u64 = 64;
const D: u64 = 128;

fn addresses() -> Vec<u64> {
    let mut v = vec![0, 0x1000, 0x8020_0000, 0x4000_0000, (1u64 << 56) - 0x1000];
    v.extend((12..56).map(|b| 1u64 << b));
    v
}

#[test]
fn every_subset_of_the_neutral_flags() {
    for set in 0..1u32 << NEUTRAL.len() {
        let f: u64 =
            NEUTRAL.iter().enumerate().filter(|(i, _)| set >> i & 1 == 1).map(|(_, b)| b).sum();
        for pa in addresses() {
            let e = leaf(pa, f);
            if f & PRESENT == 0 {
                assert_eq!(e, 0, "an absent leaf is the empty entry");
                continue;
            }
            assert_eq!(e & (V | R | A | D), V | R | A | D, "valid, readable, A and D set");
            assert_eq!(e & W != 0, f & WRITABLE != 0);
            assert_eq!(e & X != 0, f & NO_EXECUTE == 0);
            assert_eq!(e & U != 0, f & USER != 0);
            assert_eq!(e & G != 0, f & GLOBAL != 0);
            assert_eq!(e & (0x3FF << 54), 0, "bits 63:54 stay clear, Svpbmt's among them");
            assert_eq!(e & (3 << 8), 0, "RSW is left to software");
            assert_eq!(address(e), pa & !0xFFF, "{pa:#x}");
            assert!(is_present(e) && is_block(e));
            assert_eq!(is_writable(e), f & WRITABLE != 0);
            assert_eq!(is_executable(e), f & NO_EXECUTE == 0);
            assert_eq!(is_user(e), f & USER != 0);
            assert!(e & (W | R) != W, "write without read is reserved");
        }
    }
}

#[test]
fn a_table_entry_is_valid_with_no_permission_bits() {
    for pa in addresses() {
        for user in [false, true] {
            let e = table(pa, user);
            assert_eq!(e & 0x3FF, V, "only V: R, W, X, U, A and D are clear in a pointer");
            assert_eq!(address(e), pa & !0xFFF);
            assert!(is_present(e) && !is_block(e) && table_grants_user(e));
            assert!(!is_writable(e) && !is_executable(e) && !is_user(e));
        }
    }
}

#[test]
fn every_low_byte_reads_as_the_spec_says() {
    for low in 0..=0xFFu64 {
        let e = (0x0008_0200_u64 << 10) | low;
        let valid = low & V != 0;
        let is_leaf = valid && low & (R | W | X) != 0;
        assert_eq!(is_present(e), valid);
        assert_eq!(is_block(e), is_leaf);
        assert_eq!(is_writable(e), is_leaf && low & W != 0);
        assert_eq!(is_executable(e), is_leaf && low & X != 0);
        assert_eq!(is_user(e), is_leaf && low & U != 0);
        assert_eq!(table_grants_user(e), valid && !is_leaf);
        assert_eq!(address(e), 0x8020_0000);
    }
}
