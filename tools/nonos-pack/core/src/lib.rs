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

//! The no_std reader of the `.nonos` package format: `parse` splits a
//! package into its four sections and `check_trailer` checks the signature
//! the shape of the trailer. No keys and no signature checks live here.

#![no_std]

mod parse;
mod trailer;
mod types;

pub use parse::parse;
pub use trailer::check_trailer;
pub use types::{PkgErr, Sections, MAGIC};
