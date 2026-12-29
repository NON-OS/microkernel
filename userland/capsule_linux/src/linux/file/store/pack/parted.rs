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

//! A package laid down in several packs (nonos_linux_pack split.rs),
//! loaded for a run only as the whole its record names (parts.rs): the
//! record held to the trailer this machine minted over it, each part to its
//! own trailer and to its place in the record. A part missing, swapped, out
//! of its place or there twice, or no record at all, as when an install
//! stopped half way, loads none of the package.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_libc::mk_local_verify;
use nonos_linux_pack::parts::{whole, Part};

use super::load::load as load_pack;
use super::paths::{parts_path, trailer_of};
use super::table::Loaded;
use crate::linux::file::family::Family;

/// The most a record is: the most parts, each a digest and a length.
const MAX_RECORD: u32 = 16 << 10;
const MAX_TRAILER: u32 = 4096;

/// Every part of `package`, `parts` each its number and store name, when
/// they are the whole its record names; why not, when they are not.
pub fn load(
    pid: u32,
    family: Family,
    package: &[u8],
    parts: &[(usize, &[u8])],
) -> Result<Vec<Loaded>, &'static str> {
    let at = parts_path(family, package);
    let record =
        vfs::read_file(pid, &at, MAX_RECORD).map_err(|_| "its parts are named by no record")?;
    let trailer = vfs::read_file(pid, &trailer_of(&at), MAX_TRAILER)?;
    if !mk_local_verify(&record, 0, &trailer) {
        return Err("the record of its parts is not this machine's");
    }
    let mut loaded = Vec::with_capacity(parts.len());
    let mut found: Vec<(usize, Part)> = Vec::with_capacity(parts.len());
    for (n, path) in parts {
        let pack = load_pack(pid, path)?;
        found.push((*n, pack.part));
        loaded.push(pack);
    }
    match whole(&record, package, &found) {
        true => Ok(loaded),
        false => Err("a part is missing, out of its place or not its own"),
    }
}
