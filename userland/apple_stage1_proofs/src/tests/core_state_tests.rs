// NONOS Operating System (AGPL-3.0-or-later)
//! What a secondary core says of itself (core_state.rs), and that it reads
//! the registers the booting core reads, in the same order.

use std::fs;

use crate::core_state::{CoreState, FAULTED, RANGES, WORDS};

fn stage(file: &str) -> String {
    fs::read_to_string(format!("../../nonos-apple-stage1/src/{file}")).unwrap()
}

/// The words as a core leaves them: each its own number, the first one 1.
fn words() -> [u64; WORDS] {
    core::array::from_fn(|i| if i == 0 { 1 } else { 0x100 + i as u64 })
}

#[test]
fn a_core_is_heard_only_once_it_wrote_all_of_it() {
    assert!(!CoreState::UNSAID.is_said());
    let mut all = words();
    all[1] = 2 << 2;
    let state = CoreState(all);
    assert!(state.is_said());
    assert_eq!((state.level(), state.el2()), (2, [0x102, 0x103]));
}

#[test]
fn cores_are_alike_but_for_their_id_and_a_foreign_id_is_named() {
    for i in 0..WORDS {
        let mut all = words();
        all[i] ^= 1 << 40;
        assert_eq!(CoreState(all).is_like(&CoreState(words())), i == 4, "word {i}");
    }
    let mut all = words();
    all[4] = 0x8001_0102;
    // The id a core checks in with has bit 31 set, and maybe others.
    assert_eq!(CoreState(all).foreign_id(0x8101_0102), None);
    assert_eq!(CoreState(all).foreign_id(0x8001_0103), Some(0x8001_0102));
    all[4] = 0;
    assert_eq!(CoreState(all).foreign_id(0x8000_0001), Some(0));
}

#[test]
fn only_a_range_read_otherwise_is_named() {
    let all = words();
    let mut boot = [[0u64; 3]; RANGES];
    for (i, word) in all[5..5 + 3 * RANGES].iter().enumerate() {
        boot[i / 3][i % 3] = *word;
    }
    let other = |boot| CoreState(all).other(&boot).collect::<Vec<_>>();
    assert_eq!(other(boot), []);
    // The control alone: one range on, on the secondary cores only.
    boot[0][2] = 0;
    assert_eq!(other(boot), [(0, [0x105, 0x106, 0x107])]);
    boot[5][0] = 0;
    assert_eq!(other(boot).len(), 2);
}

#[test]
fn both_kinds_of_core_read_the_same_registers_in_the_same_order() {
    let registers = |source: &str| {
        let parts = source.split("s3_0_c11_").skip(1);
        parts
            .map(|p| p.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect())
            .collect::<Vec<String>>()
    };
    let boot = registers(&stage("stage/ctxr.rs"));
    assert_eq!(boot.len(), 3 * RANGES);
    assert_eq!(registers(&stage("entry_wait.rs")), boot);
}

#[test]
fn a_core_clears_its_slot_before_it_leaves_and_writes_one_register() {
    let wait = stage("entry_wait.rs");
    let at = |what: &str| wait.find(what).unwrap_or_else(|| panic!("{what}"));
    assert!(at("cbz     x5, 2b") < at("str     xzr, [x4]"));
    assert!(at("str     xzr, [x4]") < at("br      x5"));
    assert!(at("    str     x5, [x4]\n") > at("keep_range s3_0_c11_c3_0"), "said last");
    // The one write, as the booting core makes it: on, not locked, MMU off.
    let sprr = "mrs     x5, s3_6_c15_c1_0           /* SPRR, off as stage/regs.rs does: */
    tbz     x5, #0, 3f                  /* only when it is on */
    tbnz    x5, #1, 3f                  /* and not locked */
    msr     s3_6_c15_c1_0, xzr
    isb\n";
    assert!(wait.contains(sprr));
    assert_eq!(wait.matches("msr ").count(), 1);
    let boot = stage("stage/regs.rs");
    assert!(boot.contains("if was & SPRR_EN != 0 && was & SPRR_LOCKED == 0 {"));
}

#[test]
fn a_core_that_took_an_exception_leaves_it_and_no_more() {
    let mut all = words();
    all[0] = FAULTED;
    let state = CoreState(all);
    assert!(!state.is_said());
    assert_eq!(state.fault(), Some([0x101, 0x102, 0x103]));
    assert_eq!((CoreState(words()).fault(), CoreState::UNSAID.fault()), (None, None));
    assert_eq!(CoreState(words()).sprr(), [0x117, 0x118, 0x119]);
    // The vectors are in place before the core reads anything of itself.
    let entry = stage("entry.rs");
    let core = &entry[entry.find("stage1_secondary:\n").unwrap()..];
    assert!(core.find("msr     vbar_el2, x5").unwrap() < core.find("mrs ").unwrap());
    let fault = stage("entry_fault.rs");
    let order = ["stp     x5, x6, [x4, #8]", "str     x7, [x4, #24]", "str     x5, [x4]\n"];
    let at = order.map(|line| fault.find(line).unwrap());
    assert!(at.is_sorted(), "said last");
}
