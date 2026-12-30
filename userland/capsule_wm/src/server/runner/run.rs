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

use alloc::format;
use alloc::vec;
use core::sync::atomic::{AtomicU32, Ordering};

use nonos_libc::{ipc_recv_from, mk_uptime_ms};

use crate::protocol::questions_first::{questions_first, Took};
use crate::protocol::{parse, HDR_LEN, IPC_PAYLOAD_MAX, OP_QUERY_FOCUS};
use crate::server::display_refresh::{places, refresh};
use crate::server::focus_notify::tell_if_moved;
use crate::server::keys_notify::resend_owed;
use crate::server::notify_fanout::resend_pending;
use crate::server::respond;
use crate::server::tell_compositor::resync;
use crate::state::Context;

use super::constants::{
    OWED_RECV_TIMEOUT_MS, RECV_NO_WAIT, RECV_TIMEOUT_MS, SERVICE_INBOX, SWEEP_INTERVAL_TICKS,
};
use super::dispatch::dispatch;
use super::held_long::{held_long, said_at};
use super::sweep_dead::sweep_dead;

/// A message read while focus questions were answered, its bytes left in
/// the second buffer, served next.
#[derive(Clone, Copy)]
struct Held {
    len: usize,
    sender: u32,
}

pub fn run(mut ctx: Context) -> ! {
    let mut rx = vec![0u8; HDR_LEN + IPC_PAYLOAD_MAX];
    let mut tx = vec![0u8; HDR_LEN + IPC_PAYLOAD_MAX];
    let mut ahead = vec![0u8; HDR_LEN + IPC_PAYLOAD_MAX];
    let mut held: Option<Held> = None;
    let mut sweep_ticks = 0u32;
    loop {
        sweep_ticks = sweep_ticks.wrapping_add(1);
        if sweep_ticks.is_multiple_of(SWEEP_INTERVAL_TICKS) {
            refresh(&mut ctx);
            let was = ctx.focus.current();
            sweep_dead(&mut ctx);
            answer_waiting(&mut ctx, &mut held, &mut ahead, &mut tx);
            tell_if_moved(&mut ctx, was);
        }
        resync(&mut ctx);
        resend_owed(&mut ctx);
        resend_pending(&mut ctx);
        // A restack owed to the compositor is due within its backoff, and a
        // notice owed to a full inbox is offered again soon; the idle wait
        // would otherwise stretch either to its full length.
        let owed = ctx.restack.owed() || !ctx.owed_keys.is_empty() || !ctx.pending.is_empty();
        let wait = if owed { OWED_RECV_TIMEOUT_MS } else { RECV_TIMEOUT_MS };
        let mut sender_pid = 0u32;
        let n = match held.take() {
            Some(h) => {
                rx[..h.len].copy_from_slice(&ahead[..h.len]);
                sender_pid = h.sender;
                h.len as i64
            }
            None => ipc_recv_from(SERVICE_INBOX, &mut rx[..], wait, &mut sender_pid, None),
        };
        if n <= 0 || sender_pid == 0 {
            continue;
        }
        let (req, body) = match parse(&rx[..n as usize]) {
            Ok(parsed) => parsed,
            Err((code, req)) => {
                let _ = respond::status(sender_pid, &req, code, &mut tx);
                continue;
            }
        };
        if places(req.op) {
            refresh(&mut ctx);
        }
        let (op, started) = (req.op, mk_uptime_ms());
        let was = ctx.focus.current();
        dispatch(&mut ctx, sender_pid, req, body, &mut tx);
        answer_waiting(&mut ctx, &mut held, &mut ahead, &mut tx);
        tell_if_moved(&mut ctx, was);
        say_if_held(op, sender_pid, mk_uptime_ms().saturating_sub(started));
    }
}

/// Answer every focus question already in the queue from the state as it is
/// now, before anyone is told of a change (protocol/questions_first.rs); the
/// first other message is held in `ahead`, served next.
fn answer_waiting(ctx: &mut Context, held: &mut Option<Held>, ahead: &mut [u8], tx: &mut [u8]) {
    let next = |buf: &mut [u8]| {
        let mut sender = 0u32;
        let n = ipc_recv_from(SERVICE_INBOX, buf, RECV_NO_WAIT, &mut sender, None);
        if n <= 0 || sender == 0 {
            return Took::Empty;
        }
        let len = n as usize;
        Took::Message(Held { len, sender }, is_focus_question(&buf[..len]))
    };
    let answer = |buf: &[u8], h: &Held| {
        if let Ok((req, _)) = parse(&buf[..h.len]) {
            crate::server::handlers::query_focus::handle(ctx, h.sender, &req, tx);
        }
    };
    let _ = questions_first(held, ahead, next, answer);
}

/// Whether `msg` is a focus question, as dispatch answers one.
fn is_focus_question(msg: &[u8]) -> bool {
    parse(msg).is_ok_and(|(req, body)| req.op == OP_QUERY_FOCUS && body.is_empty())
}

/// Requests that held the queue past the wait of the input router.
static HELD_LONG: AtomicU32 = AtomicU32::new(0);

/// Say a request of `op` from `sender` that took `ms`, as held_long.rs rules.
fn say_if_held(op: u16, sender: u32, ms: i64) {
    let ms = ms.max(0) as u64;
    if !held_long(ms) {
        return;
    }
    let n = HELD_LONG.fetch_add(1, Ordering::Relaxed).saturating_add(1);
    if said_at(n) {
        let line = format!("[WM] op {op} from pid {sender} held the queue {ms} ms ({n} so far)\n");
        let _ = nonos_libc::slice::bytes::debug_line(line.as_bytes());
    }
}
