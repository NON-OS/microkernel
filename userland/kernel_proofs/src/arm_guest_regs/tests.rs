// NONOS Operating System (AGPL-3.0-or-later)
//! A supervisor can hand an aarch64 guest any 34 words; what comes back in
//! is always a context for EL0t in AArch64 state with only the program
//! flags, or nothing.

use super::regs::{
    fresh, from_words, resume_pc, sane, set_pc, set_return, set_sp, to_words, WORDS,
};

const NZCV: u64 = 0xF000_0000;
const USER_TOP: u64 = 0x0000_7FFF_FFFF_FFFF;

fn words(sp: u64, pc: u64, pstate: u64) -> [u64; WORDS] {
    let mut w = [0u64; WORDS];
    for (i, x) in w.iter_mut().enumerate().take(31) {
        *x = 0x1000 + i as u64;
    }
    w[31] = sp;
    w[32] = pc;
    w[33] = pstate;
    w
}

/// Every single PSTATE bit, and every bit pattern a byte-wide walk makes,
/// comes back as EL0t with nothing but N Z C V kept.
#[test]
fn pstate_keeps_only_the_programs_flags() {
    let mut patterns: Vec<u64> = (0..64).map(|b| 1u64 << b).collect();
    patterns.extend((0..=0xFFu64).map(|b| b * 0x0101_0101_0101_0101));
    patterns.push(u64::MAX);
    for p in patterns {
        let c = from_words(&words(0x7000, 0x40_0000, p), 0).expect("a user pc and sp");
        assert_eq!(c.spsr_el1, p & NZCV, "pstate {p:#x}");
        assert!(sane(&c), "pstate {p:#x} gives a context sane refuses");
    }
}

#[test]
fn pc_and_sp_stay_in_the_user_half_and_sp_is_never_null() {
    let ok = |sp, pc| from_words(&words(sp, pc, 0), 0).is_some();
    assert!(ok(USER_TOP, USER_TOP));
    assert!(!ok(USER_TOP + 1, 0x1000));
    assert!(!ok(0x1000, USER_TOP + 1));
    assert!(!ok(0x1000, 0xFFFF_0000_0000_0000));
    assert!(!ok(0, 0x1000));
}

#[test]
fn the_words_round_trip_but_for_pstate() {
    let w = words(0x7FF0, 0x40_1234, 0x3C5 | NZCV);
    let c = from_words(&w, 0).unwrap();
    let back = to_words(&c);
    assert_eq!(back[..33], w[..33]);
    assert_eq!(back[33], NZCV);
    assert_eq!(resume_pc(&c), 0x40_1234);
    assert_eq!(c.kernel_sp, 0, "the kernel stack is resume's to fill");
}

#[test]
fn a_program_starts_at_el0t_on_its_stack_and_nothing_else() {
    let c = fresh(0x40_0000, 0x7FFF_F000);
    assert!(sane(&c));
    assert_eq!((c.gprs, c.spsr_el1), ([0; 31], 0));
    assert!(!sane(&fresh(0x40_0000, 0)));
    let mut el1 = fresh(0x40_0000, 0x7FFF_F000);
    el1.spsr_el1 = 0b0101;
    assert!(!sane(&el1), "an EL1h return is refused");
}

#[test]
fn fork_and_thread_start_set_x0_pc_and_sp() {
    let mut c = fresh(0x40_0000, 0x7000);
    set_return(&mut c, 0);
    c.gprs[0] = 9;
    set_return(&mut c, 0);
    set_pc(&mut c, 0x50_0000);
    set_sp(&mut c, 0x6000);
    assert_eq!((c.gprs[0], c.elr_el1, c.sp_el0), (0, 0x50_0000, 0x6000));
}
