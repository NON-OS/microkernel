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

//! Every assembly entry the IDT installs runs the speculation entry work
//! (RSB fill, the IBRS rewrite on parts that need it) before its Rust
//! handler when the trap came from ring 3, as the syscall path does. A gate
//! that skipped it left interrupt and fault handlers running on branch
//! predictions user code had trained.

const BODIES: [(&str, &str, &str, &str); 4] = [
    (
        "noerr",
        include_str!("../../../src/arch/x86_64/asm/tramp_noerr.inc"),
        "[rdi + 8]",
        "call    \\shim",
    ),
    (
        "err",
        include_str!("../../../src/arch/x86_64/asm/tramp_err.inc"),
        "[rdi + 8]",
        "call    \\shim",
    ),
    (
        "ctx",
        include_str!("../../../src/arch/x86_64/asm/tramp_ctx.inc"),
        "[rbp + 128]",
        "call    \\shim",
    ),
    (
        "common",
        include_str!("../../../src/arch/x86_64/asm/interrupt_common.S"),
        "[rdi + 144]",
        "call    interrupt_dispatch",
    ),
];
const BOUNDARY: &str = include_str!("../../../src/security/hardening/speculation/boundary.rs");

#[test]
fn every_assembly_entry_runs_the_entry_work_from_ring_3_before_its_handler() {
    for (name, src, cs, handler) in BODIES {
        let call = src.find("call    nonos_user_entry_spec").unwrap_or_else(|| panic!("{name}"));
        let at = src.find(handler).unwrap_or_else(|| panic!("{name}: handler"));
        assert!(call < at, "{name}: the entry work runs after the handler");
        let guard = format!("test    byte ptr {cs}, 3\n    jz      3f\n");
        let g = src.find(&guard).unwrap_or_else(|| panic!("{name}: guard on CS"));
        assert!(g < call && src[call..at].contains("\n3:\n"), "{name}: guard shape");
        let saved = &src[g..at];
        assert!(saved.contains("push    rdi\n    push    rsi\n"), "{name}: arguments saved");
        assert!(saved.contains("pop     rsi\n    pop     rdi\n"), "{name}: arguments restored");
    }
}

#[test]
fn the_entry_hook_is_the_syscall_entry_work() {
    let hook = &BOUNDARY[BOUNDARY.find("extern \"C\" fn nonos_user_entry_spec()").unwrap()..];
    let body = &hook[..hook.find("\n}").unwrap()];
    assert!(body.contains("kernel_entry();"));
    assert!(BOUNDARY.contains("#[no_mangle]\nextern \"C\" fn nonos_user_entry_spec()"));
}
