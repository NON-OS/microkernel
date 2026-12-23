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

use nonos_libc::{ipc_recv_from, ipc_send};

use super::answer::answer;
use super::dispatch::dispatch;
use super::reap::Reaper;
use crate::protocol::{decode_request, encode_response, EINVAL, KERNEL_REPLY_ENDPOINT};
use crate::store::Store;

/// Room for the largest request: a signed settlement calldata and its header.
const MAX_MSG: usize = super::handlers::SIGN_TX_MAX_DATA + 4096;

/// How long one wait for a request lasts, so the loop turns for the kept
/// release roots (roots::tick) even when nothing is asked.
const TURN_MS: u64 = 1_000;

pub fn run() -> ! {
    let mut buf = vec![0u8; MAX_MSG];
    let mut store = Store::new();
    /* A generation of this run's own: an id a capsule kept from an earlier
     * run is refused as stale, never read as one of this run's keys. */
    let mut seed = [0u8; 32];
    let drawn =
        crate::entropy::gather_secret(&mut seed).then(|| u16::from_le_bytes([seed[0], seed[1]]));
    crate::wipe::wipe(&mut seed[..]);
    let fallback = nonos_libc::mk_getpid() ^ nonos_libc::mk_uptime_ms() as u32;
    store.set_generation(Store::pick_generation(drawn, fallback));
    let mut reaper = Reaper::new();
    let mut lock = crate::lock::Lock::default();
    let mut creds = crate::gitcred::Table::default();
    let mut agents = crate::allowance::Agents::default();
    let mut roots = crate::roots::start();
    loop {
        let mut sender_pid: u32 = 0;
        let n = ipc_recv_from(0, &mut buf[..MAX_MSG], TURN_MS, &mut sender_pid, None);
        crate::roots::tick(&mut roots);
        if n <= 0 {
            continue;
        }
        reaper.reap_if_due(&mut store);
        let used = n as usize;
        let mut resp = match decode_request(&buf[..used]) {
            Some(req) => dispatch(
                &mut store,
                &mut lock,
                &mut roots,
                &mut creds,
                &mut agents,
                req,
                sender_pid,
            ),
            /*
             * Too short to carry a sequence number: answered under zero. The
             * caller is blocked in its call until a reply comes, and the
             * kernel keeps its place in the reply queue of this service until then.
             */
            None => encode_response(0, EINVAL, &[]),
        };
        answer(&mut buf[..used], &mut resp, |r| {
            let _ = ipc_send(KERNEL_REPLY_ENDPOINT, &r);
        });
    }
}
