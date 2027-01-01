// NONOS Operating System (AGPL-3.0-or-later)
//! The RAM the stage maps Normal, and the arena and the kernel kept to it:
//! the last part of a gigabyte is mapped Device, where neither would run.

use crate::adt::Adt;
use crate::heap::place;
use crate::machine;
use crate::mmu::GIB;
use crate::normal_ram::Ram;

const RAM: u64 = 0x100_0000_0000;
const MIB: u64 = 1 << 20;
const ARENA: u64 = 64 * MIB;

fn normal(dram: (u64, u64), given: (u64, u64)) -> Option<(u64, u64)> {
    Ram { dram, given }.normal()
}

fn placeable(dram: (u64, u64), given: (u64, u64)) -> Option<(u64, u64)> {
    Ram { dram, given }.placeable()
}

#[test]
fn nothing_is_placed_in_the_last_part_of_a_gigabyte() {
    let (dram, given) = ((RAM, 4 * GIB), (RAM, 2 * GIB + 512 * MIB));
    assert_eq!(normal(dram, given), Some((RAM, RAM + 2 * GIB)));
    let (from, to) = placeable(dram, given).unwrap();
    let just = RAM + 2 * GIB - ARENA;
    assert_eq!(place(just, ARENA, from, to, &[]), Some(just), "ending where Normal does");
    assert_eq!(place(just + 1, ARENA, from, to, &[]), None, "an arena in Device memory");
}

#[test]
fn placing_stays_inside_both_the_ram_given_and_dram() {
    // Less than a gigabyte given: one is mapped, and only the RAM given used.
    let given = (RAM + 16 * MIB, 512 * MIB);
    assert_eq!(normal((RAM, GIB), given), Some((RAM, RAM + GIB)));
    assert_eq!(placeable((RAM, GIB), given), Some((given.0, given.0 + given.1)));
    // Given on past the end of DRAM, and from below its base.
    assert_eq!(placeable((RAM, GIB), (RAM, 2 * GIB)), Some((RAM, RAM + GIB)));
    assert_eq!(placeable((RAM, 4 * GIB), (RAM - GIB, 3 * GIB)), Some((RAM, RAM + 2 * GIB)));
    for (dram, given) in [((RAM, GIB), (RAM, u64::MAX)), ((u64::MAX - MIB, MIB), (RAM, GIB))] {
        assert_eq!((normal(dram, given), placeable(dram, given)), (None, None));
    }
}

#[test]
fn an_m5_places_as_it_did() {
    let blob = crate::fixture::m5();
    let m = machine::read(&Adt::new(&blob).unwrap()).unwrap();
    let dram = (m.dram_base, m.dram_size);
    assert_eq!(dram, (RAM, 24 * GIB));
    // iBoot gives less than all of DRAM, and its data ends low in it.
    let (given, top) = ((RAM + 0x4000, 23 * GIB + 700 * MIB), RAM + 80 * MIB);
    assert_eq!(normal(dram, given), Some((RAM, RAM + 23 * GIB)));
    let (from, to) = placeable(dram, given).unwrap();
    for len in [ARENA, 512 * MIB] {
        let before = place(top, len, given.0, given.0 + given.1, &[]);
        assert_eq!((place(top, len, from, to, &[]), before), (Some(top), Some(top)));
    }
}
