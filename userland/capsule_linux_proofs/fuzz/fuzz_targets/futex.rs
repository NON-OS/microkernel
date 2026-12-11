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

//! The pure parts of the futex call as they ship (call/futex_op, futex_time.rs,
//! futex_requeue.rs, guest/futex_pick.rs) on arguments, a timespec, the
//! clocks and a list of parked waiters, all from the input. The operation
//! and the word of FUTEX_WAKE_OP are decoded as Linux decodes them, its op an
//! int; a deadline is never earlier than the one asked and never
//! overflows; a wake or requeue takes no more waiters than its counts, and
//! the waiters it does not take stay where they were. A requeue of either
//! form wakes, moves and answers as the futex_requeue of Linux: the woken plus
//! the moved.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_capsule_linux_proofs::linux::call::futex_linux::*;
use nonos_capsule_linux_proofs::linux::call::futex_op::{
    decode, decode_op, is_wake_op, wake_count,
};
use nonos_capsule_linux_proofs::linux::call::{futex_requeue::requeue, futex_time, set_now};
use nonos_capsule_linux_proofs::linux::guest::futex_pick::pick;
use nonos_capsule_linux_proofs::linux::guest::Guest;
use nonos_capsule_linux_proofs::linux::serve::Answer;

const BASE: u64 = 0x10000;

fn word(d: &[u8], at: usize) -> u64 {
    u64::from(u32::from_le_bytes(d[at..at + 4].try_into().unwrap()))
}

fuzz_target!(|d: &[u8]| {
    if d.len() < 48 {
        return;
    }
    /* The wakes of the requeue are answered through the shim; drop those of the last run. */
    nonos_libc::take_replies();
    let op = if d[8] & 1 != 0 {
        u64::from_le_bytes(d[..8].try_into().unwrap())
    } else {
        word(d, 0) & 0x3ff
    };
    let (uaddr, uaddr2) = (BASE + u64::from(d[9] & 0x1f), BASE + u64::from(d[10] & 0x1f));
    let (val3, val, val2) = (word(d, 11), word(d, 15), word(d, 19));
    assert_eq!(
        decode(uaddr, op, uaddr2, val3),
        linux_decode(uaddr, op, uaddr2, val3),
        "op {op:#x}"
    );

    assert_eq!(is_wake_op(op), op as u32 & !128 == 5, "FUTEX_WAKE_OP named {op:#x}");
    let shipped = decode_op(val3).map(|w| (w.apply(val as u32), w.holds(val as u32)));
    assert_eq!(shipped, linux_wake_op(val3, val as u32), "FUTEX_WAKE_OP {val3:#x}");
    assert_eq!(wake_count(val), linux_wake_count(val));

    /* A deadline on the monotonic clock, in ms, never before the one asked. */
    let mut g = Guest { base: BASE, mem: d[23..].to_vec(), ..Guest::default() };
    let (mono, wall) = (word(d, 39), word(d, 43) << 8);
    set_now(mono, wall);
    let at = [0, BASE, BASE + 1, BASE + 0x1000][usize::from(d[47] & 3)];
    let absolute = d[47] & 4 != 0;
    if let Ok(Some(when)) = futex_time::deadline(&g, at, op, absolute) {
        let spec = g.read(at, 16).unwrap();
        let secs = i64::from_le_bytes(spec[..8].try_into().unwrap()) as u128;
        let asked =
            secs * 1_000_000_000 + i64::from_le_bytes(spec[8..].try_into().unwrap()) as u128;
        let (now, rt) = (u128::from(mono) * 1_000_000, op & 256 != 0);
        let due = match (absolute, rt) {
            (false, _) => now + asked,
            (true, false) => asked,
            (true, true) => now + asked.saturating_sub(u128::from(wall) * 1_000_000),
        };
        /* Past half of u64 milliseconds the clock saturates: never, in effect. */
        let never = asked / 1_000_000 >= u128::from(u64::MAX / 2) && when >= u64::MAX / 2;
        assert!(never || u128::from(when) * 1_000_000 >= due, "a deadline early");
    }

    /* Requeue: waiters parked on four words, each with a bitset. */
    for (tid, w) in d[48..].chunks(2).enumerate() {
        g.waits.push((tid as u32, BASE + u64::from(w[0] & 3) * 4));
        g.futex_bits.push((tid as u32, u32::from(w.get(1).copied().unwrap_or(1)) | 1));
    }
    let (from, to) = (BASE + u64::from(d[9] & 3) * 4, BASE + u64::from(d[10] & 3) * 4);
    let bits_of = |t: u32| g.futex_bits[t as usize].1;
    let picked = pick(&g.waits, bits_of, uaddr2, val3 as u32, u64::from(d[11]));
    let fits = |&(_, w): &(usize, &(u32, u64))| w.1 == uaddr2 && bits_of(w.0) & val3 as u32 != 0;
    let all: Vec<usize> = g.waits.iter().enumerate().filter(fits).map(|(i, _)| i).collect();
    assert_eq!(picked, all[..all.len().min(usize::from(d[11]))], "not the oldest that fit");
    let expect = (d[8] & 2 != 0).then_some(val3 as u32);
    let (wake, moved) = ((val as u32 as i32) as i64, (val2 as u32 as i32) as i64);
    let (waits, total) = (g.waits.clone(), g.waits.len());
    let Answer::Reply(got) = requeue(&mut g, [from, val, val2, to], expect) else { panic!() };
    if wake < 0 || moved < 0 {
        return assert_eq!(got as i64, -EINVAL);
    }
    let seen = g.read(from, 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
    if expect.is_some_and(|v| Some(v) != seen) {
        return assert_eq!((got as i64, g.waits.len()), (-EAGAIN, total));
    }
    /* Both forms answer the woken plus the moved, as futex_requeue does. */
    let linux = linux_requeue(&waits, from, wake, moved);
    assert_eq!(got as i64, linux.answer, "requeue answered other than Linux");
    let left: Vec<(u32, u64)> = waits
        .iter()
        .filter(|w| !linux.woken.contains(&w.0))
        .map(|&(t, w)| (t, if linux.moved.contains(&t) { to } else { w }))
        .collect();
    assert_eq!(g.waits, left, "a waiter woken, moved or left other than Linux's");
});
