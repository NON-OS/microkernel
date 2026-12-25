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

//! One request to a capsule and its reply, under the generation of the capsule.

use super::super::state::CapsuleState;
use super::alloc::format;
use super::frame::{DecodedResponse, ResponseBytes, TransportError};
use crate::ipc::nonos_channel::IpcMessage;
use crate::ipc::nonos_inbox;

const RECV_YIELDS: u32 = 50_000;

pub fn round_trip(
    request_id: u32,
    request: &[u8],
    sender_name: &str,
    reply_inbox: &str,
    state: &'static CapsuleState,
    decode: fn(&[u8]) -> Option<DecodedResponse<'_>>,
) -> Result<ResponseBytes, TransportError> {
    let gen_at_send = state.generation();
    if !state.is_alive() {
        return Err(TransportError::Dead);
    }
    // Whatever waits in the reply inbox came before this request, so it
    // answers nothing asked now: a capsule could plant a reply there with
    // the next id and have it taken (NKA-2026-111). The caller holds the
    // capsule transport lock, so no other request is waiting on it.
    while nonos_inbox::try_dequeue_existing(reply_inbox).is_some() {}
    let target = format!("proc.{}", state.pid());
    let msg = IpcMessage::new(sender_name, &target, request)
        .map_err(|_| TransportError::TransportFailure)?;
    match nonos_inbox::try_enqueue_strict(&target, msg) {
        Ok(()) => {
            // Unconditional: wake_process is state-checked and idempotent,
            // and the sleep-map gate strands a receiver that is Sleeping
            // without a map entry.
            crate::sched::wake_process(state.pid());
        }
        // Owner exited between the liveness check above and the enqueue,
        // or the inbox was already unregistered: the capsule is gone from
        // the view of this caller, `Dead`, so clients map one errno path.
        Err(nonos_inbox::StrictEnqueueError::MissingInbox)
        | Err(nonos_inbox::StrictEnqueueError::DeadOwner) => {
            return Err(TransportError::Dead);
        }
        Err(nonos_inbox::StrictEnqueueError::QueueFull(_)) => {
            return Err(TransportError::TransportFailure);
        }
    }
    let capsule = nonos_inbox::sender_group(&target);
    let started_ms = crate::time::timestamp_millis();
    let started_ns = crate::time::monotonic_ns();
    let _waiting = super::super::waiting::Waiting::on(reply_inbox);
    for round in 0..RECV_YIELDS {
        // A caller killed meanwhile returns now, the guard of its lock dropped on
        // the way out; it says nothing of the capsule, which may be up.
        let killed = crate::process::current_pid()
            .is_some_and(|p| crate::process::scheduler::selection::is_dead(p));
        if killed {
            return Err(TransportError::TransportFailure);
        }
        if !state.is_alive() {
            return Err(TransportError::Dead);
        }
        if state.generation() != gen_at_send {
            return Err(TransportError::Stale);
        }
        let mark = super::super::reply_wait::wake_mark();
        if let Some(reply) = nonos_inbox::try_dequeue_existing(reply_inbox) {
            // Only the capsule asked answers; anything else is dropped.
            if !super::super::reply_from::from_capsule(
                nonos_inbox::sender_group(&reply.from),
                capsule,
            ) {
                continue;
            }
            if state.generation() != gen_at_send {
                return Err(TransportError::Stale);
            }
            let resp = decode(&reply.data).ok_or(TransportError::ProtocolMismatch)?;
            if resp.request_id != request_id {
                continue;
            }
            return Ok(ResponseBytes { status: resp.status, body: resp.body.to_vec() });
        }
        if !super::super::reply_wait::pause(round, started_ms, started_ns, mark) {
            break;
        }
    }
    Err(TransportError::TransportFailure)
}
