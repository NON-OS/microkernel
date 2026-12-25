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

use nonos_app_skeleton::clients::vfs::read_file;
use nonos_libc::mk_getpid;

use super::disk::{replace, Disk, Said, Vfs};
use super::favorites::Favorites;
use super::listing_state::read_until_silent;
use super::prefs::Prefs;
use super::state::State;
use super::tags::TagMap;
#[path = "whole.rs"]
mod whole;
use whole::{ask, whole};

// Reserved sidecar namespace. The leading dot keeps the manager's own
// key/value blobs out of the tree the user browses.
pub(super) const TAGS_KEY: &[u8] = b"/.files/tags";
pub(super) const FAVORITES_KEY: &[u8] = b"/.files/favorites";
pub(super) const PREFS_KEY: &[u8] = b"/.files/prefs";

// Every blob is bounded by its own type, so this is only the ceiling past
// which a file is refused (`whole`), never cut and saved back cut.
const BLOB_MAX: u32 = 256 * 1024;

/// Restore the persisted sidecar state. Runs before the first refresh, so the
/// pid is resolved the same authoritative way rather than assuming
/// `owner_pid` is already filled in. A key that does not exist yet is the
/// normal first-run case, not an error: each type falls back to its default.
/// Read the tags, favourites and preferences, stopping at the first file the
/// store does not answer for (listing_state::read_until_silent). True when it
/// went silent: the files are read again before the next listing.
pub fn load_meta(state: &mut State) -> bool {
    if state.owner_pid == 0 {
        state.owner_pid = mk_getpid();
    }
    let pid = state.owner_pid;
    let keys = [TAGS_KEY, FAVORITES_KEY, PREFS_KEY];
    let read = |key: &'static [u8]| whole(read_file(pid, key, ask(BLOB_MAX)), BLOB_MAX);
    let silent = read_until_silent(&keys, read, |key, buf| match key {
        TAGS_KEY => state.tags = TagMap::from_blob(&buf),
        FAVORITES_KEY => state.favorites = Favorites::from_blob(&buf),
        _ => state.prefs = Prefs::from_blob(&buf),
    });
    state.view = state.prefs.view;
    state.sort_mode = state.prefs.sort;
    state.meta_loaded = !silent;
    silent
}

/// Write the sidecar state back. A failed write leaves the in-memory state
/// authoritative for the session rather than taking down the action that
/// produced it; a disk that is full or served read only is said, since what
/// was just changed will not be there at the next open.
pub fn save_meta(state: &mut State) {
    if let Err(e) = save_on(&mut Vfs(state.owner_pid), state) {
        if super::full_words::no_space(e) || super::full_words::read_only(e) {
            state.status = super::full_words::said(e);
        }
    }
}

/// Write the tags, favourites and preferences to `disk`, each one whole
/// (disk.rs, `replace`): a disk that fills leaves every file as it was.
/// The first refusal, when there is one; every file is still tried.
pub fn save_on(disk: &mut impl Disk, state: &State) -> Said {
    if !state.meta_loaded {
        return Ok(());
    }
    let blobs = [
        (TAGS_KEY, state.tags.to_blob()),
        (FAVORITES_KEY, state.favorites.to_blob()),
        (PREFS_KEY, state.prefs.to_blob()),
    ];
    let mut first = Ok(());
    for (key, blob) in &blobs {
        let done = replace(disk, key, blob);
        if first.is_ok() {
            first = done;
        }
    }
    first
}
