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

use alloc::vec;

use nonos_libc::{ipc_recv_from, ipc_send, ipc_send_to_pid, mk_uptime_ms};
use nonos_settle_proto::{parse_header, status_reply, EINVAL, FLAG_ASYNC, HDR_LEN, MAX_RAW_TX};

use super::call::Call;
use super::dispatch::dispatch;
use super::gate::flags_admitted;
use super::unsent::said_unsent;
use crate::drain::{drain_all, DRAIN_EVERY_MS, FIRST_DRAIN_MS};
use crate::settle::Settle;

/// The reply inbox of this capsule (Capsule.mk reply endpoint).
const KERNEL_REPLY_ENDPOINT: u64 = 0x1_0000_0024;
/// The largest request: a BROADCAST of MAX_RAW_TX with its chain id.
const MAX_MSG: usize = HDR_LEN + 8 + MAX_RAW_TX;

pub fn run() -> ! {
    let mut buf = vec![0u8; MAX_MSG];
    let mut settle = Settle::start();
    let mut next_drain = mk_uptime_ms().saturating_add(FIRST_DRAIN_MS);
    loop {
        if mk_uptime_ms() >= next_drain {
            drain_all(&mut settle);
            next_drain = mk_uptime_ms().saturating_add(DRAIN_EVERY_MS as i64);
        }
        let wait = next_drain.saturating_sub(mk_uptime_ms()).max(1) as u64;
        let mut sender = 0u32;
        let n = ipc_recv_from(0, &mut buf, wait, &mut sender, None);
        if n <= 0 {
            continue;
        }
        let (mut to_pid, mut op) = (false, 0u16);
        let got = usize::try_from(n).ok().and_then(|n| buf.get(..n)).unwrap_or(&[]);
        let resp = match parse_header(got) {
            Some((h, body)) => {
                let call = Call { op: h.op, flags: h.flags, id: h.request_id, body };
                op = h.op;
                // ASYNC: the meter is not blocked in a call, so its answer goes to its inbox.
                to_pid = h.flags & FLAG_ASYNC != 0 && flags_admitted(h.flags, h.op, sender);
                dispatch(&mut settle, sender, &call)
            }
            /*
             * Not the frame of this wire: answered under op and id zero, so the
             * caller blocked in its call is released.
             */
            None => status_reply(0, 0, 0, EINVAL),
        };
        let rc = match to_pid {
            true => ipc_send_to_pid(sender, resp.as_ref()),
            false => ipc_send(KERNEL_REPLY_ENDPOINT, resp.as_ref()),
        };
        if rc < 0 {
            said_unsent(op, rc);
        }
    }
}
