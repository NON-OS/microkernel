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
//! The endpoint and notification calls (docs/architecture/08-target-syscall-
//! surface.md: KNEW, KSND, KCAL, KRCV, KRPY, KSIG, KWAI), each a step of
//! `capabilities::core` for the calling thread through `capabilities::calls`,
//! which sleeps a blocked caller and wakes the thread a delivery is for.
//! A message is up to 64 bytes; capabilities ride on a send through
//! `core::ipc::transfer`, not through these calls yet.

use super::message::{badge, deadline, give, take, who, writable};
use super::refusal::{fail, make};
use crate::capabilities::calls;
use crate::syscall::microkernel::errnos::ERRNO_INVAL;

fn h(x: u64) -> Result<u32, i64> {
    u32::try_from(x).map_err(|_| ERRNO_INVAL)
}

fn done(r: Result<i64, i64>) -> i64 {
    r.unwrap_or_else(|e| e)
}

/// `object_new(kind, dst)`: an endpoint (kind 3) or notification (kind 4),
/// its root capability with every right of the kind in the empty `dst`.
pub fn sys_obj_new(kind: u64, dst: u64) -> i64 {
    done((|| {
        let kind = u8::try_from(kind).map_err(|_| ERRNO_INVAL)?;
        let c = who()?;
        calls::make(c, kind, h(dst)?).map(|_| 0).map_err(make)
    })())
}

/// `send(ep, msg, len)`: blocks until a receiver takes the message.
pub fn sys_ep_send(ep: u64, msg: u64, len: u64) -> i64 {
    done((|| {
        let (c, ep, m) = (who()?, h(ep)?, take(msg, len)?);
        calls::send(c, ep, m, false).map(|_| 0).map_err(|e| fail(e, false))
    })())
}

/// `call(ep, msg, len, reply, rlen)`: send, then wait for the one reply;
/// returns its length, of which `rlen` bytes at most are written.
pub fn sys_ep_call(ep: u64, msg: u64, len: u64, reply: u64, rlen: u64) -> i64 {
    done((|| {
        let (c, ep, m) = (who()?, h(ep)?, take(msg, len)?);
        writable(reply, rlen)?;
        match calls::send(c, ep, m, true).map_err(|e| fail(e, false))? {
            Some(d) => give(&d.msg, reply, rlen),
            None => Err(fail(calls::Fail::Cancelled, false)),
        }
    })())
}

/// `receive(ep, buf, len, info, timeout_ns)`: the length of the message, with
/// `len` bytes at most at `buf` and the badge of the sender at `info`.
pub fn sys_ep_receive(ep: u64, buf: u64, len: u64, info: u64, timeout_ns: u64) -> i64 {
    done((|| {
        let (c, ep) = (who()?, h(ep)?);
        writable(buf, len)?;
        writable(info, 8)?;
        let (until, polled) = deadline(timeout_ns);
        let d = calls::receive(c, ep, until).map_err(|e| fail(e, polled))?;
        badge(d.badge, info)?;
        give(&d.msg, buf, len)
    })())
}

/// `reply_receive(ep, msg, len, buf, blen, info)`: answer the call taken,
/// then, unless `ep` is 0, wait for the next message as `receive` does.
pub fn sys_ep_reply_receive(ep: u64, msg: u64, len: u64, buf: u64, blen: u64, info: u64) -> i64 {
    done((|| {
        let (c, m) = (who()?, take(msg, len)?);
        let ep = if ep == 0 { None } else { Some(h(ep)?) };
        if ep.is_some() {
            writable(buf, blen)?;
            writable(info, 8)?;
        }
        calls::reply(c, m).map_err(|e| fail(e, false))?;
        let Some(ep) = ep else { return Ok(0) };
        let d = calls::receive(c, ep, None).map_err(|e| fail(e, false))?;
        badge(d.badge, info)?;
        give(&d.msg, buf, blen)
    })())
}

/// `notify(n, bits)`: OR bits into a notification.
pub fn sys_ntf_signal(n: u64, bits: u64) -> i64 {
    done((|| calls::signal(who()?, h(n)?, bits).map(|()| 0).map_err(|e| fail(e, false)))())
}

/// `wait(n, timeout_ns, out)`: take and clear the pending bits, written as
/// eight bytes at `out`, waiting for a signal up to the timeout.
pub fn sys_ntf_wait(n: u64, timeout_ns: u64, out: u64) -> i64 {
    done((|| {
        let (c, n) = (who()?, h(n)?);
        if out == 0 {
            return Err(ERRNO_INVAL);
        }
        writable(out, 8)?;
        let (until, polled) = deadline(timeout_ns);
        let bits = calls::wait(c, n, until).map_err(|e| fail(e, polled))?;
        badge(bits, out).map(|()| 0)
    })())
}
