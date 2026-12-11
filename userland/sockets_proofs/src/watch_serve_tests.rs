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
//! net.sockets' readiness push end to end through its own source: client
//! WATCH, UNWATCH and ARM, the doorbells of the net.core taken and ARMed, and the
//! doorbells it rings in client threads, with net.core played by the
//! shim responder and every send to a thread kept by the shim.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};

use nonos_libc::{
    end_pid, reset_push, revive_all, serial, set_group, set_responder, set_send_answer,
    set_service, take_sent,
};

use crate::fresh_table::fresh;
use crate::protocol::{E_BAD_KIND, E_BAD_LEN, E_BAD_WAITER, E_NOT_BOUND, E_NO_HANDLE};
use crate::sockets::{Kind, LocalAddr4, SocketKey, SOCKETS};
use crate::state;
use crate::watch::doorbell::{encode, ENTRY, HEADER};
use crate::watch::doorbell_read::{decode_header, entry};
use crate::watch::fan::token_of;
use crate::watch::serve;
use crate::watch::table::{Ready, HUP, READ, WRITE};

const NTCP: u32 = 0x4E54_4350;
const NUDP: u32 = 0x4E55_4450;
const CORE: u32 = 40;
/// A client process, its socket thread and its waiter thread.
const APP: u32 = 500;
const WAITER: u32 = 501;

/// What net.sockets asked of net.core: magic, op, body.
type Seen = Arc<Mutex<Vec<(u32, u16, Vec<u8>)>>>;

/// net.core as these proofs play it: WATCH answers `level`, UNWATCH is
/// fine, and each ARM answers the next doorbell in `arms` (none: empty),
/// or fails while `arm_fails` is set.
struct Core {
    seen: Seen,
    level: Arc<Mutex<u8>>,
    arms: Arc<Mutex<VecDeque<Vec<Ready>>>>,
    arm_fails: Arc<Mutex<bool>>,
}

fn frame(magic: u32, op: u16, errno: u16, payload: &[u8]) -> Vec<u8> {
    let mut r = vec![0u8; 20 + payload.len()];
    r[0..4].copy_from_slice(&magic.to_le_bytes());
    r[4..6].copy_from_slice(&1u16.to_le_bytes());
    r[6..8].copy_from_slice(&op.to_le_bytes());
    r[8..10].copy_from_slice(&errno.to_le_bytes());
    r[16..20].copy_from_slice(&(payload.len() as u32).to_le_bytes());
    r[20..].copy_from_slice(payload);
    r
}

fn doorbell(seq: u64, entries: &[Ready]) -> Vec<u8> {
    let mut buf = vec![0u8; HEADER + entries.len() * ENTRY];
    let n = encode(4476, seq, false, entries, &mut buf).unwrap();
    buf.truncate(n);
    buf
}

/// Everything a proof needs, set up and held: the table emptied, the shim
/// reset, net.core found at CORE, and APP and WAITER one process.
struct World {
    _t: MutexGuard<'static, ()>,
    _s: MutexGuard<'static, ()>,
    core: Core,
}

fn world() -> World {
    let t = fresh();
    let s = serial();
    reset_push();
    revive_all();
    set_service(b"net.tcp", 4476, CORE);
    set_service(b"net.udp", 4472, CORE);
    set_service(b"net.dns", 4490, 41);
    assert!(state::discover());
    set_group(APP, APP);
    set_group(WAITER, APP);
    let core = Core {
        seen: Arc::new(Mutex::new(Vec::new())),
        level: Arc::new(Mutex::new(0)),
        arms: Arc::new(Mutex::new(VecDeque::new())),
        arm_fails: Arc::new(Mutex::new(false)),
    };
    let (seen, level, arms, fails) =
        (core.seen.clone(), core.level.clone(), core.arms.clone(), core.arm_fails.clone());
    set_responder(move |_ep, req| {
        let magic = u32::from_le_bytes([req[0], req[1], req[2], req[3]]);
        let op = u16::from_le_bytes([req[6], req[7]]);
        seen.lock().unwrap().push((magic, op, req[20..].to_vec()));
        match (magic, op) {
            (NTCP, 11) | (NUDP, 7) => frame(magic, op, 0, &[*level.lock().unwrap()]),
            (NTCP, 12) | (NUDP, 8) => frame(magic, op, 0, &[]),
            (NTCP, 13) if *fails.lock().unwrap() => frame(magic, op, 3, &[]),
            (NTCP, 13) => {
                let next = arms.lock().unwrap().pop_front().unwrap_or_default();
                frame(magic, op, 0, &doorbell(0, &next))
            }
            _ => frame(magic, op, 3, &[]),
        }
    });
    // The table of the service lives as long as the process, as the capsule
    // does: whatever an earlier proof left outstanding or owed is ARMed and
    // settled before this one, so each starts with nothing out.
    serve::settle();
    for tid in [APP, WAITER] {
        let mut out = [0u8; 4096];
        let _ = serve::arm(tid, &0u64.to_le_bytes(), &mut out);
    }
    let _ = take_sent();
    World { _t: t, _s: s, core }
}

