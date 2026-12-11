// NONOS Operating System (AGPL-3.0-or-later)
//! A task taken up by a CPU gets its own registers there, and one switched
//! away inside the kernel resumes there rather than at an older snapshot.

use crate::source::{code, order};

#[test]
fn a_kernel_context_wins_over_a_user_snapshot() {
    let dispatch = code("../../src/arch/aarch64/context/switch/dispatch.rs");
    order(
        &dispatch,
        &[
            "let Some(pcb) = try_first_entry(pcb, pid) else { return };",
            "let Some(pcb) = try_resume_kernel(pcb, pid) else { return };",
            "let Some(pcb) = try_resume(pcb, pid) else { return };",
        ],
    );
    let resume = code("../../src/arch/aarch64/context/switch/kernel_resume.rs");
    order(
        &resume,
        &[
            "INTERRUPT_SAVED_CONTEXTS.write().remove(&pid) else {",
            "return Some(pcb);",
            "if pcb.kernel_stack_top.load(Ordering::Acquire) == 0 {",
            "if !pcb.mark_running() {",
            "if swap_address_space(&pcb).is_err() {",
            "CURRENT_PID.store(pid, Ordering::SeqCst);",
            "fpu::prepare_incoming();",
            "write_user_tls(pcb.get_tls_base());",
            "crate::arch::aarch64::security::enter_process(",
            "drop(pcb);",
            "ctx.restore()",
        ],
    );
}

#[test]
fn every_way_in_installs_its_own_thread_register() {
    for (file, enter) in [
        ("../../src/arch/aarch64/context/switch/first_entry.rs", "enter_user(&entry)"),
        ("../../src/arch/aarch64/context/switch/resume.rs", "resume_user(&saved)"),
    ] {
        let src = code(file);
        order(&src, &["fpu::prepare_incoming();", "write_user_tls(pcb.get_tls_base());", enter]);
    }
    let tls = code("../../src/arch/context/tls.rs");
    order(&tls, &["#[cfg(target_arch = \"aarch64\")]", "write_user_tls(base);", "true"]);
    assert!(code("../../src/arch/aarch64/context/tls.rs")
        .contains("asm!(\"msr tpidr_el0, {}\", in(reg) base"));
}
