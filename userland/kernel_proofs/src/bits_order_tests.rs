// NONOS Operating System (AGPL-3.0-or-later)
//! `bits_to_caps` walks the 64 mask bits; it lists exactly what selecting
//! from `Capability::all` lists, in the same order.

use crate::capabilities::{bit_of, bits, Capability};

fn xorshift(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn bits_to_caps_lists_the_set_bits_in_table_order() {
    for seed in 1..50_000u64 {
        let mut s = seed;
        let token = xorshift(&mut s);
        let want: Vec<Capability> =
            Capability::all().iter().copied().filter(|c| token & bit_of(*c) != 0).collect();
        assert_eq!(bits::bits_to_caps(token), want);
    }
    for &cap in Capability::all() {
        assert_eq!(bits::bits_to_caps(bit_of(cap)), [cap]);
    }
}
