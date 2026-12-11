// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Fault recovery returns before the x86 trap dump.

const ENTRY: &str = include_str!("../../../src/interrupts/handlers/exceptions/page_fault.rs");
const PAGING: &str = include_str!("../../../src/memory/paging/manager/faults/handler.rs");

#[test]
fn the_trap_record_follows_recovery_and_precedes_termination() {
    let resolved = ENTRY
        .find("if try_handle_fault(&ctx, error_code) {\n        return;\n    }")
        .expect("recovery returns directly");
    let trap = ENTRY.find("dump_trap(b\"PF\"").expect("the fault containment record");
    let kill = ENTRY.find("terminate_user_process(&ctx);").expect("the user fault exit");
    assert!(resolved < trap && trap < kill);
}

#[test]
fn normal_page_recovery_keeps_counters_without_writing_diagnostics() {
    assert!(!ENTRY.contains("Page fault handled successfully"));
    assert!(!PAGING.contains("log_demand_fill"));
    assert!(PAGING.contains("stats.record_page_fault();"));
    assert!(PAGING.contains("stats.record_cow_fault();"));
    assert!(PAGING.contains("stats.record_demand_load();"));
}
