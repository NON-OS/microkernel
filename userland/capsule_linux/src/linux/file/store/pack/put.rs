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

//! A pack put in and taken out through the store (swap.rs says the order).
//! This process's own hold is let go first, so it is never the one in the
//! way, and after, so the next read loads what is there now.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_libc::mk_getpid;

use super::paths::{family_dir, pack_path, part_of, part_path, parts_path, trailer_of};
use super::shelf::Held;
use super::store_shelf::Store;
use super::swap::{swap, take, take_all};
use super::swap_head::in_place;
use super::table::forget;
use crate::linux::file::family::Family;

/// `pack` in as `family`'s pack of `package`, `head` its header and index
/// (swap_head.rs: a held pack naming the same files is in place already).
pub fn put(
    family: Family,
    package: &str,
    pack: &[u8],
    head: usize,
    trailer: &[u8],
) -> Result<(), Held> {
    put_at(&pack_path(family, package), pack, head, trailer)
}

/// Part `n` (from 1) of `package` laid down in several packs, as `put`
/// puts a pack. No part is served until the record that names them all is
/// in (`put_parts_record`).
pub fn put_part(
    family: Family,
    package: &str,
    n: usize,
    pack: &[u8],
    head: usize,
    trailer: &[u8],
) -> Result<(), Held> {
    put_at(&part_path(family, package, n), pack, head, trailer)
}

fn put_at(at: &[u8], pack: &[u8], head: usize, trailer: &[u8]) -> Result<(), Held> {
    forget();
    let mut store = Store(mk_getpid());
    let put = swap(&mut store, at, pack, trailer);
    let put = put.or_else(|why| in_place(&mut store, at, pack, head, why));
    forget();
    put
}

/// The record naming every part of `package`, and the trailer minted over
/// it: the trailer first, so the record, once there, is the one it is for.
pub fn put_parts_record(
    family: Family,
    package: &str,
    record: &[u8],
    trailer: &[u8],
) -> Result<(), Held> {
    let (pid, at) = (mk_getpid(), parts_path(family, package.as_bytes()));
    let wrote = |path: &[u8], bytes: &[u8]| match vfs::write_file(pid, path, bytes) {
        Ok(()) => Ok(()),
        Err("no space left") => Err(Held::Full),
        Err(_) => Err(Held::Unwritten),
    };
    forget();
    let put = wrote(&trailer_of(&at), trailer).and_then(|()| wrote(&at, record));
    forget();
    put
}

/// `family`'s pack of `package` out, and every part of it with the record
/// that names them, the record first so no part is served once any goes;
/// another family's of the same name stays.
pub fn remove(family: Family, package: &str) -> Result<(), Held> {
    forget();
    let mut store = Store(mk_getpid());
    let record = parts_path(family, package.as_bytes());
    let out = take_all(&mut store, &record, &parts(family, package))
        .and_then(|()| take(&mut store, &pack_path(family, package)));
    forget();
    out
}

/// Every part of `package` out, with the record that names them, and its
/// one pack left: a package that now fits one pack is never served beside
/// the parts of what it was before.
pub fn drop_parts(family: Family, package: &str) -> Result<(), Held> {
    forget();
    let mut store = Store(mk_getpid());
    let record = parts_path(family, package.as_bytes());
    let out = take_all(&mut store, &record, &parts(family, package));
    forget();
    out
}

/// The store names of every part of `package` there is.
fn parts(family: Family, package: &str) -> Vec<Vec<u8>> {
    let names = vfs::list_paths(mk_getpid(), &family_dir(family)).unwrap_or_default();
    let mine = |n: &&alloc::string::String| {
        part_of(family, n.as_bytes()).is_some_and(|(p, _)| p == package.as_bytes())
    };
    names.iter().filter(mine).map(|n| n.as_bytes().to_vec()).collect()
}
