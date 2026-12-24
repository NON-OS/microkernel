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

//! A stream send net.tcp has no room for is held and answered later, so a
//! peer that stops reading never holds up another app's call. Before, the
//! serve loop offered the bytes again and again for up to ten seconds, and
//! every app's socket calls waited behind it.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use nonos_libc::{mk_uptime_ms, serial, set_responder, take_replies};

use crate::fresh_table::fresh;
use crate::protocol::{E_OK, OP_SEND};
use crate::server::handlers::send_held::{
    pump, send, waiting, Owed, E_SHORT_WRITE, SEND_DEADLINE_MS,
};
use crate::sockets::{Kind, SocketKey, SOCKETS};

const STUCK: u32 = 1;
const READING: u32 = 2;

/// Play net.tcp: the STUCK connection takes nothing until `reads` is set,
/// every other connection takes whole chunks. Counts the SENDs offered.
fn play(reads: Arc<AtomicBool>, offers: Arc<AtomicUsize>) {
    set_responder(move |_ep, req| {
        let handle = u32::from_le_bytes([req[20], req[21], req[22], req[23]]);
        let chunk = req.len() - 24;
        offers.fetch_add(1, Ordering::SeqCst);
        let took = match handle == STUCK && !reads.load(Ordering::SeqCst) {
            true => 0,
            false => chunk as u32,
        };
        let mut r = vec![0u8; 24];
        r[..8].copy_from_slice(&req[..8]);
        r[16..20].copy_from_slice(&4u32.to_le_bytes());
        r[20..24].copy_from_slice(&took.to_le_bytes());
        r
    });
}

fn stream(pid: u32, transport: u32) -> SocketKey {
    let s = SOCKETS.open(pid, Kind::Stream).unwrap();
    let key = SocketKey::of(pid, s.handle);
    SOCKETS.with(key, |s| s.transport_handle = transport);
    key
}

fn answers() -> Vec<(u64, u16)> {
    take_replies()
        .iter()
        .map(|r| (r.request, u16::from_le_bytes([r.bytes[8], r.bytes[9]])))
        .collect()
}

#[test]
fn a_peer_that_never_reads_holds_no_one_else() {
    let _t = fresh();
    let _s = serial();
    let _ = take_replies();
    let (reads, offers) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicUsize::new(0)));
    play(reads.clone(), offers.clone());
    let stuck = stream(70, STUCK);
    let other = stream(71, READING);
    let started = mk_uptime_ms();
    let owed = Owed { ipc: 31, request_id: 1 };
    assert_eq!(send(stuck, STUCK, &[7; 3000], owed), None, "held, not waited for");
    assert!(mk_uptime_ms() - started < 10, "the serve loop did not wait");
    assert_eq!(offers.load(Ordering::SeqCst), 1, "offered once, not again and again");
    let owed = Owed { ipc: 32, request_id: 2 };
    assert_eq!(
        send(other, READING, &[1; 3000], owed),
        Some(E_OK),
        "the second app is answered at once"
    );
    assert!(answers().is_empty(), "nothing owed to the stuck sender yet");
    pump(&mut [0u8; 64]);
    assert!(waiting() && answers().is_empty(), "still held while the peer reads nothing");
    reads.store(true, Ordering::SeqCst);
    pump(&mut [0u8; 64]);
    assert_eq!(answers(), vec![(31, E_OK)], "answered by its own call once taken");
    assert!(!waiting());
    SOCKETS.close(stuck);
    SOCKETS.close(other);
}

#[test]
fn a_send_held_past_its_deadline_is_a_short_write() {
    let _t = fresh();
    let _s = serial();
    let _ = take_replies();
    play(Arc::new(AtomicBool::new(false)), Arc::new(AtomicUsize::new(0)));
    let stuck = stream(72, STUCK);
    assert_eq!(send(stuck, STUCK, &[7; 100], Owed { ipc: 41, request_id: 3 }), None);
    nonos_libc::advance(SEND_DEADLINE_MS);
    pump(&mut [0u8; 64]);
    assert_eq!(answers(), vec![(41, E_SHORT_WRITE)]);
    assert!(!waiting());
    let _ = OP_SEND;
    SOCKETS.close(stuck);
}

#[test]
fn a_held_send_of_a_closed_socket_is_answered() {
    let _t = fresh();
    let _s = serial();
    let _ = take_replies();
    play(Arc::new(AtomicBool::new(false)), Arc::new(AtomicUsize::new(0)));
    let stuck = stream(73, STUCK);
    assert_eq!(send(stuck, STUCK, &[7; 100], Owed { ipc: 51, request_id: 4 }), None);
    SOCKETS.close(stuck);
    pump(&mut [0u8; 64]);
    assert_eq!(answers().len(), 1, "a closed socket's send is not left owed");
    assert!(!waiting());
}
