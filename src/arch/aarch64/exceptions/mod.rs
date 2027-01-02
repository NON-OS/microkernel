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

//! AArch64 exception handling: the saved frame, the vector handlers, ESR_EL1
//! decoding, VBAR_EL1 install and check, and the generic trap contract.

pub mod contract;
mod early_walk;
pub mod frame;
pub mod handlers;
pub mod install;
mod overflow_stack;
pub mod syndrome;
pub(crate) mod terminal;
pub mod verify;

pub(crate) use early_walk::say_run_again;
pub use frame::ExceptionFrame;
pub use install::install_vbar_el1;
pub use syndrome::{decode_esr, ExceptionClass};
pub use verify::vectors_installed;
