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

//! `AttestedParent`: the only way to attribute a capsule spawn to another
//! pid; `attest` requires the caller `SpawnBroker` cap, a live target and
//! a call of that target the caller is serving now, and `own_process`
//! names the process of the caller.

use crate::capabilities::Capability;
use crate::process::Pid;

// A parent pid attributed to a capsule spawn on behalf of another process.
// The field is private to this module, so the only way to obtain one is
// `attest`, which is the single chokepoint that checks the caller holds
// `Capability::SpawnBroker`, that the attributed pid still names a live
// process, and that the caller is serving a call of that pid now. No
// downstream spawn code can hand a raw, unchecked pid to
// `create_process_with_parent` without having passed these checks here.
#[derive(Clone, Copy)]
pub(crate) struct AttestedParent(Pid, Option<super::from_vfs::Placed<'static>>);

impl AttestedParent {
    // Fails closed to `None` on any of: a zero/absent raw pid, a caller without `SpawnBroker`, a `raw`
    // that does not name a currently live process, or a `raw` whose call
    // the caller is not serving now. Pids wrap (pid_alloc.rs) and are
    // handed out again, so a live `raw` alone may name another process
    // than the requester. The served call binds it: the request the caller
    // took last is a call of `raw` still owed its reply, read from the queue
    // of the exact caller pid. A dead requester has no call left in any
    // queue and a token is never given twice, so a pid handed out again
    // cannot meet it; attributing to a dead pid would create an unkillable,
    // unwaitable orphan instead of a merely misattributed one. For a
    // broker, `None` refuses the load (bound.rs, BeyondParent): it is no
    // fallback to the broker as parent. The broker must receive the call
    // and load on one thread, as the installer does.
    // With `nonos-staged-load` the stamp and the owed reply bind the parent,
    // not the pid: one torn down or started after the call was queued fails
    // (parent_bind.rs).
    pub(crate) fn attest(raw: u32) -> Option<Self> {
        if raw == 0 {
            return None;
        }
        let caller = crate::process::current_pid()?;
        if !crate::process::caps::has(caller, Capability::SpawnBroker.bit()) {
            return None;
        }
        let queued = crate::syscall::microkernel::ipc::serving_call_of(caller, raw);
        super::parent_bind::binds(raw, queued).then_some(Self(raw, None))
    }

    /// The process of the caller: the caller itself, or, for a thread, the
    /// process it belongs to. This needs no broker right, since a thread
    /// already acts as its process. A child a thread starts then belongs to
    /// the process, so any of its threads may wait for it, feed it and read
    /// it, and it is not handed elsewhere when the spawning thread ends.
    pub(crate) fn own_process() -> Option<Self> {
        let pid = crate::process::current_process_id()?;
        crate::process::get_process(pid)?;
        Some(Self(pid, None))
    }

    pub(crate) fn pid(self) -> Pid {
        self.0
    }

    /// This parent, with the place its bound holds for the child
    /// (from_vfs/load/child_kept.rs): every child form attaches it.
    pub(crate) fn placed(self, place: super::from_vfs::Placed<'static>) -> Self {
        Self(self.0, Some(place))
    }

    /// Whether the child may run, asked by its install once the child is in
    /// the process table: the place is held still. A parent with no place
    /// (a store load, attributed by a broker, which no child bound counts)
    /// has nothing to ask.
    pub(crate) fn kept(self) -> bool {
        self.1.is_none_or(super::from_vfs::Placed::kept)
    }
}
