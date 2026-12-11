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

//! Exit statuses that outlive the process control block.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use spin::Mutex;

use super::reap_evict::{evictee, Kept};
use crate::process::core::Pid;

/// pid -> (parent, status, the order it was kept in, that of whether a thread).
static REAP_LOG: Mutex<BTreeMap<Pid, (Pid, i32, u64, bool)>> = Mutex::new(BTreeMap::new());
static KEPT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// Keep `pid` status for its parent, evicting by reap_evict.rs to stay
/// inside the caps. An install or removal init ran with this pid is marked
/// finished here too.
///
/// The status of a thread goes before those of a process, the one kept longest first,
/// and only from the parent that is over its share, or from the whole log
/// when that is full. It used to drop the lowest pid: a process threads
/// take pids above its own, so a child whose workers ended just before it
/// was the first to go, and the MkWait of its parent found no child (the upstream
/// std test shared_chan_stress, on a boot). Then any 64 later exits anywhere
/// pushed the child of a waiting parent out (NKA-2026-047).
pub(super) fn record(pid: Pid, parent: Pid, code: i32, thread: bool) {
    #[cfg(feature = "microkernel-setup-wizard")]
    super::kept::note(pid, code);
    crate::userspace::init::install_ended(pid, code);
    let order = KEPT.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    let mut log = REAP_LOG.lock();
    if !log.contains_key(&pid) {
        let kept: Vec<Kept> = log.iter().map(|(&p, &(par, _, at, th))| (p, par, at, th)).collect();
        if let Some(p) = evictee(&kept, parent) {
            log.remove(&p);
        }
    }
    log.insert(pid, (parent, code, order, thread));
}

/// A status left in place, for a reader that is not the parent reaping it.
pub(crate) fn peek_exit_status(pid: Pid) -> Option<i32> {
    REAP_LOG.lock().get(&pid).map(|&(_, code, _, _)| code)
}

pub(crate) fn reap_exit_status(pid: Pid) -> Option<i32> {
    REAP_LOG.lock().remove(&pid).map(|(_, code, _, _)| code)
}

pub(crate) fn reap_exit_status_for(pid: Pid, parent: Pid) -> Option<i32> {
    let mut log = REAP_LOG.lock();
    match log.get(&pid) {
        Some(&(logged_parent, code, _, _)) if logged_parent == parent => {
            log.remove(&pid);
            Some(code)
        }
        _ => None,
    }
}

/// Drop what a freshly allocated pid would inherit: its own status, and any
/// status naming it as the parent entitled to read one.
pub(super) fn purge_for_new_pid(pid: Pid) {
    let mut log = REAP_LOG.lock();
    log.remove(&pid);
    log.retain(|_, &mut (parent, _, _, _)| parent != pid);
}
