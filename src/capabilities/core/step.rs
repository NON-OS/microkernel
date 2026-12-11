// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.


//! The one entry of the capability core. It takes the tables and the step clock
//! by reference and nothing else: no lock, no allocation, no atomic, every
//! loop bounded by the tables. A refused call changes nothing.

use super::derive::derive;
use super::relink::{delete, move_cap};
use super::revoke::revoke;
use super::slot::live;
use super::types::{Call, CapError, Pid, Table};

/// Carry out `call` for the process whose table is `tables[caller]`.
pub fn step(tables: &mut [Table], clock: &mut u64, caller: Pid, call: Call) -> Result<(), CapError> {
    if !live(tables, caller) {
        return Err(CapError::NoCaller);
    }
    match call {
        Call::Copy { src, dst, rights } => derive(tables, clock, caller, src, dst, rights, None),
        Call::Mint { src, dst, rights, badge } => {
            derive(tables, clock, caller, src, dst, rights, Some(badge))
        }
        Call::Move { src, dst } => move_cap(tables, clock, caller, src, dst),
        Call::Delete { slot } => delete(tables, clock, caller, slot),
        Call::Revoke { slot } => revoke(tables, clock, caller, slot),
    }
}
