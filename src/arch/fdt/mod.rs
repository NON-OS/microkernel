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

//! The flattened device tree parser: header, layout and structure checks,
//! node and property access, interrupt decoding, reservations and finders.

pub mod chosen;
pub mod endian;
pub mod error;
pub mod find;
pub mod header;
pub mod irq;
pub mod layout;
pub mod limits;
pub mod node;
pub mod parser;
pub mod property;
mod raw;
mod reserved;
pub mod reserved_set;
mod rsvmap;
pub mod strings;
pub mod tokens;
mod validate;
pub mod walker;

pub use error::FdtError;
pub use node::{Cells, DmaWindow, NodeRef};
pub use parser::Fdt;
pub use property::Property;
