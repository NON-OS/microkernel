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

//! The keep role's loop: requests on its own inbox, answered only when the
//! kernel names their sender as the run role's process, until the run role
//! is gone. It says nothing on the serial line of what it keeps.

use nonos_app_skeleton::discover::lookup_service;
use nonos_libc::ipc::{ipc_recv_req, ipc_reply_to, IpcReqMeta};

use super::rule::Writer;
use super::volume::DataVolume;
use super::wire::{frame, request, E_IO, E_LEN, HEADER, MAX_BODY};

const OWN_INBOX: u64 = 0;
const RUN: &[u8] = b"app.linux.run";
/// How long a wait for a request lasts before the run role is looked for.
const WAIT_MS: u64 = 1000;

/// Serve the home `home` until the run role is gone; the code to exit with.
pub fn serve(home: [u8; 8]) -> i32 {
    let mut vol = DataVolume::default();
    // Where the home stands is read from the disk before anything is
    // written: a number used again after a restart would lose what it held.
    // A disk that cannot say keeps nothing more.
    let mut w = match Writer::recover(home, &mut vol) {
        Ok(w) => Some(w),
        Err(_) => None,
    };
    let mut buf = alloc::vec![0u8; HEADER + MAX_BODY];
    loop {
        let Some(run) = lookup_service(RUN).map(|r| r.pid) else {
            if let Some(w) = w.as_mut() {
                w.abandon(&mut vol);
            }
            return 0;
        };
        let mut meta = IpcReqMeta::default();
        let n = ipc_recv_req(OWN_INBOX, &mut buf[..], WAIT_MS, &mut meta);
        let Ok(n) = usize::try_from(n) else { continue };
        if meta.request == 0 {
            continue;
        }
        let (op, status) = match request(&buf[..n.min(buf.len())]) {
            Some((op, body)) => match w.as_mut() {
                Some(w) => (op, w.answer(&mut vol, meta.sender == run, op, body)),
                None => (op, E_IO),
            },
            None => (buf.get(4).copied().unwrap_or(0), E_LEN),
        };
        if let Some(reply) = frame(op, status, &[]) {
            let _ = ipc_reply_to(meta.request, &reply);
        }
    }
}
