// NONOS Operating System (AGPL-3.0-or-later)
//! The blocks of the identity map cut finer for the Apple range bounds, and
//! the bounds still inside a block counted, so the stage says them.

use crate::mmu::GIB;
use crate::split_plan::{plan, BLOCK, FINE};

const RAM: u64 = 0x100_0000_0000;

#[test]
fn bounds_past_the_fine_tables_are_counted() {
    let cuts: Vec<u64> = (0..12).map(|i| RAM + i * BLOCK + 0x4000).collect();
    let p = plan(&cuts).unwrap();
    assert_eq!((p.count, p.left), (FINE, 12 - FINE));
    assert_eq!(p.blocks[FINE - 1], RAM + 5 * BLOCK);
    let p = plan(&cuts[..FINE]).unwrap();
    assert_eq!((p.count, p.left), (FINE, 0), "just as many as there are tables");
    // A table already there still takes a bound once they have run out.
    let p = plan(&[&cuts[..FINE], &[RAM + 0x8000]].concat()).unwrap();
    assert_eq!((p.count, p.left), (FINE, 0));
}

#[test]
fn a_bound_inside_another_gigabyte_is_counted() {
    let p = plan(&[RAM + 0x4000, RAM + GIB + 0x4000, RAM + 2 * GIB]).unwrap();
    assert_eq!((p.gib, p.count, p.left), (RAM, 1, 1), "one on a gigabyte crosses nothing");
    let p = plan(&[u64::MAX, RAM + 0x4000, 2 * RAM + 0x4000]).unwrap();
    assert_eq!((p.gib, p.count, p.left), (RAM, 1, 0), "one past the map is in no block");
}

#[test]
fn bounds_in_three_blocks_are_cut_as_they_were() {
    // The shape of an M5: every bound in the first gigabyte of its RAM.
    let blob = crate::fixture::m5();
    let m = crate::machine::read(&crate::adt::Adt::new(&blob).unwrap()).unwrap();
    let at = |offset: u64| m.dram_base + offset;
    let cuts = [at(0x4000), at(0x1f_c000), 0, 0, at(5 * BLOCK), at(7 * BLOCK + 0x4000)];
    let p = plan(&[&cuts[..], &[at(9 * BLOCK + 0x4000)]].concat()).unwrap();
    assert_eq!((p.gib, p.count, p.left), (m.dram_base, 3, 0));
    assert_eq!(p.blocks[..3], [at(0), at(7 * BLOCK), at(9 * BLOCK)]);
    assert_eq!(plan(&[0; 12]), None);
}

#[test]
fn a_range_that_ends_with_the_first_page_of_a_block_is_cut_there() {
    // A range names its first page and its last.
    let (first, last) = (RAM + 3 * BLOCK, RAM + 9 * BLOCK);
    let p = plan(&[first, last]).unwrap();
    assert_eq!((p.blocks[0], p.count, p.left), (last, 1, 0));
    let p = plan(&[first, RAM + GIB]).unwrap();
    assert_eq!((p.count, p.left), (0, 1), "nor is one that ends with a gigabyte's first page");
}
