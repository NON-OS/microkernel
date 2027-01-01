// NONOS Operating System (AGPL-3.0-or-later)
//! The machine as the stage reads it from an M5-shaped tree: RAM, the AIC
//! and its event register, the power manager, the UART, each core's MPIDR
//! and implementation registers and which one is booting; and a tree that
//! lacks any of what booting needs refused by what it lacks.

use crate::adt::{Adt, AdtError};
use crate::fixture::*;
use crate::machine::{self, MachineError};

fn read(tree: &N) -> Result<machine::Machine, MachineError> {
    let blob = bytes(tree);
    let adt = Adt::new(&blob).unwrap();
    machine::read(&adt)
}

mod cores;
mod m5;
mod steps;
mod windows;
