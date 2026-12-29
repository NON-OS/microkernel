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

//! The turn of the serve loop for SERVE_ONE: each frame waiting in this
//! the inbox of the process, believed only from the owner of the capsule (owner.rs) and
//! answered by the request it came as, and no other; then the held READ.
//! A connection whose opener no longer owns the endpoint is closed. While it
//! serves, this pump is the one reader of the inbox: a frame that owes no
//! answer is kept for the input pump, which reads the inbox itself only
//! when nothing is served, so neither takes and drops those of the other.

use nonos_libc::ipc::{ipc_recv_req, ipc_reply_to, IpcReqMeta, MK_IPC_NO_WAIT};
use nonos_libc::mk_uptime_ms;
use nonos_serve_wire::EBADF;

use super::answer::{answer, refused};
use super::aside::set_aside;
use super::aside_queue::KEPT_MAX as ASIDE_MAX;
use super::owner::{look, owns};
use super::served::SERVED;
use crate::linux::net::sock;

const OWN_INBOX: u64 = 0;
/// Requests taken in one turn; the kernel lets a caller have 8 waiting.
/// Frames kept for the input pump count apart, up to ASIDE_MAX.
const BATCH: usize = 16;
/// The desktop shell, the one sender a save now is answered for.
const SHELL: &[u8] = b"desktop_shell";

/// How often the serve loop looks while a connection is open, until the
/// kernel wakes it when a frame arrives.
const POLL_MS: u64 = 20;

pub fn pump() {
    let mut served = SERVED.0.borrow_mut();
    let Some(s) = served.as_mut() else { return };
    let now = u64::try_from(mk_uptime_ms()).unwrap_or(0);
    look(s, now, None);
    let (mut asked, mut kept) = (0, 0);
    while asked < BATCH && kept < ASIDE_MAX {
        let mut meta = IpcReqMeta::default();
        let Some(n) = next(&mut s.buf, &mut meta) else { break };
        /* No answer is owed, that of so not SERVE_ONE: kept for the input pump. */
        if meta.request == 0 {
            if let Some(frame) = s.buf.get(..n) {
                let _ = set_aside(meta.sender, frame);
            }
            kept += 1;
            continue;
        }
        asked += 1;
        // The shell's save now, before a lock or Power Off (keep/run.rs):
        // answered to the shell alone, as the kernel names the sender.
        if nonos_serve_wire::save::is_save(&s.buf[..n]) {
            let shell = nonos_app_skeleton::discover::lookup_service(SHELL)
                .is_some_and(|r| r.pid == meta.sender);
            let saved = nonos_serve_wire::save::answer(&s.buf[..n], shell, |_| {
                crate::linux::keep::save_now()
            });
            reply(meta.request, &saved);
            continue;
        }
        // The paired window's file call, on the same inbox (boxcall.rs).
        if nonos_serve_wire::boxed::is_box(&s.buf[..n]) {
            let mine = owns(&mut s.owner, s.field.name().as_bytes(), meta.sender);
            reply(meta.request, &super::boxcall::call(&s.buf[..n], mine));
            continue;
        }
        if !owns(&mut s.owner, s.field.name().as_bytes(), meta.sender) {
            reply(meta.request, &answer(refused(&s.buf[..n]), EBADF, &[]));
            continue;
        }
        look(s, now, Some(meta.sender));
        let frame = &s.buf[..n];
        sock::with(|t| s.server.ask(t, meta.sender, meta.request, frame, now));
    }
    sock::with(|t| s.server.settle(t, now));
    s.server.out.drain(..).for_each(|(request, frame)| reply(request, &frame));
}

/// While a connection is open the loop waits POLL_MS at most, not 250.
pub fn wake_ms() -> Option<u64> {
    SERVED.0.borrow().as_ref().and_then(|s| s.server.conn.as_ref()).map(|_| POLL_MS)
}

/// The next frame in the inbox, taken into `buf`: its length, or None.
fn next(buf: &mut [u8], meta: &mut IpcReqMeta) -> Option<usize> {
    let n = ipc_recv_req(OWN_INBOX, &mut buf[..], MK_IPC_NO_WAIT, meta);
    usize::try_from(n).ok()
}

fn reply(request: u64, frame: &[u8]) {
    let _ = ipc_reply_to(request, frame.as_ref());
}
