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

//! A controller that answers an I/O command with any status word, or fills
//! the I/O completion ring at random: every request ends within the
//! kernel's wait, sends a command at most 1 + RETRIES times, and answers
//! either success or a status a client can read. The queue is the same for
//! every request, as on a drive, so what one leaves behind meets the next.

use super::constants::{IO_ENTRIES, KERNEL_WAIT_MS};
use super::model::io_queue;
use super::retry::{worth_retrying, RETRIES};
use super::IoQueue;
use crate::admin::Completion;
use crate::completion_tests::entry;
use crate::fake::registers;
use crate::hostile_rig::Rng;
use crate::protocol::{device_status, E_IO, E_NODEV, E_TIMEDOUT};
use crate::regs::Regs;

/// Post `c` `ahead` slots past the queue's head, its phase tag the one the
/// controller writes there on this pass (the cursor's own, or the other
/// past the wrap), or with `stale` the one it wrote on the last.
fn post_ahead(io: &IoQueue, ahead: u16, mut c: Completion, stale: bool) {
    let slot = (io.cursor.head + ahead) % IO_ENTRIES;
    let wrapped = io.cursor.head + ahead >= IO_ENTRIES;
    c.status = (c.status & !1) | ((io.cursor.phase != wrapped) != stale) as u16;
    let at = io.cq.user_va() + slot as u64 * 16;
    // SAFETY: `slot` is below IO_ENTRIES, whose 16-byte entries the
    // queue's 4 KiB completion region holds.
    unsafe { core::ptr::write_volatile(at as *mut Completion, c) };
}

/// The command id the queue gives `n` commands on.
fn cid_after(cid: u16, n: u16) -> u16 {
    (0..n).fold(cid, |c, _| c.wrapping_add(1).max(1))
}

/// One read of one block, timed on the scripted clock: its reply status
/// (0 for success), the commands it sent, and the milliseconds it took.
fn read(io: &mut IoQueue, regs: Regs) -> (i32, u16, u64) {
    let (tail, start) = (io.sq_tail, nonos_libc::mk_uptime_ms());
    let r = io.retried(0, |io| io.transfer(regs, 0, 1, false));
    let took = (nonos_libc::mk_uptime_ms() - start) as u64;
    let status = r.map_or_else(|e| io.failure_status(e), |()| 0);
    (status, (io.sq_tail + IO_ENTRIES - tail) % IO_ENTRIES, took)
}

/// A status a client can read: success, a plain errno, or the controller's
/// own status in the range above the errnos (`device_status`).
fn readable(status: i32) -> bool {
    let device = (-status) & !0x7ff == -device_status(0, 0);
    matches!(status, 0 | E_IO | E_NODEV | E_TIMEDOUT) || device
}

#[test]
fn every_status_word_is_answered_and_retried_as_it_says() {
    nonos_libc::set_clock(100);
    let (regs, mut io) = (registers(), io_queue());
    for s in 0..=u16::MAX {
        // The same word for the command and both of its retries.
        for k in 0..=RETRIES as u16 {
            post_ahead(&io, k, entry(cid_after(io.cid, k), 1, 0, s), false);
        }
        let (status, sent, took) = read(&mut io, regs);
        let (sct, sc) = (((s >> 9) & 7) as u8, ((s >> 1) & 0xff) as u8);
        let (want, sends) = match s >> 1 {
            0 => (0, 1),
            _ if worth_retrying(s) => (device_status(sct, sc), 1 + RETRIES as u16),
            _ => (device_status(sct, sc), 1),
        };
        assert_eq!((status, sent), (want, sends), "status word {s:#06x}");
        assert!(took < KERNEL_WAIT_MS, "status word {s:#06x} took {took} ms");
        assert!(io.out.is_none(), "status word {s:#06x} left a command out");
    }
}

/// A ring the controller filled at random, entries leaning toward this
/// queue, the next command ids and a phase the driver would take.
fn hostile_ring(io: &IoQueue, r: &mut Rng) {
    let near = [io.cid, cid_after(io.cid, 1), cid_after(io.cid, 2), io.out.unwrap_or(0)];
    for k in 0..IO_ENTRIES {
        let v = r.next();
        let cid = if v & 3 == 0 { (v >> 8) as u16 } else { near[(v >> 2) as usize & 3] };
        let sq = if v & 0x30 == 0 { (v >> 24) as u16 } else { 1 };
        let mut status = (v >> 32) as u16;
        if v & 0xc0 != 0 {
            status &= 1 | (v >> 48) as u16 & 0x8000;
        }
        // A slot left as the last pass wrote it ends the controller's run.
        post_ahead(io, k, entry(cid, sq, (v >> 40) as u16, status), v & 0xf00 == 0);
    }
}

#[test]
fn a_hostile_io_ring_never_holds_a_request_past_the_kernels_wait() {
    nonos_libc::set_clock(500);
    let (regs, mut io) = (registers(), io_queue());
    let mut r = Rng(0x5eed_0fd1_5c0b_ad00);
    // Success, a device status, a command given up on.
    let mut seen = [0u32; 3];
    for round in 0..4_000 {
        let out_before = io.out;
        hostile_ring(&io, &mut r);
        let (status, sent, took) = read(&mut io, regs);
        assert!(took < KERNEL_WAIT_MS, "round {round}: {took} ms");
        assert!(readable(status), "round {round}: answered {status}");
        assert!(sent as u32 <= 1 + RETRIES, "round {round}: {sent} sends");
        assert!(io.cursor.head < IO_ENTRIES, "round {round}");
        // A command still out holds the queue: none is sent behind it.
        if out_before.is_some() && io.out == out_before {
            assert_eq!(sent, 0, "round {round}: sent behind a command still out");
        }
        seen[match status {
            0 => 0,
            E_TIMEDOUT => 2,
            _ => 1,
        }] += 1;
    }
    assert!(seen.iter().all(|&n| n > 200), "outcomes reached: {seen:?}");
}
