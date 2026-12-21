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

//! The signed IPC peer list of a capsule (INT-2026-001), applied to the calling
//! process beside the lists of the kernel (peers.rs). The spawn gate took it
//! from the verified manifest; a process with none, started by the kernel
//! or from a v3 manifest a development kernel admitted, is not held to one.
//! A refused send says so with a `[CAP-DENY]` line naming the processes.

use alloc::string::String;
use alloc::sync::Arc;

use super::deny_name::named;
use super::lookup_service;
use super::peer_rule::admits;
use super::peers_check::{caller_group, caller_owns};

fn caller_list() -> Option<Arc<[String]>> {
    crate::process::ipc_peers_of(caller_group()?)
}

/// Whether the list lets the caller send to `target`: by its name, by the
/// name of the service it resolves to, or because the caller owns it.
pub(crate) fn names(target: &str) -> bool {
    let Some(list) = caller_list() else {
        return true;
    };
    admits(&list, target)
        || caller_owns(target)
        || lookup_service(target).is_some_and(|ep| admits(&list, ep.name.as_str()))
}

/// As `names`, said when refused: the gate of a name lookup. A refused
/// lookup answered ENOENT and logged nothing, so a list that left out a
/// name the code builds at run time (the display drivers of the compositor) read
/// as a driver that never started.
pub(crate) fn admits_lookup(target: &str) -> bool {
    if names(target) {
        return true;
    }
    let pid = crate::process::current_pid().unwrap_or(0);
    let who = named(pid);
    let line = alloc::format!(
        "[CAP-DENY] pid={} ({}) lookup {}: not on its signed peer list",
        pid,
        who,
        target
    );
    crate::sys::serial::cap_deny(&line);
    false
}

/// As `names`, said when refused: the gate of every addressed send.
pub(crate) fn admits_send(target: &str) -> bool {
    if names(target) {
        return true;
    }
    let pid = crate::process::current_pid().unwrap_or(0);
    let who = named(pid);
    let line = alloc::format!(
        "[CAP-DENY] pid={} ({}) ipc to {}: not on its signed peer list",
        pid,
        who,
        target
    );
    crate::sys::serial::cap_deny(&line);
    false
}

/// Whether the list lets the caller send straight to `dest` inbox: its own
/// group, or a process serving a service on the list. Said when refused.
pub(crate) fn admits_pid(dest: u32) -> bool {
    let Some(list) = caller_list() else {
        return true;
    };
    if caller_group() == Some(dest)
        || super::endpoints_of(dest).iter().any(|ep| admits(&list, ep.name.as_str()))
    {
        return true;
    }
    let pid = crate::process::current_pid().unwrap_or(0);
    let line = alloc::format!(
        "[CAP-DENY] pid={} ({}) ipc to pid {} ({}): serves nothing on its signed peer list",
        pid,
        named(pid),
        dest,
        named(dest)
    );
    crate::sys::serial::cap_deny(&line);
    false
}
