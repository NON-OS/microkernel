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

//! The packs this family reads, of the closure of the running program when it
//! keeps one (running.rs), each loaded once: its index held to the format,
//! its trailer verified as those of this machine, its store handle kept open for the
//! run, the hold of the run: the store replaces no pack another process holds open.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

use nonos_app_skeleton::clients::vfs::{self, VfsStream};
use nonos_libc::mk_getpid;
use nonos_linux_pack::Index;

use super::load::load;
use super::paths::{family_dir, part_of};
use crate::linux::file::family::{chosen, Family};

pub struct Loaded {
    pub index: Index<'static>,
    pub stream: VfsStream,
    /// What the pack is as a part names it: its index's BLAKE3, its length.
    pub part: nonos_linux_pack::parts::Part,
}

struct Table(RefCell<Option<(Family, Vec<Loaded>)>>);
// SAFETY: the serve loop is the only thread that reads the files of a guest.
unsafe impl Sync for Table {}

static TABLE: Table = Table(RefCell::new(None));
pub static LOADS: AtomicU64 = AtomicU64::new(0);

/// `f` over the packs of the chosen family, loaded on first use, and anew for another.
pub fn with<R>(f: impl FnOnce(&mut [Loaded]) -> R) -> R {
    let (mut table, family) = (TABLE.0.borrow_mut(), chosen());
    if table.as_ref().is_some_and(|(of, _)| *of != family) {
        *table = None;
    }
    f(&mut table.get_or_insert_with(|| (family, load_all(family))).1)
}

/// Drop every pack this process holds, so the next read loads what is there.
pub fn forget() {
    LOADS.fetch_add(1, Relaxed);
    *TABLE.0.borrow_mut() = None;
}

fn load_all(family: Family) -> Vec<Loaded> {
    let pid = mk_getpid();
    let names = vfs::list_paths(pid, &family_dir(family)).unwrap_or_default();
    let packs = names.iter().map(|n| n.as_bytes()).filter(|n| super::running::loads(family, n));
    let (mut loaded, mut refused) = (Vec::new(), Vec::new());
    let mut parted: BTreeMap<&[u8], Vec<(usize, &[u8])>> = BTreeMap::new();
    for path in packs {
        if let Some((package, n)) = part_of(family, path) {
            parted.entry(package).or_default().push((n, path));
            continue;
        }
        match load(pid, path) {
            Ok(pack) => loaded.push(pack),
            Err(why) => refused.push((path, why)),
        }
    }
    // A package in parts serves only as the whole its record names.
    for (package, parts) in parted {
        match super::parted::load(pid, family, package, &parts) {
            Ok(packs) => loaded.extend(packs),
            Err(why) => refused.push((parts[0].1, why)),
        }
    }
    for line in super::refused::lines(&refused) {
        let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
    }
    loaded
}
