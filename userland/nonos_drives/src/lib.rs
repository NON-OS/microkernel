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

//! The plugged-in USB stick as the drive service holds it and Files shows
//! it. The kernel's calls for the stick sit behind `Stick`, so the same
//! rules run in the capsule and in the host tests.
//!
//! A stick is looked for twice a second (`watch`). One that appears, or
//! that the kernel now serves as another medium, is looked at before
//! anything else reads it (`nonos_foreign_fs::look::look`) and shown by its
//! label and size. What may be written is decided once, there: nothing on
//! a stick of a format not read here, or whose volume does not read, or of
//! a format read only, or when the kernel grants this service no writes
//! (`access`). Eject stops every write, has the stick put down what it
//! holds, and only then says it is safe to remove (`eject`).

#![no_std]

extern crate alloc;

pub mod access;
pub mod eject;
pub mod size;
pub mod stick;
pub mod watch;
pub mod wire;
pub mod words;

pub use access::{Access, ReadOnly};
pub use eject::EjectState;
pub use stick::{Stat, Stick, StickError};
pub use watch::{Shown, Watch, POLL_MS};
