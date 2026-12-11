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

//! The futex call as it ships (call/futex, guest/threads/futex.rs,
//! serve/family_futex.rs) driven by any sequence of WAIT, WAIT_BITSET,
//! WAKE, WAKE_BITSET, REQUEUE, CMP_REQUEUE, WAKE_OP and raw operations from
//! eight threads, with stores to the words, timespecs, the clock moving,
//! threads ending and threads the kernel loses, all from the input. Each
//! call is answered as Linux answers it (futex_drive.rs), each wake answers
//! the queue of exactly the waiters Linux gives up (futex_queue.rs), oldest
//! first, never one twice and never more than the count; a waiter wakes
//! only on its word and a bitset it shares, a word that moved is EAGAIN,
//! and a timeout ends a wait at its deadline, never before and never lost.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_capsule_linux_proofs::linux::abi::errno;
use nonos_capsule_linux_proofs::linux::call::futex_step::{call, u32_at, BASE, TS};
use nonos_capsule_linux_proofs::linux::call::{futex_queue::Queue, set_now};
use nonos_capsule_linux_proofs::linux::guest::Guest;
use nonos_capsule_linux_proofs::linux::serve::Family;
use nonos_libc::{set_gone, take_replies};

fuzz_target!(|d: &[u8]| {
    if d.len() < 8 {
        return;
    }
    let (mut mono, wall) = (u32_at(d, 0) >> 8, u32_at(d, 4) << 4);
    set_now(mono, wall);
    set_gone(Vec::new());
    take_replies();
    let mut fam =
        Family { guests: vec![Guest { base: BASE, mem: vec![0; 0x50], ..Guest::default() }] };
    let mut q = Queue::default();
    for c in d[8..].chunks_exact(12).take(64) {
        let g = &mut fam.guests[0];
        match c[0] % 8 {
            0..=3 => call(g, &mut q, c, (mono, wall)),
            4 => assert_eq!(g.write(BASE + 4 * u64::from(c[1] & 7), &c[2..6]), 4),
            5 => {
                let small = u64::from(u16::from_le_bytes([c[1], c[2]])) >> (c[3] & 15);
                let secs = if c[3] & 0x40 != 0 { u32_at(c, 8) << 32 | u32_at(c, 4) } else { small };
                let nanos = [u32_at(c, 4) % 1_000_000_000, u32_at(c, 4)][usize::from(c[3] >> 7)];
                g.write(TS, &[secs.to_le_bytes(), u64::from(nanos).to_le_bytes()].concat());
            }
            6 => {
                mono += u64::from(u16::from_le_bytes([c[1], c[2]])) << (c[3] & 7);
                set_now(mono, wall);
                fam.settle_futex();
                let mut due: Vec<(u32, u64)> = q.expire(mono).iter().map(|t| (*t, 0)).collect();
                let mut got = take_replies();
                due.iter_mut().for_each(|r| r.1 = errno::fail(errno::ETIMEDOUT));
                (due.sort(), got.sort());
                assert_eq!(got, due, "a timeout ended early, late or twice at {mono}");
            }
            _ => {
                let tid = 1 + u32::from(c[1] % 8);
                if c[2] & 1 != 0 {
                    g.forget_waits(tid);
                    q.waiters.retain(|w| w.tid != tid);
                } else if !q.gone.contains(&tid) {
                    q.gone.push(tid);
                    set_gone(q.gone.clone());
                }
            }
        }
        assert!(q.same(&fam.guests[0]), "the waiters, bitsets or deadlines differ from Linux's");
    }
});
