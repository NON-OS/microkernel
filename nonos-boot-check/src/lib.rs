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

//! The check a person runs of the boot of their own machine.
//!
//! The kernel and the loader each prove one statement: that their
//! measurement is enrolled under a root, at the boot epoch. This crate
//! builds that statement in words (`statement`), checks a trailer for it
//! with the very function the loader and the kernel gate call
//! (`nonos_boot_measure::gate`), cuts the kernel trailer out of a
//! `kernel.bin` the way the loader does (`image`), makes a copy with one
//! byte of the proof changed (`changed`), and writes and reads the one file
//! that carries a statement, its trailer and what the machine said about
//! itself (`export`). It proves nothing of its own and keeps no root.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod changed;
pub mod export;
pub mod image;
pub mod statement;

#[cfg(test)]
mod tests;

pub use nonos_boot_measure::gate::BootError;
pub use statement::{check, Slot, Statement};
