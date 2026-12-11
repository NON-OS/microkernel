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

//! The names built from the index of a tier (tier.rs): the program the
//! personality ships for it and the run request that names that program.
//! Apart from tier.rs, which the extraction includes, because Aeneas does
//! not translate `alloc::format!`.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::tier::{LONGEST, TIERS};

/// The run request for tier `index`, as the personality reads it with
/// `mk_args`: `run`, the shipped program, and `cli`, which asks for the
/// terminal form of the program rather than its window. The question never
/// travels here; it goes to the stdin of the program.
pub(super) fn argv(index: u8) -> Option<Vec<String>> {
    Some(vec![String::from("run"), package(index)?, String::from("cli")])
}

/// The name the personality knows tier `index` by, its shipped program.
pub(super) fn package(index: u8) -> Option<String> {
    let entry = TIERS.get(usize::from(index))?;
    let len = entry.iter().position(|&b| b == 0).unwrap_or(LONGEST);
    Some(alloc::format!("qwen-{}", core::str::from_utf8(&entry[..len]).ok()?))
}
