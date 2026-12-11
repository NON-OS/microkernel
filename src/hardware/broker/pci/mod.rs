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

//! Broker PCI config access: declares the allowlist, command rules,
//! ownership and quirk modules and re-exports `read`, `write` and their
//! request types.

pub mod allowlist;
mod apply;
mod change;
mod command;
mod command_bits;
pub(crate) mod command_rule;
mod companion;
mod ident_read;
pub mod ownership;
pub(crate) mod quirk_bits;
mod read;
mod types;
mod write;

pub use read::read;
pub use types::{PciReadError, PciReadRequest, PciWriteError, PciWriteRequest, WriteAction};
pub use write::write;
