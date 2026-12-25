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
//! A message is up to 64 bytes and may carry one capability, to a receiver
//! already waiting (`core::ipc::transfer`). A receive `info` is 16 bytes:
//! the caller puts the slot a capability may land in at offset 8 (0 for
//! none); the kernel writes the badge of the sender at 0 and the slot where a
//! capability landed at 8 (0 for none).

use super::errno_of::ERRNO_BADF;
use super::kept_out::{hand_bits, hand_over, received, waited};
use super::message::{deadline, give, info_in, take, who, writable};
use super::refusal::{fail, make};
use crate::capabilities::calls;
use crate::syscall::microkernel::errnos::{ERRNO_INVAL, ERRNO_NOMEM};

/// A handle as the core takes it: one past 32 bits names no slot (EBADF).
fn h(x: u64) -> Result<u32, i64> {
    u32::try_from(x).map_err(|_| ERRNO_BADF)
}

fn done(r: Result<i64, i64>) -> i64 {
    r.unwrap_or_else(|e| e)
}

/// `object_new(kind, dst)`: an endpoint (kind 3) or notification (kind 4),
/// its root capability with every right of the kind in the empty `dst`.
/// ENOMEM when the kernel has no room to make it in (core::room).
pub fn sys_obj_new(kind: u64, dst: u64) -> i64 {
    done((|| {
        let kind = u8::try_from(kind).map_err(|_| ERRNO_INVAL)?;
        let c = who()?;
        calls::make(c, kind, h(dst)?).map(|_| 0).map_err(|e| match e {
            calls::MakeFail::Refused(e) => make(e),
            calls::MakeFail::NoMemory => ERRNO_NOMEM,
        })
    })())
}

/// `send(ep, msg, len, cap)`: blocks until a receiver takes the message.
/// With `cap` nonzero the capability there goes along, and the send is
/// refused (EAGAIN) unless a receiver is already waiting.
pub fn sys_ep_send(ep: u64, msg: u64, len: u64, cap: u64) -> i64 {
    done((|| {
        let (c, ep, m, cap) = (who()?, h(ep)?, take(msg, len)?, h(cap)?);
        calls::send(c, ep, m, false, cap).map(|_| 0).map_err(|e| fail(e, false))
    })())
}

/// `call(ep, msg, len, reply, rlen, cap)`: send, carrying `cap` as `send`
/// does, then wait for the one reply; returns its length, of which `rlen`
/// bytes at most are written.
pub fn sys_ep_call(ep: u64, msg: u64, len: u64, reply: u64, rlen: u64, cap: u64) -> i64 {
    done((|| {
        let (c, ep, m, cap) = (who()?, h(ep)?, take(msg, len)?, h(cap)?);
        writable(reply, rlen)?;
        match calls::send(c, ep, m, true, cap).map_err(|e| fail(e, false))? {
            Some(g) => give(&g.d.msg, reply, rlen),
            None => Err(fail(calls::Fail::Cancelled, false)),
        }
    })())
}

/// `receive(ep, buf, len, info, timeout_ns)`: the length of the message, with
/// `len` bytes at most at `buf`, and `info` as the module says.
pub fn sys_ep_receive(ep: u64, buf: u64, len: u64, info: u64, timeout_ns: u64) -> i64 {
    done((|| {
        let (c, ep) = (who()?, h(ep)?);
        writable(buf, len)?;
        let land = info_in(info)?;
        let (until, polled) = deadline(timeout_ns);
        let g = received(c, ep, land, until, polled)?;
        hand_over(c, ep, g, info, buf, len)
    })())
}

/// `reply_receive(ep, msg, len, buf, blen, info)`: answer the call taken,
/// then, unless `ep` is 0, wait for the next message as `receive` does.
pub fn sys_ep_reply_receive(ep: u64, msg: u64, len: u64, buf: u64, blen: u64, info: u64) -> i64 {
    done((|| {
        let (c, m) = (who()?, take(msg, len)?);
        let ep = if ep == 0 { None } else { Some(h(ep)?) };
        let land = match ep {
            Some(_) => {
                writable(buf, blen)?;
                info_in(info)?
            }
            None => 0,
        };
        calls::reply(c, m).map_err(|e| fail(e, false))?;
        let Some(ep) = ep else { return Ok(0) };
        let g = received(c, ep, land, None, false)?;
        hand_over(c, ep, g, info, buf, blen)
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
        let bits = waited(c, n, until, polled)?;
        hand_bits(c, n, bits, out)
    })())
}
