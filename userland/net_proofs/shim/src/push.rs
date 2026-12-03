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
//! What a capsule does beyond calls and replies: sends straight into a
//! pid's inbox (MkIpcSendToPid), looks a service up by name, and asks the
//! kernel which process a thread belongs to (MkThreadGroup). A proof says
//! what each answers and reads every send the capsule made.

use std::sync::Mutex;

use crate::ipc::{input, ENOENT};
use crate::process::mk_pid_alive;

type Answer = Box<dyn FnMut(u32) -> i64 + Send>;

/// One message the capsule sent straight to a pid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent {
    pub pid: u32,
    pub bytes: Vec<u8>,
}

static SENT: Mutex<Vec<Sent>> = Mutex::new(Vec::new());
static ANSWER: Mutex<Option<Answer>> = Mutex::new(None);
static SERVICES: Mutex<Vec<(Vec<u8>, u32, u32)>> = Mutex::new(Vec::new());
static GROUPS: Mutex<Vec<(u32, u32)>> = Mutex::new(Vec::new());

const THREAD_GROUP: i64 = u32::from_le_bytes(*b"MTGR") as i64;
const ENOSYS: i64 = -38;

/// Every send to a dead pid is ENOENT; otherwise `f` answers (0 when no
/// proof set one), and only a send it answers 0 or more for is delivered.
pub fn set_send_answer(f: impl FnMut(u32) -> i64 + Send + 'static) {
    *ANSWER.lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(f));
}

/// Every message delivered since the last call, oldest first.
pub fn take_sent() -> Vec<Sent> {
    core::mem::take(&mut *SENT.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Have `name` found on `port`, served by `pid`.
pub fn set_service(name: &[u8], port: u32, pid: u32) {
    let mut s = SERVICES.lock().unwrap_or_else(|e| e.into_inner());
    s.retain(|(n, _, _)| n != name);
    s.push((name.to_vec(), port, pid));
}

/// Have `pid` be a thread of the process `group`.
pub fn set_group(pid: u32, group: u32) {
    let mut g = GROUPS.lock().unwrap_or_else(|e| e.into_inner());
    g.retain(|(p, _)| *p != pid);
    g.push((pid, group));
}

/// Forget every send, answer, service and group, for the next proof.
pub fn reset_push() {
    SENT.lock().unwrap_or_else(|e| e.into_inner()).clear();
    *ANSWER.lock().unwrap_or_else(|e| e.into_inner()) = None;
    SERVICES.lock().unwrap_or_else(|e| e.into_inner()).clear();
    GROUPS.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

pub fn mk_ipc_send_to_pid(pid: u32, buf: *const u8, len: usize) -> i64 {
    if !mk_pid_alive(pid) {
        return ENOENT;
    }
    let rc = match ANSWER.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        Some(f) => f(pid),
        None => 0,
    };
    if rc >= 0 {
        let bytes = input(buf, len).to_vec();
        SENT.lock().unwrap_or_else(|e| e.into_inner()).push(Sent { pid, bytes });
    }
    rc
}

pub(crate) fn lookup(name: &[u8]) -> Option<(u32, u32)> {
    let s = SERVICES.lock().unwrap_or_else(|e| e.into_inner());
    s.iter().find(|(n, _, _)| n == name).map(|(_, port, pid)| (*port, *pid))
}

/// MkThreadGroup as the kernel answers it: the process a live thread
/// belongs to (the pid itself unless a proof said otherwise), ENOENT for a
/// pid that ended. Any other raw call is ENOSYS.
pub fn mk_syscall_raw(nr: i64, args: [u64; 6]) -> i64 {
    if nr != THREAD_GROUP {
        return ENOSYS;
    }
    let Ok(pid) = u32::try_from(args[0]) else { return ENOENT };
    if !mk_pid_alive(pid) {
        return ENOENT;
    }
    let g = GROUPS.lock().unwrap_or_else(|e| e.into_inner());
    i64::from(g.iter().find(|(p, _)| *p == pid).map_or(pid, |(_, group)| *group))
}