fn stream(pid: u32, transport: u32) -> SocketKey {
    let key = SOCKETS.open(pid, Kind::Stream).expect("a socket");
    SOCKETS.with(key, |s| s.transport_handle = transport).expect("held");
    key
}

fn watch_body(handle: u32, interest: u8, token: u64, waiter: u32) -> Vec<u8> {
    let mut b = vec![0u8; 20];
    b[0..4].copy_from_slice(&handle.to_le_bytes());
    b[4] = interest;
    b[8..16].copy_from_slice(&token.to_le_bytes());
    b[16..20].copy_from_slice(&waiter.to_le_bytes());
    b
}

/// The doorbells delivered to threads: (thread, seq, entries).
fn rung() -> Vec<(u32, u64, Vec<Ready>)> {
    take_sent()
        .into_iter()
        .map(|s| {
            let h = decode_header(&s.bytes).expect("a doorbell a client accepts");
            assert_eq!(h.port, 4460);
            (s.pid, h.seq, (0..h.count).map(|i| entry(&s.bytes, &h, i).unwrap()).collect())
        })
        .collect()
}

fn arm_as(tid: u32, seq: u64) -> Vec<Ready> {
    let mut out = [0u8; 4096];
    let n = serve::arm(tid, &seq.to_le_bytes(), &mut out).unwrap();
    let h = decode_header(&out[..n]).unwrap();
    assert_eq!(h.seq, 0);
    (0..h.count).map(|i| entry(&out[..n], &h, i).unwrap()).collect()
}

#[test]
fn a_watch_rings_its_waiter_when_net_core_says_the_socket_rose() {
    let w = world();
    let key = stream(APP, 7);
    assert_eq!(serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)), Ok(0));
    {
        let seen = w.core.seen.lock().unwrap();
        let (magic, op, body) = seen.last().unwrap();
        assert_eq!((*magic, *op), (NTCP, 11), "net.core's WATCH, on the transport");
        assert_eq!(&body[0..4], &7u32.to_le_bytes());
        assert_eq!(&body[8..16], &token_of(key).to_le_bytes(), "the socket's key as token");
    }
    let bell = doorbell(5, &[Ready { token: token_of(key), bits: READ }]);
    assert!(serve::from_core(CORE, &bell));
    let seen = w.core.seen.lock().unwrap().clone();
    assert_eq!(
        seen.last().map(|(m, o, b)| (*m, *o, b.clone())),
        Some((NTCP, 13, 5u64.to_le_bytes().to_vec()))
    );
    let r = rung();
    assert_eq!(r.len(), 1);
    assert_eq!((r[0].0, r[0].2.clone()), (WAITER, vec![Ready { token: 99, bits: READ }]));
    assert!(!serve::owed());
}

#[test]
fn a_doorbell_from_anyone_but_net_core_is_not_taken() {
    let _w = world();
    let key = stream(APP, 7);
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    let bell = doorbell(5, &[Ready { token: token_of(key), bits: READ }]);
    assert!(!serve::from_core(APP, &bell));
    assert!(!serve::from_core(0, &bell));
    assert!(rung().is_empty());
}

