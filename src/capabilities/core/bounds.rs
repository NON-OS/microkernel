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

//! The premises the Lean refinement of `step` assumes of the machine and
//! the tables (Formal: step_good, step_refines_good, fresh_good, under Good
//! = CoreInv, rows <= 4096, tables <= 2^32, ClassesNamed, on a 64-bit
//! usize), checked here when the kernel compiles, so a build where one
//! fails is no build.

use super::types::{Pid, SLOTS};

/// The refinement is stated over a 64-bit usize.
const _: () = assert!(usize::BITS >= 64);

/// Every slot of every table, twice over (a slot and its link), and two
/// more, counts in a usize: SLOTS rows in each of at most 2^32 tables.
const _: () = assert!((SLOTS as u128) * (1u128 << 32) * 2 + 2 <= usize::MAX as u128);

/// A table is found by its pid, and `life::open` grows the tables to
/// pid + 1: a u32 pid bounds them at 2^32.
const _: () = assert!(Pid::BITS == 32);
const _: () = assert!((Pid::MAX as u128) + 1 == 1u128 << 32);

/// The rows of each table: `Table::new` clamps to SLOTS, the 4096 of the model.
const _: () = assert!(SLOTS == 4096);
