// NONOS Operating System (AGPL-3.0-or-later)
//! The SME state of a task against the kernel FP/SIMD moves, from the source:
//! the switch saves SME before the FP/SIMD save, which streaming mode makes
//! illegal, and restores it after the FP/SIMD restore, whose Q registers
//! the Z registers overlay; a foreign signal handler, or its return, is
//! refused while streaming mode or ZA is live, before any FP/SIMD move; and
//! tasks are not offered SME until signals handle it.

use crate::source::{code, order};

#[test]
fn the_switch_moves_sme_around_the_fp_simd_state() {
    let fpu = code("../../src/arch/aarch64/fpu/switch.rs");
    order(&fpu, &["fn out_slot(", "sme_switch::out(slot);", "save(&mut slot.ctx)"]);
    order(&fpu, &["fn in_slot(", "restore(&slot.ctx)", "sme_switch::back_in(slot);"]);
}

#[test]
fn a_foreign_signal_is_refused_while_sme_is_live() {
    let guest = code("../../src/arch/aarch64/fpu/guest.rs");
    order(&guest, &["pub fn keep()", "refuse_if_sme_live(", "save(&mut s.ctx)"]);
    order(&guest, &["pub fn put(", "refuse_if_sme_live(", "restore(&s.ctx)"]);
    order(
        &guest,
        &["fn refuse_if_sme_live(", "sme_switch::live(s)", "terminate_current_with_signal("],
    );
    let live = code("../../src/arch/aarch64/fpu/sme_switch.rs");
    order(&live, &["fn live(", "slot.sme.open &&", "svcr()", "& 0b11 != 0"]);
}

#[test]
fn tasks_are_not_offered_sme_yet() {
    let gate = code("../../src/arch/aarch64/fpu/sme_switch.rs");
    let only_proof =
        r#"pub(super) const OFFERED_TO_TASKS: bool = cfg!(feature = "nonos-proof-sme-tasks");"#;
    assert!(gate.contains(only_proof), "only a proof image offers SME");
    let lazy = code("../../src/arch/aarch64/fpu/lazy.rs");
    order(&lazy, &["fn try_sme_for_current_task(", "OFFERED_TO_TASKS &&", "first_use"]);
}
