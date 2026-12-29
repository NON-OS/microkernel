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

//! Processes and their streams: nothing runs beside the window on the host,
//! so a spawn is refused and every pid reads as gone, but for the children a
//! test names with `host_child`: alive until killed, stopped and continued as
//! `MkJob` would, with every kill and every stop or continue kept.

pub const TTY_STDIN: u64 = 1 << 0;
pub const TTY_STDOUT: u64 = 1 << 1;
pub const TTY_STDERR: u64 = 1 << 2;
pub const TAG_STDOUT: u8 = 1;
pub const TAG_STDERR: u8 = 2;
pub const TAG_BOX: u8 = 3;

use std::vec::Vec;

const ENOSYS: i64 = -38;
const ESRCH: i64 = -3;

pub fn mk_tool_run(_name: &[u8], _argv: &[u8]) -> i64 {
    ENOSYS
}
pub fn mk_tool_run_env(_name: &[u8], _argv: &[u8], _env: &[u8]) -> i64 {
    ENOSYS
}
const ETIMEDOUT: i64 = -110;
const EPERM: i64 = -1;

/// `MkJob` `op`: stop, and continue, the thread group of a child.
pub const JOB_STOP: u64 = 1;
pub const JOB_CONTINUE: u64 = 2;

/// A child a test made: its pid, whether it is stopped, and its status
/// once it has ended.
struct Child {
    pid: u64,
    stopped: bool,
    ended: Option<i64>,
    /// The line it prints over and over while it runs, if it floods.
    floods: Option<Vec<u8>>,
    /// Bytes it has still to print before it ends by itself, if it does.
    left: Option<usize>,
    /// Bytes printed so far, so each read goes on where the last stopped.
    printed: usize,
}

std::thread_local! {
    static CHILDREN: core::cell::RefCell<Vec<Child>> = const { core::cell::RefCell::new(Vec::new()) };
    /// Every call made on a child: (pid, "kill" or "job", signal or op).
    static CALLS: core::cell::RefCell<Vec<(u64, &'static str, u64)>> = const { core::cell::RefCell::new(Vec::new()) };
}

/// Name `pid` a running child of the caller, on this thread.
pub fn host_child(pid: u64) {
    CHILDREN.with(|c| {
        c.borrow_mut().push(Child {
            pid,
            stopped: false,
            ended: None,
            floods: None,
            left: None,
            printed: 0,
        })
    });
}

/// Name `pid` a running child that prints `line` as fast as it is read,
/// until it is killed or stopped.
pub fn host_child_flood(pid: u64, line: &[u8]) {
    host_child(pid);
    with_child(pid, |k| k.floods = Some(line.to_vec()));
}

/// A child that prints `line` over and over until it has printed `total`
/// bytes, then ends with status zero, as a program with a long report does.
pub fn host_child_prints(pid: u64, line: &[u8], total: usize) {
    host_child_flood(pid, line);
    with_child(pid, |k| k.left = Some(total));
}

/// Whether child `pid` is stopped, and whether it has ended.
pub fn host_child_state(pid: u64) -> Option<(bool, bool)> {
    CHILDREN
        .with(|c| c.borrow().iter().find(|k| k.pid == pid).map(|k| (k.stopped, k.ended.is_some())))
}

/// The calls made on children so far, taken.
pub fn host_child_calls() -> Vec<(u64, &'static str, u64)> {
    CALLS.with(|c| core::mem::take(&mut *c.borrow_mut()))
}

fn with_child<T>(pid: u64, f: impl FnOnce(&mut Child) -> T) -> Option<T> {
    CHILDREN.with(|c| c.borrow_mut().iter_mut().find(|k| k.pid == pid).map(f))
}

pub fn mk_kill(pid: u64, sig: u64) -> i64 {
    CALLS.with(|c| c.borrow_mut().push((pid, "kill", sig)));
    // The kernel tears a child down whether or not it is stopped.
    with_child(pid, |k| {
        k.ended.get_or_insert(128 + sig as i64);
        0
    })
    .unwrap_or(ESRCH)
}
pub fn mk_wait(pid: u64, _timeout_ms: u64) -> i64 {
    with_child(pid, |k| k.ended.unwrap_or(ETIMEDOUT)).unwrap_or(ESRCH)
}
pub fn mk_job(pid: u64, op: u64) -> i64 {
    CALLS.with(|c| c.borrow_mut().push((pid, "job", op)));
    with_child(pid, |k| {
        if k.ended.is_none() {
            k.stopped = op == JOB_STOP;
        }
        0
    })
    .unwrap_or(EPERM)
}
pub extern "C" fn mk_pid_alive(pid: u32) -> bool {
    with_child(u64::from(pid), |k| k.ended.is_none()).unwrap_or(false)
}
pub fn mk_tty_set(_pid: u32, _streams: u64, _cols: u16, _rows: u16) -> i64 {
    ESRCH
}
/// What a flooding child has printed, as much as `len` holds, while it runs
/// and up to the bytes it prints in all; nothing once it has stopped or
/// ended; no stream for any other pid.
pub fn mk_proc_output(pid: u32, buf: *mut u8, len: usize) -> i64 {
    let line = with_child(u64::from(pid), |k| {
        let line = k.floods.clone()?;
        if k.stopped || k.ended.is_some() {
            return Some((line, 0, 0));
        }
        let len = k.left.map_or(len, |left| left.min(len));
        let at = k.printed;
        k.printed += len;
        if let Some(left) = k.left.as_mut() {
            *left -= len;
            if *left == 0 {
                k.ended = Some(0);
            }
        }
        Some((line, at, len))
    });
    let Some(Some((line, at, len))) = line else { return ESRCH };
    for i in 0..len {
        // SAFETY: the caller hands `len` writable bytes at `buf`.
        unsafe { crate::user_mem::put(buf as usize + i, line[(at + i) % line.len()]) };
    }
    len as i64
}
pub fn mk_proc_input(_pid: u64, _buf: *const u8, _len: u64) -> i64 {
    ESRCH
}
pub fn mk_stdin_read(_buf: *mut u8, _len: u64) -> i64 {
    0
}
