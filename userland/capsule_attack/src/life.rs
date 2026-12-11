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
//! A process of eight threads the kernel watches end (src/userspace/
//! capsule_attack/life.rs), spawned with argv "life <n>". It makes an
//! endpoint and a notification, starts its threads, and once all run holds
//! for a moment so the kernel sees the whole team, then ends as case n
//! asks: 0 the leader exits; 1 a worker faults; 2 it waits to be killed,
//! a worker blocked in a send no one receives.

use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use nonos_libc::{
    ep_receive, ep_send, slice::bytes::args_into, mk_exit, mk_time_millis, mk_yield, ntf_wait, object_new, WorkerSeat, FOREVER,
    KIND_ENDPOINT, KIND_NOTIFICATION,
};

const THREADS: usize = 8;
const ENDPOINT: u32 = 1;
const NOTIFICATION: u32 = 2;
/// How long the full team stays up before the end, for the kernel to see it.
const HOLD_MS: i64 = 300;
/// A page no capsule maps.
const NOWHERE: usize = 0;

static SEATS: [WorkerSeat; THREADS] = [const { WorkerSeat::new() }; THREADS];
static READY: AtomicUsize = AtomicUsize::new(0);
static CASE: AtomicUsize = AtomicUsize::new(0);
static FAULT: AtomicBool = AtomicBool::new(false);

/// The case this process was spawned for, if argv names one.
pub fn chosen() -> Option<usize> {
    let mut buf = [0u8; 32];
    let n = args_into(&mut buf[..]);
    if n <= 0 || n as usize > buf.len() {
        return None;
    }
    let mut words = buf[..n as usize].split(|&b| b == 0);
    while let Some(word) = words.next() {
        if word == b"life" {
            return match words.next() {
                Some([d]) if d.is_ascii_digit() => Some(usize::from(d - b'0')),
                _ => None,
            };
        }
    }
    None
}

fn spin() -> ! {
    loop {
        mk_yield();
    }
}

/// Worker `i`: blocked in the case IPC, or spinning; in case 1 the last
/// worker faults once told.
fn worker(i: usize) {
    READY.fetch_add(1, Ordering::AcqRel);
    let case = CASE.load(Ordering::Acquire);
    let mut buf = [0u8; 8];
    match (case, i) {
        (0, 0) => {
            let _ = ep_receive(ENDPOINT, &mut buf, 0, FOREVER);
        }
        (1, 7) => {
            while !FAULT.load(Ordering::Acquire) {
                mk_yield();
            }
            // SAFETY: the fault is the case: a write to an unmapped page
            // ends this thread process before the store completes.
            unsafe { core::ptr::write_volatile(NOWHERE as *mut u64, 1) };
        }
        (1, _) => {
            let _ = ntf_wait(NOTIFICATION, FOREVER);
        }
        (2, 0) => {
            let _ = ep_send(ENDPOINT, b"no one", 0);
        }
        _ => {}
    }
    spin()
}

pub fn run(case: usize) -> ! {
    CASE.store(case, Ordering::Release);
    if object_new(KIND_ENDPOINT, ENDPOINT) < 0 || object_new(KIND_NOTIFICATION, NOTIFICATION) < 0 {
        mk_exit(2)
    }
    for (i, seat) in SEATS.iter().enumerate() {
        if seat.spawn(worker, i).is_err() {
            mk_exit(3)
        }
    }
    while READY.load(Ordering::Acquire) < THREADS {
        mk_yield();
    }
    let until = mk_time_millis() + HOLD_MS;
    while mk_time_millis() < until {
        mk_yield();
    }
    match case {
        0 => mk_exit(0),
        1 => FAULT.store(true, Ordering::Release),
        _ => {}
    }
    spin()
}
