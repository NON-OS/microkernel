// NONOS Operating System (AGPL-3.0-or-later)
//! The stage's identity map for an M5's RAM, 24 GiB from 1 TiB: every
//! gigabyte of RAM Normal and executable, every other gigabyte Device and
//! never executed, each mapped to itself; level 0 reaching the slots RAM
//! needs and no further; RAM off a gigabyte or past the tables refused; and
//! TCR_EL2 in each layout E2H selects, with the M5's address range.

use crate::mmu::*;

const BASE: u64 = 0x100_0000_0000;
const SIZE: u64 = 24 << 30;

fn tables() -> (Box<[u64; ENTRIES]>, Box<[[u64; ENTRIES]; SLOTS]>) {
    (Box::new([0; ENTRIES]), Box::new([[0; ENTRIES]; SLOTS]))
}

const fn l1_pa(i: usize) -> u64 {
    0x100_0010_0000 + (i as u64) * 0x1000
}

mod ram;
mod tcr;
