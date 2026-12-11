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

//! A switch into a task ends in a jump that never returns, so a reference
//! held in a frame across it is never dropped. Each switch held the table
//! block that way, and each system call the capability it resolved, and no
//! task that had run and ended was ever freed (NKA-2026-079). These hold
//! the entry paths of every architecture to taking the block by value and dropping
//! it before the jump, and the dispatcher to dropping the capability before
//! the call.

const PATHS: [(&str, &str); 8] = [
    ("x86_64 first entry", include_str!("../../../src/arch/x86_64/context/switch/first_entry.rs")),
    ("x86_64 resume", include_str!("../../../src/arch/x86_64/context/switch/resume.rs")),
    ("x86_64 kernel thread", include_str!("../../../src/arch/x86_64/context/switch/kernel_thread.rs")),
    ("aarch64 first entry", include_str!("../../../src/arch/aarch64/context/switch/first_entry.rs")),
    ("aarch64 resume", include_str!("../../../src/arch/aarch64/context/switch/resume.rs")),
    ("aarch64 kernel resume", include_str!("../../../src/arch/aarch64/context/switch/kernel_resume.rs")),
    ("riscv64 first entry", include_str!("../../../src/arch/riscv64/context/switch/first_entry.rs")),
    ("riscv64 resume", include_str!("../../../src/arch/riscv64/context/switch/resume.rs")),
];
const JUMPS: [&str; 4] =
    ["return_to_usermode(", "restore_user_context_iretq(", "ctx.restore()", "_user(&"];
const DISPATCHERS: [(&str, &str); 3] = [
    ("x86_64", include_str!("../../../src/arch/x86_64/context/switch/dispatch.rs")),
    ("aarch64", include_str!("../../../src/arch/aarch64/context/switch/dispatch.rs")),
    ("riscv64", include_str!("../../../src/arch/riscv64/context/switch/dispatch.rs")),
];
const SYSCALL: &str = include_str!("../../../src/syscall/contract/dispatch.rs");

#[test]
fn every_entry_path_owns_the_block_and_drops_it_before_its_jump() {
    for (name, text) in PATHS {
        assert!(!text.contains("pcb: &Arc<ProcessControlBlock>, pid: u32"), "{name} borrows the block");
        let jump = JUMPS.iter().filter_map(|j| text.find(j)).max().unwrap_or_else(|| panic!("{name}: no jump"));
        let drop = text.find("drop(pcb);").unwrap_or_else(|| panic!("{name}: never drops the block"));
        assert!(drop < jump, "{name}: the block is dropped after its jump");
        let rest = &text[drop..];
        let rest = &rest[..rest.find("\n}\n").expect("the path's end")];
        assert!(!rest.contains("pcb."), "{name}: the block is used after it is dropped");
    }
}

#[test]
fn every_dispatcher_hands_the_block_on_by_value() {
    for (name, text) in DISPATCHERS {
        assert!(!text.contains("(&pcb, pid)"), "{name} lends the block to an entry path");
    }
}

#[test]
fn a_system_call_holds_no_capability_across_its_handler() {
    let body = &SYSCALL[SYSCALL.find("pub fn dispatch(").expect("dispatch")..];
    let body = &body[..body.find("\n}\n").expect("its end")];
    assert!(body.contains("Capability::resolve(number, &args).is_none()"));
    assert!(!body.contains("let _cap"), "the capability is held across invoke");
}
