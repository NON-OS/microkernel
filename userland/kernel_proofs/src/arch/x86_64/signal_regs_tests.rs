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

//! The register file a supervisor hands back for a parked x86_64 guest, on
//! the way into a signal handler or out of one, through `from_words` of
//! src/arch/x86_64/guest/signal_regs.rs as it ships. A context is taken only
//! when its instruction and stack pointers are in the user half and its stack
//! pointer is not null, so the return to user mode never faults in the
//! kernel: a stack the guest left unmapped faults in the guest, which ends
//! that program alone. The selectors and the thread pointer are the
//! kernel's, and the flags are the program's own with interrupts on.

#[path = "../../../../../src/arch/x86_64/guest/signal_regs.rs"]
mod signal_regs;

use crate::process::userspace::{USER_CS, USER_DS};
use signal_regs::{from_words, to_words, WORDS};

const USER_VA_MAX: u64 = 0x0000_7FFF_FFFF_FFFF;
/// TF, IOPL, NT, RF, VM, AC, VIF, VIP, ID: none a program sets.
const KERNEL_FLAGS: u64 = (1 << 8)
    | (3 << 12)
    | (1 << 14)
    | (1 << 16)
    | (1 << 17)
    | (1 << 18)
    | (1 << 19)
    | (1 << 20)
    | (1 << 21);

/// Words a supervisor may write: zero, the edges of the user half, the
/// kernel half, and anything else.
fn word(x: &mut u64) -> u64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    match *x % 8 {
        0 => 0,
        1 => USER_VA_MAX,
        2 => USER_VA_MAX + 1,
        3 => 0xFFFF_8000_0000_0000 | (*x >> 20),
        4 => u64::MAX,
        5 => *x >> 17,
        _ => *x,
    }
}

fn check(w: &[u64; WORDS], fs: u64) {
    let (rsp, rip) = (w[15], w[16]);
    let resumable = rip <= USER_VA_MAX && rsp <= USER_VA_MAX && rsp != 0;
    let Some(c) = from_words(w, fs) else {
        assert!(!resumable, "a context in the user half refused: rsp {rsp:#x} rip {rip:#x}");
        return;
    };
    assert!(resumable, "a context resumed at rsp {rsp:#x} rip {rip:#x}");
    assert_eq!((c.cs, c.ss), (u64::from(USER_CS), u64::from(USER_DS)));
    assert_eq!(c.cs & 3, 3, "user code runs at ring 3");
    assert_eq!((c.fs_base, c.gs_base), (fs, 0), "the thread pointer is the kernel's");
    assert_eq!(c.rflags & 0x202, 0x202, "interrupts on and bit 1 set");
    assert_eq!(c.rflags & KERNEL_FLAGS, 0, "no flag the program may not set");
    assert_eq!(c.rflags & !0x0CD5 & !0x202, 0, "no other flag at all");
    assert_eq!(c.rflags & 0x0CD5, w[17] & 0x0CD5, "the arithmetic flags are the program's");
    // Every general register as the supervisor gave it, and back the same.
    let mut back = to_words(&c);
    back[17] = w[17];
    assert_eq!(&back, w);
}

#[test]
fn a_resumed_context_is_in_the_user_half_with_the_kernel_selectors() {
    let mut x = 0x2545_F491_4F6C_DD1Du64;
    for _ in 0..200_000 {
        let mut w = [0u64; WORDS];
        for v in &mut w {
            *v = word(&mut x);
        }
        check(&w, word(&mut x));
    }
}

#[test]
fn a_bad_stack_or_entry_is_refused_and_an_unmapped_one_in_the_user_half_is_not() {
    let mut w = [0u64; WORDS];
    w[16] = 0x40_1000;
    for (rsp, ok) in [
        (0, false),
        (USER_VA_MAX + 1, false),
        (0xFFFF_8000_0000_0000, false),
        (u64::MAX, false),
        (1, true),
        // No page backs it: the guest's first push faults in the guest.
        (0x7FFF_DEAD_0000, true),
        (USER_VA_MAX, true),
    ] {
        w[15] = rsp;
        assert_eq!(from_words(&w, 0).is_some(), ok, "rsp {rsp:#x}");
    }
    w[15] = 0x7FFF_0000_0000;
    for (rip, ok) in [(USER_VA_MAX + 1, false), (0xFFFF_FFFF_8000_0000, false), (0, true)] {
        w[16] = rip;
        assert_eq!(from_words(&w, 0).is_some(), ok, "rip {rip:#x}");
    }
}

#[test]
fn every_flag_a_supervisor_sets_beyond_the_arithmetic_ones_is_dropped() {
    let mut w = [0u64; WORDS];
    w[15] = 0x7FFF_0000_0000;
    w[16] = 0x40_1000;
    w[17] = u64::MAX;
    let c = from_words(&w, 7).expect("in the user half");
    assert_eq!(c.rflags, 0x0CD5 | 0x202);
}
