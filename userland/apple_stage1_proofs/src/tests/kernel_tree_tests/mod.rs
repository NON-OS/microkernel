// NONOS Operating System (AGPL-3.0-or-later)
//! The tree the stage hands the kernel, read back by the kernel
//! finders from what `machine::read` took out of an M5-shaped ADT: RAM from
//! 1 TiB, the AIC3 and its event register, every core MPIDR and its own
//! spin-table slot, the tick on line 18, the stage pages reserved and the
//! console named.

use crate::adt::Adt;
use crate::arch::fdt::find::aic::{self, AicVersion};
use crate::arch::fdt::find::memory::{self, MemoryRange};
use crate::arch::fdt::find::{cpus, timer};
use crate::arch::fdt::parser::Fdt;
use crate::fixture::*;
use crate::kernel_tree::{self, Plan};
use crate::machine::{self, Machine};

pub(crate) const PLAN: Plan = Plan {
    reserved: (0x100_0000_0000, 0x40_0000),
    spin_table: 0x100_0010_0000,
    cuts: [0; 12],
    seed: [0; 32],
};

fn machine_of(blob: &[u8]) -> Machine {
    machine::read(&Adt::new(blob).unwrap()).unwrap()
}

fn tree_for(m: &Machine) -> Vec<u8> {
    let (mut out, mut strings) = (vec![0u8; 16384], vec![0u8; 1024]);
    let len = kernel_tree::write(m, &PLAN, &mut out, &mut strings).unwrap();
    out.truncate(len);
    out
}

mod edges;
mod machines;
