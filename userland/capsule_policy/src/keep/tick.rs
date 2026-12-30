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

//! Writing the settings record between requests, once changes are quiet.

use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use nonos_libc::mk_uptime_ms;
use nonos_policy_proto::Field;

use super::write_steps::written_after;
use crate::store::get_bool;
use crate::store::state::CHANGES;

/// How long the store must be still before the record is written, so a
/// slider dragged across its range is one write, not one per step.
const QUIET_MS: u64 = 1_000;
/// How long a write that failed waits before the next try.
///
/// By design a change made in the last QUIET_MS, or while a failed write
/// waits out RETRY_MS, is not on the disk yet: if policy restarts then, it
/// starts from the record as last written (restore/). Power Off does not
/// wait for it: it asks `now` first. Writing on every
/// change would close that window at the cost of a write per step of a
/// slider, and a store whose write fails would be asked again every pass.
const RETRY_MS: u64 = 5_000;
/// The change count the record on disk holds.
static WRITTEN: AtomicU32 = AtomicU32::new(0);
/// The change count last seen, and when it was first seen.
static SEEN: AtomicU32 = AtomicU32::new(0);
static SEEN_AT: AtomicU64 = AtomicU64::new(0);
static NOT_BEFORE: AtomicU64 = AtomicU64::new(0);

/// The store as it stands is what the record holds.
pub fn written_now() {
    let c = CHANGES.load(Ordering::Relaxed);
    WRITTEN.store(c, Ordering::Relaxed);
    SEEN.store(c, Ordering::Relaxed);
}

pub fn tick() {
    if !crate::restore::settled() {
        return;
    }
    let c = CHANGES.load(Ordering::Relaxed);
    if c == WRITTEN.load(Ordering::Relaxed) {
        return;
    }
    let now = mk_uptime_ms().max(0) as u64;
    if c != SEEN.swap(c, Ordering::Relaxed) {
        SEEN_AT.store(now, Ordering::Relaxed);
        return;
    }
    let quiet = now >= SEEN_AT.load(Ordering::Relaxed).saturating_add(QUIET_MS);
    if !quiet || now < NOT_BEFORE.load(Ordering::Relaxed) {
        return;
    }
    let _ = write(c, now);
}

/// Write the changes not yet on the disk at once, without waiting for them
/// to go quiet or for the retry after a failed write: Power Off asks it. True when
/// the disk holds every change, or this boot keeps nothing.
pub fn now() -> bool {
    if !crate::restore::settled() {
        return false;
    }
    let c = CHANGES.load(Ordering::Relaxed);
    if c == WRITTEN.load(Ordering::Relaxed) {
        return true;
    }
    SEEN.store(c, Ordering::Relaxed);
    write(c, mk_uptime_ms().max(0) as u64)
}

/// Keep the store as change count `c` holds it: whether the disk holds it.
fn write(c: u32, now: u64) -> bool {
    // An amnesic boot keeps nothing; the count is taken as written, so
    // turning Persistent on later writes on the next change.
    if get_bool::get(Field::Persistent) != Some(true) {
        WRITTEN.store(c, Ordering::Relaxed);
        return true;
    }
    // Kept only once vfs has read all of the store, so the record is not
    // written beside entries it has yet to walk.
    if !crate::restore::store_whole() {
        NOT_BEFORE.store(now.saturating_add(QUIET_MS), Ordering::Relaxed);
        return false;
    }
    let kept = super::attempt::once();
    WRITTEN.store(written_after(WRITTEN.load(Ordering::Relaxed), c, kept), Ordering::Relaxed);
    if !kept {
        NOT_BEFORE.store(now.saturating_add(RETRY_MS), Ordering::Relaxed);
    }
    kept
}