#[test]
fn a_waiter_outside_the_callers_process_is_refused() {
    let w = world();
    let key = stream(APP, 7);
    set_group(77, 77);
    assert_eq!(serve::watch(APP, &watch_body(key.handle, READ, 1, 77)), Err(E_BAD_WAITER));
    end_pid(78);
    assert_eq!(serve::watch(APP, &watch_body(key.handle, READ, 1, 78)), Err(E_BAD_WAITER));
    assert!(w.core.seen.lock().unwrap().is_empty(), "nothing asked of net.core");
}

#[test]
fn a_watch_names_a_held_socket_a_valid_interest_and_a_transport_that_can_be_watched() {
    let _w = world();
    let key = stream(APP, 7);
    assert_eq!(serve::watch(APP, &watch_body(key.handle + 1, READ, 1, WAITER)), Err(E_NO_HANDLE));
    assert_eq!(serve::watch(WAITER, &watch_body(key.handle, READ, 1, WAITER)), Err(E_NO_HANDLE));
    assert_eq!(serve::watch(APP, &watch_body(key.handle, 0, 1, WAITER)), Err(E_BAD_LEN));
    assert_eq!(serve::watch(APP, &watch_body(key.handle, HUP, 1, WAITER)), Err(E_BAD_LEN));
    assert_eq!(serve::watch(APP, &watch_body(key.handle, READ, 1, WAITER)[..19]), Err(E_BAD_LEN));
    let dgram = SOCKETS.open(APP, Kind::Datagram).unwrap();
    assert_eq!(serve::watch(APP, &watch_body(dgram.handle, READ, 1, WAITER)), Err(E_NOT_BOUND));
    let mix = SOCKETS.open(APP, Kind::Mixnet).unwrap();
    assert_eq!(serve::watch(APP, &watch_body(mix.handle, READ, 1, WAITER)), Err(E_BAD_KIND));
}

#[test]
fn a_bound_datagram_socket_is_watched_by_its_port() {
    let w = world();
    let key = SOCKETS.open(APP, Kind::Datagram).unwrap();
    SOCKETS.with(key, |s| s.local = Some(LocalAddr4 { port: 5353 })).unwrap();
    *w.core.level.lock().unwrap() = WRITE;
    assert_eq!(serve::watch(APP, &watch_body(key.handle, READ | WRITE, 3, WAITER)), Ok(WRITE));
    let seen = w.core.seen.lock().unwrap();
    let (magic, op, body) = seen.last().unwrap();
    assert_eq!((*magic, *op, &body[0..2]), (NUDP, 7, &5353u16.to_le_bytes()[..]));
}

#[test]
fn a_doorbell_the_waiter_lost_comes_back_in_its_arm() {
    let _w = world();
    let key = stream(APP, 7);
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    serve::from_core(CORE, &doorbell(5, &[Ready { token: token_of(key), bits: READ }]));
    assert_eq!(rung().len(), 1);
    // The waiter was in a call when it landed: ARM(0) gets it again.
    assert_eq!(arm_as(WAITER, 0), vec![Ready { token: 99, bits: READ }]);
    // The ARM of Another thread holds nothing of those of WAITER.
    assert_eq!(arm_as(APP, 0), vec![]);
}

#[test]
fn what_rises_while_a_doorbell_is_out_comes_in_the_arm_reply() {
    let _w = world();
    let a = stream(APP, 7);
    let b = stream(APP, 8);
    serve::watch(APP, &watch_body(a.handle, READ, 1, WAITER)).unwrap();
    serve::watch(APP, &watch_body(b.handle, WRITE, 2, WAITER)).unwrap();
    serve::from_core(CORE, &doorbell(5, &[Ready { token: token_of(a), bits: READ }]));
    let seq = rung()[0].1;
    serve::from_core(CORE, &doorbell(6, &[Ready { token: token_of(b), bits: WRITE }]));
    assert!(rung().is_empty(), "one doorbell out per waiter");
    assert_eq!(arm_as(WAITER, seq), vec![Ready { token: 2, bits: WRITE }]);
}

