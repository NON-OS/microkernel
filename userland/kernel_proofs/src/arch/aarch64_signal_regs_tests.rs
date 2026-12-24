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

//! The register file a supervisor hands back for a parked aarch64 guest, on
//! the way into a signal handler or out of one, through `from_words` of
//! src/arch/aarch64/guest/regs.rs as it ships, and the context a redirect
//! enters a handler with, through `enter_call`: the same rules the x86_64
//! file holds (x86_64/signal_regs_tests.rs). A context is taken only when its
//! instruction and stack pointers are in the user half and its stack pointer
//! is not null, so the return to EL0 never faults in the kernel: a stack the
//! guest left unmapped or ran to its bottom faults in the guest, which ends
//! that program alone (trap_tests.rs). The state a program may write is its
//! condition flags alone; the exception level, the masks and the step bit
//! are the kernel's.

#[path = "../../../../src/arch/aarch64/guest/regs.rs"]
mod regs;
#[path = "../../../../src/arch/aarch64/context/types.rs"]
mod types;

use regs::{
    enter_call, fresh, from_words, resume_pc, sane, set_pc, set_return, set_sp, to_words, WORDS,
};
use types::{SavedUser, UserEntry};

const USER_VA_MAX: u64 = 0x0000_7FFF_FFFF_FFFF;
/// N, Z, C and V: the flags a program sets.
const NZCV: u64 = 0xF000_0000;
/// The exception level and stack select, D, A, I and F, IL and SS.
const KERNEL_STATE: u64 = 0x1F | (0xF << 6) | (1 << 20) | (1 << 21);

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

fn check(w: &[u64; WORDS]) {
    let (sp, pc) = (w[31], w[32]);
    let resumable = pc <= USER_VA_MAX && sp <= USER_VA_MAX && sp != 0;
    let Some(c) = from_words(w, 0) else {
        assert!(!resumable, "a context in the user half refused: sp {sp:#x} pc {pc:#x}");
        return;
    };
    assert!(resumable, "a context resumed at sp {sp:#x} pc {pc:#x}");
    assert!(sane(&c), "a context taken is one the way out takes");
    assert_eq!(c.spsr_el1 & KERNEL_STATE, 0, "EL0t, interrupts unmasked, no step");
    assert_eq!(c.spsr_el1, w[33] & NZCV, "the flags are the program's, no other bit");
    assert_eq!(c.kernel_sp, 0, "the kernel stack is the kernel's");
    let mut back = to_words(&c);
    back[33] = w[33];
    assert_eq!(&back, w, "every register as the supervisor gave it");
}

#[test]
fn a_resumed_context_is_in_the_user_half_at_el0() {
    let mut x = 0x2545_F491_4F6C_DD1Du64;
    for _ in 0..200_000 {
        let mut w = [0u64; WORDS];
        for v in &mut w {
            *v = word(&mut x);
        }
        check(&w);
    }
}

#[test]
fn a_bad_stack_or_entry_is_refused_and_an_unmapped_one_in_the_user_half_is_not() {
    let mut w = [0u64; WORDS];
    w[32] = 0x40_1000;
    for (sp, ok) in [
        (0, false),
        (USER_VA_MAX + 1, false),
        (0xFFFF_8000_0000_0000, false),
        (u64::MAX, false),
        (1, true),
        // No page backs it: the guest's first store faults in the guest.
        (0x7FFF_DEAD_0000, true),
        (USER_VA_MAX, true),
    ] {
        w[31] = sp;
        assert_eq!(from_words(&w, 0).is_some(), ok, "sp {sp:#x}");
    }
    w[31] = 0x7FFF_0000_0000;
    for (pc, ok) in [(USER_VA_MAX + 1, false), (0xFFFF_FFFF_8000_0000, false), (0, true)] {
        w[32] = pc;
        assert_eq!(from_words(&w, 0).is_some(), ok, "pc {pc:#x}");
    }
}

#[test]
fn every_state_bit_a_supervisor_sets_beyond_the_flags_is_dropped() {
    let mut w = [0u64; WORDS];
    w[31] = 0x7FFF_0000_0000;
    w[32] = 0x40_1000;
    w[33] = u64::MAX;
    let c = from_words(&w, 7).expect("in the user half");
    assert_eq!(c.spsr_el1, NZCV);
    // A context at EL1 is one the way out refuses.
    let mut el1 = c;
    el1.spsr_el1 |= 0b0101;
    assert!(!sane(&el1));
}

#[test]
fn a_handler_is_entered_below_the_stack_it_interrupts_and_never_above_it() {
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    for _ in 0..100_000 {
        let sp = word(&mut x) & USER_VA_MAX;
        let mut from = fresh(0x40_1000, sp);
        from.gprs[5] = 9;
        let to = enter_call(0x50_2000, &from, 77);
        assert_eq!((resume_pc(&to), to.gprs[0], to.gprs[5]), (0x50_2000, 77, 0));
        assert_eq!(to.sp_el0 % 16, 0, "the stack of the handler is aligned");
        assert!(to.sp_el0 <= sp.saturating_sub(128), "the red zone of {sp:#x} is left alone");
        assert!(to.sp_el0 <= USER_VA_MAX, "a handler's stack in the user half");
        assert_eq!(to.spsr_el1 & KERNEL_STATE, 0, "the handler runs at EL0");
    }
}

#[test]
fn a_handler_on_a_stack_at_its_bottom_starts_at_zero_and_faults_in_the_program() {
    // Under 144 bytes left, the red zone and the alignment take them all.
    for sp in [0, 1, 16, 127, 128, 143] {
        let to = enter_call(0x50_2000, &fresh(0x40_1000, sp), 1);
        assert_eq!(to.sp_el0, 0, "sp {sp:#x}");
        // A stack of zero is no context a supervisor may hand back.
        assert!(!sane(&to) && from_words(&to_words(&to), 0).is_none());
    }
    let to = enter_call(0x50_2000, &fresh(0x40_1000, 0x1000), 1);
    assert_eq!(to.sp_el0, 0x1000 - 128);
    assert!(sane(&to));
}

#[test]
fn the_setters_move_only_what_they_name() {
    let mut c = SavedUser::zeroed();
    set_pc(&mut c, 0x40_1000);
    set_sp(&mut c, 0x7FFF_0000_0000);
    set_return(&mut c, 5);
    assert_eq!((c.elr_el1, c.sp_el0, c.gprs[0], c.spsr_el1), (0x40_1000, 0x7FFF_0000_0000, 5, 0));
    assert!(c.gprs[1..].iter().all(|&g| g == 0));
    assert!(sane(&c));
    assert_eq!(UserEntry::zeroed().spsr, 0, "a first entry is at EL0 with nothing masked");
}
