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

//! A hydrate pass read through the panel's own exchange against a policy
//! service that is slow, silent, answers late, answers twice, or answers
//! the call before: the pass ends within one reply timeout per field, and
//! no answer meant for another field is ever stored as this one's value.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

use nonos_policy_proto::{Header, E_NOT_READY, E_OK, HDR_LEN, IPC_PAYLOAD_MAX, KIND_U8, OP_GET};

use crate::ipc::error::IpcError;
use crate::ipc::exchange::exchange;
use crate::ipc::hydrate_pass::hydrate_fields;

/// The reply timeout of the panel (ipc/timeout.rs), on the model clock.
const TIMEOUT_MS: u64 = 500;
const FIELDS: [u32; 6] = [0x0101, 0x0102, 0x0103, 0x0104, 0x0105, 0x0106];

/// The value the service holds for `field`.
fn held(field: u32) -> u8 {
    (field & 0xff) as u8
}

fn reply_bytes(field: u32) -> Vec<u8> {
    reply_with(field, E_OK)
}

fn reply_with(field: u32, status: u16) -> Vec<u8> {
    let hdr = Header { op: OP_GET, field, kind: KIND_U8, status, payload_len: 1 };
    let mut out = vec![0u8; HDR_LEN + 1];
    hdr.encode(&mut out[..HDR_LEN]);
    out[HDR_LEN] = held(field);
    out
}

#[derive(Clone, Copy)]
enum Service {
    /// Each answer takes this long; past the timeout the call gets none.
    Slow(u64),
    Silent,
    /// Each answer comes after its call gave up, waiting for the next one.
    Late,
    /// Each answer comes twice.
    Twice,
    /// From the second call on, the answer is the one for the call before.
    Previous,
    /// Each field answered at once, not restored yet.
    Refusing,
}

/// The pass against `service`: what it stored, reads made, time spent on
/// the model clock, and the first failure.
fn pass(service: Service) -> (Vec<(u32, u8)>, usize, u64, Option<IpcError>) {
    let (clock, reads) = (Cell::new(0u64), Cell::new(0usize));
    let queued: RefCell<VecDeque<Vec<u8>>> = RefCell::new(VecDeque::new());
    let last: Cell<Option<u32>> = Cell::new(None);
    let mut stored = Vec::new();
    let get = |field: u32| {
        reads.set(reads.get() + 1);
        let mut rx = [0u8; IPC_PAYLOAD_MAX];
        let send = |_tx: &[u8], rx: &mut [u8]| {
            let answer = match service {
                Service::Slow(ms) if ms > TIMEOUT_MS => {
                    clock.set(clock.get() + TIMEOUT_MS);
                    None
                }
                Service::Slow(ms) => {
                    clock.set(clock.get() + ms);
                    Some(reply_bytes(field))
                }
                Service::Silent => {
                    clock.set(clock.get() + TIMEOUT_MS);
                    None
                }
                Service::Late => {
                    clock.set(clock.get() + TIMEOUT_MS);
                    let came = queued.borrow_mut().pop_front();
                    queued.borrow_mut().push_back(reply_bytes(field));
                    came
                }
                Service::Twice => {
                    clock.set(clock.get() + 1);
                    let mut q = queued.borrow_mut();
                    q.push_back(reply_bytes(field));
                    q.push_back(reply_bytes(field));
                    q.pop_front()
                }
                Service::Refusing => {
                    clock.set(clock.get() + 1);
                    Some(reply_with(field, E_NOT_READY))
                }
                Service::Previous => {
                    clock.set(clock.get() + 1);
                    let answer = last.get().unwrap_or(field);
                    last.set(Some(field));
                    Some(reply_bytes(answer))
                }
            };
            match answer {
                Some(bytes) => {
                    rx[..bytes.len()].copy_from_slice(&bytes);
                    bytes.len() as i64
                }
                None => 0,
            }
        };
        exchange((OP_GET, field, KIND_U8), &[], &mut rx, send)
            .map(|reply| reply.payload.first().copied().unwrap_or(0))
    };
    let err = hydrate_fields(&FIELDS, get, |field, value| stored.push((field, value)));
    (stored, reads.get(), clock.get(), err)
}

fn bound() -> u64 {
    FIELDS.len() as u64 * TIMEOUT_MS
}

/// Every value stored is the one the service holds for that field.
fn all_true(stored: &[(u32, u8)]) -> bool {
    stored.iter().all(|&(field, value)| value == held(field))
}

#[test]
fn a_service_that_answers_in_time_is_read_whole() {
    let (stored, reads, spent, err) = pass(Service::Slow(40));
    assert_eq!((stored.len(), reads), (FIELDS.len(), FIELDS.len()));
    assert!(err.is_none());
    assert!(all_true(&stored) && spent <= bound());
}

#[test]
fn a_slow_or_silent_service_ends_the_pass_at_its_first_timeout() {
    for service in [Service::Slow(TIMEOUT_MS + 1), Service::Silent] {
        let (stored, reads, spent, err) = pass(service);
        assert_eq!((stored.len(), reads), (0, 1));
        assert!(err == Some(IpcError::RecvTimeout));
        assert_eq!(spent, TIMEOUT_MS, "one timeout, not one per field");
    }
}

#[test]
fn an_answer_that_comes_after_its_call_is_never_the_next_fields_value() {
    let (stored, _, spent, err) = pass(Service::Late);
    assert!(stored.is_empty(), "{stored:?}");
    assert!(err.is_some() && spent <= bound());
}

#[test]
fn an_answer_given_twice_is_stored_once_and_only_for_its_field() {
    let (stored, _, spent, _) = pass(Service::Twice);
    assert!(all_true(&stored), "{stored:?}");
    assert!(stored.iter().filter(|s| s.0 == FIELDS[0]).count() == 1);
    assert!(spent <= bound());
}

#[test]
fn the_answer_to_the_call_before_is_refused() {
    let (stored, reads, spent, err) = pass(Service::Previous);
    assert!(all_true(&stored), "{stored:?}");
    assert_eq!(stored.len(), 1, "only the first call's answer is its own");
    assert_eq!(reads, FIELDS.len());
    assert!(err == Some(IpcError::BadHeader));
    assert!(spent <= bound());
}

#[test]
fn the_panel_calls_through_this_exchange() {
    let call = include_str!("../../../capsule_settings/src/settings/ipc/call.rs");
    assert!(call.contains("let reply = exchange((op, field, kind), req_payload, rx, send)?;"));
    assert!(call.contains("ipc_call(port as u64, tx, rx, REPLY_TIMEOUT_MS)"));
}

#[test]
fn a_field_the_service_refuses_stores_nothing_and_the_rest_are_asked() {
    let (stored, reads, _, err) = pass(Service::Refusing);
    assert!(stored.is_empty(), "{stored:?}");
    assert_eq!(reads, FIELDS.len());
    assert!(err == Some(IpcError::Status(E_NOT_READY)));
}
