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

//! What the store holds below a shared directory, asked once a pack load: only
//! an install writes the shared tree, so outside one a listing holds until the
//! packs load again (missing.rs). A name missed had cost a stat and a listing.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::{cell::RefCell, sync::atomic::Ordering::Relaxed};

use nonos_app_skeleton::clients::vfs;
use nonos_libc::mk_getpid;

use super::super::root::Key;
use super::{bytes::Fail, pack::LOADS};

/* No fewer names than MOST_NAMES fill a listing's 64 KiB reply: a kept one is whole. */
const MOST_DIRS: usize = 256;
const MOST_NAMES: usize = 128;

type Kept = BTreeMap<Vec<u8>, Option<Vec<String>>>;
struct Listed(RefCell<(u64, Kept)>);
// SAFETY: the serve loop is the only thread that looks names up.
unsafe impl Sync for Listed {}
static LISTED: Listed = Listed(RefCell::new((0, BTreeMap::new())));

/// The store's answer for `at`, or its miss when a listing shows nothing there.
pub fn ask<T>(at: &Key, ask: fn(u32, &[u8]) -> Result<T, Fail>) -> Result<T, Fail> {
    match holds(at) {
        Some(false) => Err("vfs stat failed"),
        _ => ask(mk_getpid(), at.as_bytes()),
    }
}

/// The store's names below `at`.
pub fn below(at: &Key) -> Result<Vec<String>, Fail> {
    match holds(at) {
        Some(false) => Ok(Vec::new()),
        _ => vfs::list_paths_why(mk_getpid(), at.as_bytes()).map_err(|e| match e {
            vfs::ListFail::Status(status) => super::list_fail::reason(status),
            vfs::ListFail::Local(why) => why,
        }),
    }
}

/* Whether the store holds `at` or a name below it, as its directory's listing says. */
fn holds(at: &Key) -> Option<bool> {
    let name = at.as_bytes();
    let shared = at.1 && !super::super::private::shared_writes_allowed();
    let cut = name.iter().rposition(|&b| b == b'/').filter(|&c| shared && c > at.2)?;
    let (dir, load) = (&name[..cut], LOADS.load(Relaxed));
    let mut kept = LISTED.0.borrow_mut();
    if kept.0 != load || (kept.1.len() >= MOST_DIRS && !kept.1.contains_key(dir)) {
        *kept = (load, BTreeMap::new());
    }
    let listing = || vfs::list_paths(mk_getpid(), dir).ok().filter(|n| n.len() <= MOST_NAMES);
    let names = kept.1.entry(dir.to_vec()).or_insert_with(listing).as_ref()?;
    Some(names.iter().map(String::as_bytes).any(|k| at_or_below(k, name)))
}

fn at_or_below(key: &[u8], name: &[u8]) -> bool {
    key.strip_prefix(name).is_some_and(|rest| rest.is_empty() || rest[0] == b'/')
}
