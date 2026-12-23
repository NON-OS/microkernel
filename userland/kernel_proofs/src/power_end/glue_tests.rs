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
const ENTER: &str = include_str!("../../../../src/arch/power/enter.rs");
const STRANDED: &str = include_str!("../../../../src/arch/power/stranded.rs");
const RESET: &str = include_str!("../../../../src/arch/x86_64/acpi/power_reboot.rs");
const FRAME: &str = include_str!("../../../../src/kernel_core/init/framebuffer/wipe.rs");

#[test]
fn each_part_of_the_wipe_answers_whether_it_was_wiped() {
    for (part, call) in [
        ("devices", "crate::hardware::broker::quiesce_all_devices().is_some()"),
        ("volume_key", "crate::fs::blockfs_volume::state::wipe_key_now()"),
        ("key_vault", "crate::crypto::vault::zeroize_all_keys()"),
        ("dma_frames", "crate::hardware::broker::dma_wipe_live_grants().is_some()"),
        ("boot_frame", "crate::kernel_core::init::framebuffer::wipe_boot_frame()"),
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
    let whole = "matchwipe(&mutMachine,others_halted){true=>Wiped::Whole,false=>Wiped::Partly,}";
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
        ("enter", "enter(self.off,way,wiped)"),
        ("say", "crate::sys::serial::println(line);"),
    ] {
        assert_eq!(body(RUNNING, step), call, "{step}");
    }
}

#[test]
fn a_machine_that_stays_on_says_why_and_that_it_is_safe_before_it_parks() {
    let x86 = body(ENTER, "enter");
    assert!(x86.contains(
        "PowerOff::Shutdown=>matchway.off.as_ref(){Some(off)=>{let_=shutdown_prepared(off);\
         stranded(NO_S5,wiped)}None=>stranded(NO_WAY,wiped),}"
    ));
    let reset = "PowerOff::Reboot=>reboot_from(way.fadt,||crate::sys::serial::println(NO_RESET)),";
    assert!(x86.contains(reset));
    assert!(x86.contains("crate::arch::aarch64::psci::system_off();stranded(NO_OFF,wiped)"));
    let reboot = body(RESET, "reboot_from");
    let order = ["cli();reset_sequence(&mutPortBus,fadt.as_ref());refused();", "lidt"];
    assert!(
        reboot.find(order[0]).expect("said before every way was tried")
            < reboot.find(order[1]).unwrap()
    );
    let last = body(STRANDED, "stranded");
    let line =
        "println(why);Line::new().str(b\"[POWER]\").str(SAFE).str(b\"\").str(wiped.words()).end();";
    assert!(last.starts_with(line), "{last}");
    assert!(last.contains("Wiped::HeapOnly=>panic_note(SAFE),"));
    assert!(last.contains("Wiped::Whole|Wiped::Partly=>show_notice(SAFE,&[wiped.words()]),"));
    assert!(last.ends_with("crate::arch::halt_loop()"));
}

#[test]
fn the_frame_is_the_one_the_kernel_may_draw_on() {
    let wipe = body(FRAME, "wipe_boot_frame");
    assert!(wipe.starts_with(
        "letdraw=drawable();letframe=match(super::state::is_mapped(),draw.as_deref()){\
         (false,_)=>Frame::Absent,(true,None)=>Frame::Held,(true,Some(fb))=>{\
         Frame::Drawable{base:fb.base_va.as_u64(),offset:fb.offset,len:fb.frame_len()}}};"
    ));
    assert!(wipe.ends_with("wipe(frame,|start,len|unsafe{secure_zero(startas*mutu8,len)})"));
}
