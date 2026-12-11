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

//! User memory access: validation, byte, value and string copies, plain
//! value rules, buffers and the page-table walk that translates user
//! addresses for reads and writes.

mod buffer;
mod bytes;
mod copy;
mod direct;
mod error;
mod policy;
mod string;
mod string_scan;
mod validate;
mod value;
mod value_rules;
mod walk;

pub(crate) use buffer::take_buffer;
pub use bytes::*;
pub use copy::*;
pub use error::*;
pub use string::*;
pub use validate::*;
pub use value::*;
pub use value_rules::Plain;
