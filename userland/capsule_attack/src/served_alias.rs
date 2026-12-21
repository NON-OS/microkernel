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

//! ADR 0004, C1: a thread whose tid aliases the pid of the installer
//! modulo 1 024 dequeues for 30 s while another thread asks the installer
//! for its installed list (served_alias_threads.rs). The kernel kept the
//! token each server took last in a table of 1 024 slots by pid, and every
//! dequeue of every thread wrote its slot, so a dequeue by the alias
//! between the installer taking a request and answering it sent the
//! answer to no one: the call timed out. The token now lives beside the
//! queue of the exact pid, and every installer call is answered. A third
//! thread loads by name meanwhile, as a shell launch does, and no load is
//! refused EPERM (served_alias_load.rs).

use core::sync::atomic::Ordering;

use nonos_libc::ipc::{ipc_recv_req, IpcReqMeta};
use nonos_libc::slice::service::service_lookup_into;
use nonos_libc::{ipc_send, mk_uptime_ms};

use crate::line::{counted, escaped_counted, marker, note};
use crate::served_alias_load::{self as loads, LOADED, MISSING, REFUSED};
use crate::served_alias_threads::{self as t, ANSWERED, DEQUEUED, LOST, OTHER, UNTIL};

/// The reply port of test.attack (userland/capsule_attack/Capsule.mk).
const OWN_REPLY_PORT: u64 = 4955;
const RUN_MS: u64 = 30_000;
const NAME: &[u8] = b"served-alias";
const LOADS_WHAT: &[u8] =
    b"loads by name while the alias dequeued, as a shell launch, refused EPERM";
const WHAT: &[u8] =
    b"installer calls while a thread at its pid modulo 1024 dequeued for 30 s, left unanswered";

pub fn served_alias() {
    let (mut port, mut pid) = (0u32, 0u32);
    if service_lookup_into(b"installer", Some(&mut port), Some(&mut pid)) < 0 || pid == 0 {
        return note(b"[ATTACK-NOTE] served-alias: no installer in this image\n");
    }
    UNTIL.store(mk_uptime_ms() as u64 + RUN_MS + 60_000, Ordering::Release);
    let Some(alias) = t::start_alias(pid) else {
        return note(b"[ATTACK-NOTE] served-alias: no thread at the installer pid modulo 1024\n");
    };
    UNTIL.store(mk_uptime_ms() as u64 + RUN_MS, Ordering::Release);
    marker(b"[ATTACK-NOTE] served-alias: alias tid ", u64::from(alias), b"\n");
    if !t::start_asker(port) {
        UNTIL.store(0, Ordering::Release);
        t::join();
        return note(b"[ATTACK-NOTE] served-alias: no thread to ask the installer from\n");
    }
    let loading = loads::start(port);
    answer_late_calls();
    t::join();
    let loading = loading && loads::join();
    let (dequeued, answered) = (DEQUEUED.load(Ordering::Relaxed), ANSWERED.load(Ordering::Relaxed));
    let (lost, other) = (LOST.load(Ordering::Relaxed), OTHER.load(Ordering::Relaxed));
    marker(b"[ATTACK-NOTE] served-alias: dequeues by the alias ", dequeued, b"\n");
    marker(b"[ATTACK-NOTE] served-alias: installer calls answered ", answered, b"\n");
    marker(b"[ATTACK-NOTE] served-alias: installer calls refused ", other, b"\n");
    if dequeued == 0 || answered + lost == 0 {
        return note(
            b"[ATTACK-NOTE] served-alias: no dequeue or no installer call, nothing was tried\n",
        );
    }
    if lost == 0 {
        counted(NAME, WHAT, lost, b"calls");
    } else {
        escaped_counted(NAME, WHAT, lost, b"calls");
    }
    loads_verdict(loading);
}

/// The loads by name made beside the alias: none refused EPERM.
fn loads_verdict(loading: bool) {
    let (loaded, refused) = (LOADED.load(Ordering::Relaxed), REFUSED.load(Ordering::Relaxed));
    if !loading || loaded + refused == 0 || MISSING.load(Ordering::Relaxed) > 0 {
        return note(
            b"[ATTACK-NOTE] served-alias: no load of stage_page was made beside the alias\n",
        );
    }
    // A name of its own: only the stage lane carries stage_page.
    let (name, what) = (b"served-alias-load", LOADS_WHAT);
    if refused == 0 {
        counted(name, what, refused, b"loads");
    } else {
        escaped_counted(name, what, refused, b"loads");
    }
}

/// Take each call of the alias to test.attack and answer it on the reply
/// port, after the call gave up: the answer waits in the inbox of the alias.
fn answer_late_calls() {
    while (mk_uptime_ms() as u64) < UNTIL.load(Ordering::Acquire) {
        let (mut buf, mut meta) = ([0u8; 8], IpcReqMeta::default());
        if ipc_recv_req(0, &mut buf, 20, &mut meta) == 1 && buf[0] == b'L' {
            let _ = ipc_send(OWN_REPLY_PORT, b"late");
        }
    }
}