#[test]
fn what_net_cores_arm_reply_carries_is_fanned_out_too() {
    let w = world();
    let a = stream(APP, 7);
    let b = stream(APP, 8);
    serve::watch(APP, &watch_body(a.handle, READ, 1, WAITER)).unwrap();
    serve::watch(APP, &watch_body(b.handle, READ, 2, WAITER)).unwrap();
    w.core.arms.lock().unwrap().push_back(vec![Ready { token: token_of(b), bits: READ }]);
    serve::from_core(CORE, &doorbell(5, &[Ready { token: token_of(a), bits: READ }]));
    let r = rung();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].2, vec![Ready { token: 1, bits: READ }, Ready { token: 2, bits: READ }]);
}

#[test]
fn a_full_inbox_is_rung_again_next_turn_with_nothing_lost() {
    let _w = world();
    let key = stream(APP, 7);
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    set_send_answer(|_| -16);
    serve::from_core(CORE, &doorbell(5, &[Ready { token: token_of(key), bits: READ }]));
    assert!(rung().is_empty());
    assert!(serve::owed(), "a retry is owed");
    set_send_answer(|_| 0);
    serve::settle();
    let r = rung();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].2, vec![Ready { token: 99, bits: READ }]);
    assert!(!serve::owed());
}

#[test]
fn a_waiter_thread_that_ended_takes_its_watches_with_it() {
    let _w = world();
    let key = stream(APP, 7);
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    end_pid(WAITER);
    serve::from_core(CORE, &doorbell(5, &[Ready { token: token_of(key), bits: READ }]));
    assert!(rung().is_empty());
    assert!(!serve::owed(), "nothing retried for a thread that is gone");
    revive_all();
    serve::from_core(CORE, &doorbell(6, &[Ready { token: token_of(key), bits: HUP }]));
    assert!(rung().is_empty(), "its watch went with it");
}

#[test]
fn a_failed_arm_to_net_core_is_sent_again_next_turn() {
    let w = world();
    let key = stream(APP, 7);
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    *w.core.arm_fails.lock().unwrap() = true;
    serve::from_core(CORE, &doorbell(5, &[Ready { token: token_of(key), bits: READ }]));
    assert_eq!(rung().len(), 1, "the client is rung all the same");
    assert!(serve::owed());
    *w.core.arm_fails.lock().unwrap() = false;
    w.core.seen.lock().unwrap().clear();
    serve::settle();
    let seen = w.core.seen.lock().unwrap().clone();
    assert_eq!(seen, vec![(NTCP, 13, 5u64.to_le_bytes().to_vec())], "the same seq, ARMed again");
    assert!(!serve::owed());
}

#[test]
fn a_read_that_found_nothing_arms_the_next_rise() {
    let _w = world();
    let key = stream(APP, 7);
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    let up = |seq| doorbell(seq, &[Ready { token: token_of(key), bits: READ }]);
    serve::from_core(CORE, &up(5));
    let seq = rung()[0].1;
    arm_as(WAITER, seq);
    // Told once; without an E_AGAIN the next rise is not news.
    serve::from_core(CORE, &up(6));
    assert!(rung().is_empty());
    serve::rearm_after(key, READ);
    serve::from_core(CORE, &up(7));
    assert_eq!(rung().len(), 1);
}

#[test]
fn unwatch_ends_both_hops_and_a_closing_socket_ends_this_one() {
    let w = world();
    let key = stream(APP, 7);
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    let sock = SOCKETS.with(key, |s| *s).unwrap();
    serve::unwatch(&sock, true);
    let seen = w.core.seen.lock().unwrap().clone();
    assert_eq!(seen.last().map(|(m, o, _)| (*m, *o)), Some((NTCP, 12)));
    serve::from_core(CORE, &doorbell(5, &[Ready { token: token_of(key), bits: READ }]));
    assert!(rung().is_empty());
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    w.core.seen.lock().unwrap().clear();
    serve::unwatch(&sock, false);
    assert!(w.core.seen.lock().unwrap().is_empty(), "the transport's close ends net.core's");
    serve::from_core(CORE, &doorbell(6, &[Ready { token: token_of(key), bits: READ }]));
    assert!(rung().is_empty());
}
