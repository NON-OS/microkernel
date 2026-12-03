// NONOS Operating System (AGPL-3.0-or-later)
//! The writes that start a core, worked out for an M5: RVBAR at the core's
//! implementation registers unless iBoot locked it to the entry already, then
//! the system bit and the cluster's start bit at the power manager's window
//! plus 0x34000. A locked RVBAR elsewhere, a misaligned entry, an unknown
//! SoC and a second die are refused before anything is written.

use crate::adt::Adt;
use crate::machine::{self, Machine};
use crate::start::*;

const ENTRY: u64 = 0x100_0000_0000 + 0x4000;
const START: u64 = 0x3_8070_0000 + 0x3_4000;

fn m5() -> Machine {
    machine::read(&Adt::new(&crate::fixture::m5()).unwrap()).unwrap()
}

mod plans;
mod real_machine;
