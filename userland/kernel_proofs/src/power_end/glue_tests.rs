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

//! Each step of the two orders is one call into the kernel, and no step's
//! answer is turned round: the whole body of each, less its comments.

use super::source::body;

const SHUTDOWN: &str =
    include_str!("../../../../src/security/hardening/memory_sanitization/shutdown_wipe.rs");
const RUNNING: &str = include_str!("../../../../src/security/zerostate/running.rs");

#[test]
fn each_part_of_the_wipe_answers_whether_it_was_wiped() {
    for (part, call) in [
        ("devices", "crate::hardware::broker::quiesce_all_devices().is_some()"),
        ("key_vault", "crate::crypto::vault::zeroize_all_keys()"),
        ("dma_frames", "crate::hardware::broker::dma_wipe_live_grants().is_some()"),
        ("user_spaces", "crate::memory::paging::manager::scrub_every_user_space(halted).is_some()"),
        (
            "process_ranges",
            "letmuteach=true;lettable=crate::process::get_process_table();\
             table.each_to_stop(|pcb|each&=sanitize_process_memory(pcb))&&each",
        ),
        ("kernel_stacks", "wipe_kernel_stacks()"),
        ("names", "crate::sys::policy::hostname_wipe()"),
        ("log", "crate::log::wipe_ram_log()"),
        ("serial_tail", "crate::sys::serial::tail::wipe()"),
        ("say", "crate::sys::serial::println(line);"),
    ] {
        assert_eq!(body(SHUTDOWN, part), call, "{part}");
    }
    let heap = body(SHUTDOWN, "heap");
    assert!(heap.contains("set+=unsafe{erase_seeded(start,size,seed)};}set==0"), "{heap}");
    let whole = "wipe(&mutMachine,others_halted)";
    assert_eq!(body(SHUTDOWN, "zerostate_shutdown_wipe"), whole);
}

#[test]
fn each_step_of_the_way_out_is_its_own_call() {
    for (step, call) in [
        ("leave", "super::leave::run(self.off,self.leave_ms);"),
        ("read_way", "prepare_waiting()"),
        ("mask_interrupts", "crate::arch::cpu::disable_interrupts();"),
        ("stop_begins", "crate::smp::stop_begins();"),
        ("stop_others", "let_=broadcast_ipi(Ipi::Stop);"),
        ("others_halted", "crate::smp::others_halted()"),
        ("halt_by_nmi", "crate::smp::send_panic_ipi();"),
        ("all_halted", "unsafe{crate::smp::stop_done()};"),
        ("wipe", "zerostate_shutdown_wipe(halted)"),
        ("enter", "enter(self.off,way)"),
        ("say", "crate::sys::serial::println(line);"),
    ] {
        assert_eq!(body(RUNNING, step), call, "{step}");
    }
}
