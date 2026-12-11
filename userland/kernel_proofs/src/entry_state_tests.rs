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

//! A task a kill made a zombie is never entered (NKA-2026-080). aarch64
//! kernel-context resume stored Running over whatever state it found, so a
//! kill between the look of the switch and the store was undone and the killed
//! task ran on. Every entry path on every architecture now asks
//! mark_running, which refuses a zombie, and writes no state of its own.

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

#[test]
fn every_entry_path_asks_before_it_runs_and_stores_no_state_itself() {
    for (name, text) in PATHS {
        assert!(!text.contains("*pcb.state.lock() ="), "{name} stores a state over whatever it finds");
        let ask = text.find("if !pcb.mark_running() {").unwrap_or_else(|| panic!("{name} never asks"));
        for load in ["swap_address_space(&pcb)", "switch_to_process_address_space(pid)", "CURRENT_PID.store("] {
            if let Some(at) = text.find(load) {
                assert!(ask < at, "{name}: {load} before the task is known alive");
            }
        }
    }
}
