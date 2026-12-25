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
//! Endpoint calls and notification waits as the running kernel makes them:
//! each step of `core::rendezvous` or `core::notice` under the core
//! lock, the threads it names woken after the lock is dropped, and a
//! blocked caller asleep until a wake, its deadline, or a recheck.
//!
//! No wake is lost: the sleeper reads its wake count under the lock, in the
//! same step that finds its call pending, and every delivery changes the
//! state under the lock before it wakes. A wake that lands between the two
//! has bumped the count, and the sleep is refused.

use super::core::ipc::Msg;
use super::core::make::{make as make_in, MakeError};
use super::core::notice;
use super::core::rendezvous::{self, give_up, poll, Got, Now, Polled, Went};
use super::core::waits::Refused;
use super::core::{Handle, Pid};
use super::held::{wake, with};

/// A blocked call looks again at least this often: a thread killed while
/// asleep, or a release no one woke it for, is noticed within it.
const RECHECK_MS: u64 = 1000;

/// Why a call ended without what it waited for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fail {
    Refused(Refused),
    /// Its capability was revoked, or the process owing the reply ended.
    Cancelled,
    TimedOut,
    /// The calling thread is ending.
    Ended,
    /// No room to list the thread as waiting (core::room).
    NoMemory,
}

/// Who is calling: the process table pid, its key, the thread, and the
/// record of the thread, held for the call so a wait can see the thread
/// ending without looking it up again.
#[derive(Clone)]
pub struct Caller {
    pub group: Pid,
    pub key: usize,
    pub tid: Pid,
    pub me: alloc::sync::Arc<crate::process::nonos_core::ProcessControlBlock>,
}

fn no_table() -> Fail {
    Fail::Refused(Refused::Ipc(super::core::ipc::IpcError::NoCaller))
}

/// Whether the calling thread is ending: its record, held since the call
/// began, says so whether or not the process table still holds it.
fn ended(c: &Caller) -> bool {
    use crate::process::core::ProcessState;
    matches!(*c.me.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_))
}

/// Wake whom `went` names, then wait for the call to finish if it blocked.
/// `deadline` is in milliseconds of `time::timestamp_millis`; None waits
/// until the call ends.
fn settle(c: &Caller, went: Went, deadline: Option<u64>) -> Result<Option<Got>, Fail> {
    wake(went.wake);
    if let Now::Done(d) = went.now {
        return Ok(d);
    }
    loop {
        let (now, token) =
            with(|h| (poll(h, c.group, c.key, c.tid), crate::sched::wake_token(c.tid)))
                .ok_or_else(no_table)?;
        match now {
            Polled::Done(d) => return Ok(d),
            Polled::Cancelled => return Err(Fail::Cancelled),
            Polled::Pending => {}
        }
        let t = crate::time::timestamp_millis();
        let out = ended(c);
        if out || deadline.is_some_and(|d| t >= d) {
            return match with(|h| give_up(h, c.group, c.key, c.tid)) {
                Some(Polled::Done(d)) => Ok(d),
                Some(Polled::Cancelled) | None => Err(Fail::Cancelled),
                Some(Polled::Pending) if out => Err(Fail::Ended),
                Some(Polled::Pending) => Err(Fail::TimedOut),
            };
        }
        let recheck = t.saturating_add(RECHECK_MS);
        let until = deadline.map_or(recheck, |d| d.min(recheck));
        crate::sched::sleep_until_unless_woken(c.tid, until, token);
        crate::sched::yield_now();
    }
}

/// `send` (`call` false) or `call`, carrying the capability at `cap`
/// unless it is 0; a call returns the reply.
pub fn send(
    c: &Caller,
    ep: Handle,
    msg: Msg,
    call: bool,
    cap: Handle,
) -> Result<Option<Got>, Fail> {
    let went = with(|h| rendezvous::send(h, c.group, c.key, c.tid, ep, msg, call, cap))
        .ok_or_else(no_table)?;
    settle(c, went.map_err(Fail::Refused)?, None)
}

/// `receive`, waiting until `deadline` (None: until a message comes); a
/// capability sent with the message lands in `land` (0 takes none).
pub fn receive(c: &Caller, ep: Handle, land: Handle, deadline: Option<u64>) -> Result<Got, Fail> {
    let went =
        with(|h| rendezvous::receive(h, c.group, c.key, c.tid, ep, land)).ok_or_else(no_table)?;
    settle(c, went.map_err(Fail::Refused)?, deadline)?.ok_or(Fail::Cancelled)
}

/// `reply` to the call the process took.
pub fn reply(c: &Caller, msg: Msg) -> Result<(), Fail> {
    let to = with(|h| rendezvous::reply(h, c.group, c.key, c.tid, msg)).ok_or_else(no_table)?;
    wake(to.map_err(Fail::Refused)?);
    Ok(())
}

/// `signal` bits on a notification.
pub fn signal(c: &Caller, n: Handle, bits: u64) -> Result<(), Fail> {
    let woken = with(|h| notice::signal(h, c.group, c.key, c.tid, n, bits)).ok_or_else(no_table)?;
    wake(woken.map_err(Fail::Refused)?);
    Ok(())
}

/// `wait` on a notification until bits are pending or `deadline` passes.
pub fn wait(c: &Caller, n: Handle, deadline: Option<u64>) -> Result<u64, Fail> {
    loop {
        let (got, token) = with(|h| {
            if !super::core::room::room_wait(h, c.group, c.tid, n) {
                return None;
            }
            Some((notice::wait(h, c.group, c.key, c.tid, n, true), crate::sched::wake_token(c.tid)))
        })
        .ok_or_else(no_table)?
        .ok_or(Fail::NoMemory)?;
        // Refused (its capability went): no listing is left for a signal.
        if got.is_err() {
            with(|h| h.waits.unlist(c.tid));
        }
        let bits = got.map_err(Fail::Refused)?;
        let t = crate::time::timestamp_millis();
        let out = ended(c);
        if bits != 0 || out || deadline.is_some_and(|d| t >= d) {
            with(|h| h.waits.unlist(c.tid));
            return match (bits, out) {
                (0, true) => Err(Fail::Ended),
                (0, false) => Err(Fail::TimedOut),
                _ => Ok(bits),
            };
        }
        let recheck = t.saturating_add(RECHECK_MS);
        let until = deadline.map_or(recheck, |d| d.min(recheck));
        crate::sched::sleep_until_unless_woken(c.tid, until, token);
        crate::sched::yield_now();
    }
}

/// Why a make made nothing: the core refused it, or there was no room to
/// make it in without an allocation that could fail (core::room).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MakeFail {
    Refused(MakeError),
    NoMemory,
}

/// Make an endpoint or notification; its root capability goes in `dst`.
/// The room comes first, under the same lock, so the make cannot run out.
pub fn make(c: &Caller, kind: u8, dst: Handle) -> Result<u64, MakeFail> {
    with(|h| {
        if !super::core::room::room(h, c.group) {
            return Err(MakeFail::NoMemory);
        }
        make_in(h, c.group, c.key, kind, dst).map_err(MakeFail::Refused)
    })
    .unwrap_or(Err(MakeFail::Refused(MakeError::Cap(super::core::CapError::NoCaller))))
}
