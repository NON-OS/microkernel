// NONOS Operating System (AGPL-3.0-or-later)
//! Block placement from the top address: rounding to a block, starting at
//! RAM, stepping past ranges in use, and refusing when RAM ends too soon.

use super::*;

#[test]
fn places_on_the_first_block_from_top() {
    let p = place(&layout(), TOP, RAM, RAM_END, &[]).unwrap();
    assert_eq!(p.block, TOP);
    assert_eq!(p.block % BLOCK, 0);
    assert_eq!(p.load, TOP + TEXT);
    assert_eq!(p.entry, p.load);
    assert_eq!(p.end, p.load + 0x6100);
}

#[test]
fn rounds_top_up_to_a_block() {
    let p = place(&layout(), TOP + 1, RAM, RAM_END, &[]).unwrap();
    assert_eq!(p.block, TOP + BLOCK);
}

#[test]
fn starts_at_ram_when_top_is_below_it() {
    let p = place(&layout(), 0, RAM, RAM_END, &[]).unwrap();
    assert_eq!(p.block, RAM);
}

#[test]
fn steps_past_everything_in_use() {
    // A range on the first byte of the block, one on the footprint last, one
    // from inside the footprint into the next block: each pushes the block
    // past it.
    let l = layout();
    for avoid in [(TOP, 1), (TOP + TEXT + 0x6100 - 1, 1), (TOP + TEXT + 0x6000, BLOCK)] {
        let p = place(&l, TOP, RAM, RAM_END, &[avoid]).unwrap();
        assert!(p.block >= avoid.0 + avoid.1, "{avoid:x?} -> {:#x}", p.block);
        assert_eq!(p.block % BLOCK, 0);
        assert!(p.end <= avoid.0 || p.block >= avoid.0 + avoid.1);
    }
}

#[test]
fn a_range_in_the_blocks_unused_tail_does_not_move_it() {
    let p = place(&layout(), TOP, RAM, RAM_END, &[(TOP + BLOCK - 1, 2)]).unwrap();
    assert_eq!(p.block, TOP);
}

#[test]
fn a_range_just_past_the_footprint_does_not_move_it() {
    let p = place(&layout(), TOP, RAM, RAM_END, &[(TOP + TEXT + 0x6100, 0x1000)]).unwrap();
    assert_eq!(p.block, TOP);
}

#[test]
fn empty_ranges_are_ignored() {
    let p = place(&layout(), TOP, RAM, RAM_END, &[(TOP, 0)]).unwrap();
    assert_eq!(p.block, TOP);
}

#[test]
fn steps_past_a_chain_of_ranges_in_any_order() {
    let ranges = [(TOP + 2 * BLOCK, BLOCK), (TOP, BLOCK), (TOP + BLOCK, BLOCK)];
    let p = place(&layout(), TOP, RAM, RAM_END, &ranges).unwrap();
    assert_eq!(p.block, TOP + 3 * BLOCK);
    for (b, l) in ranges {
        assert!(p.end <= b || p.block >= b + l);
    }
}

#[test]
fn refuses_when_ram_ends_inside_the_footprint() {
    let l = layout();
    let need = TOP + TEXT + 0x6100;
    assert!(place(&l, TOP, RAM, need, &[]).is_some());
    assert!(place(&l, TOP, RAM, need - 1, &[]).is_none());
}
