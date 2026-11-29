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

//! Names in the shared tree known to be missing, for the run of one load of
//! the packs. A toolkit asks for the same missing names again and again, an
//! icon in every size and context of a theme each time it is drawn, and each
//! miss had cost a store lookup and a listing. The shared tree holds what is
//! installed, which no guest writes, and an install reloads the packs, which
//! forgets every name kept here. A name is kept whole, never by a hash, so a
//! file is never taken for missing, and with the store's own answer.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::sync::atomic::Ordering::Relaxed;

use super::super::root::Key;
use super::bytes::Fail;
use super::pack::LOADS;

/// No more names than this are kept; past it, what is kept is let go.
const MOST: usize = 16384;

struct Missing(RefCell<(u64, BTreeMap<Vec<u8>, Fail>)>);
// SAFETY: the serve loop is the only thread that reads a guest's files.
unsafe impl Sync for Missing {}

static MISSING: Missing = Missing(RefCell::new((0, BTreeMap::new())));

/// `look`'s answer for `at`, but at once for a shared name known missing;
/// a shared name `look` does not find is kept as missing.
pub fn through<T>(at: &Key, look: impl FnOnce() -> Result<T, Fail>) -> Result<T, Fail> {
    /* An install writes the shared tree: a name it misses may be there next. */
    if super::super::private::shared_writes_allowed() {
        return look();
    }
    if let Some(why) = known(at) {
        return Err(why);
    }
    look().inspect_err(|&why| note(at, why))
}

fn known(at: &Key) -> Option<Fail> {
    let (load, names) = &*MISSING.0.borrow();
    match at.1 && *load == LOADS.load(Relaxed) {
        true => names.get(at.as_bytes()).copied(),
        false => None,
    }
}

fn note(at: &Key, why: Fail) {
    if !at.1 {
        return;
    }
    let (load, names) = &mut *MISSING.0.borrow_mut();
    let now = LOADS.load(Relaxed);
    if *load != now || names.len() >= MOST {
        (*load, *names) = (now, BTreeMap::new());
    }
    names.insert(at.as_bytes().to_vec(), why);
}
