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
//! Each stack of a CPU has a page of its own below it, and the next stack
//! down ends where that page begins: so an overflow of any of them runs
//! into its own guard, never into the stack below. Arming takes exactly
//! those pages out of the image, and a page it cannot take out leaves the
//! count short, which the boot line reports.

use core::ptr::addr_of;

use super::gdt::constants::DEFAULT_STACK_SIZE;
use super::gdt::guarded_stack::GuardedStack;
use super::gdt::percpu_stacks::{CpuStacks, AP_STACKS, BSP_STACKS};
use super::gdt::{arm, guards_per_cpu};
use super::guard_check::fully_guarded;
use crate::memory::paging::manager::api::{refuse, unmapped};

const PAGE: u64 = 4096;

fn blocks() -> Vec<&'static CpuStacks> {
    // SAFETY: only addresses are read; nothing runs on these stacks here.
    let bsp = unsafe { &*addr_of!(BSP_STACKS) };
    // SAFETY: only the addresses of the AP blocks are read; no CPU runs on them here.
    let aps = unsafe { &*addr_of!(AP_STACKS) };
    let mut all = vec![bsp];
    all.extend([&aps[0], &aps[1], &aps[aps.len() - 1]]);
    all
}

/// The stacks of a block from the lowest address up.
fn stacks(b: &CpuStacks) -> Vec<&GuardedStack> {
    b.ist.iter().chain(core::iter::once(&b.kernel)).collect()
}

#[test]
fn every_stack_has_a_page_of_its_own_below_it_and_the_one_below_ends_there() {
    assert_eq!(DEFAULT_STACK_SIZE as u64 % PAGE, 0, "a stack is whole pages");
    assert_eq!(core::mem::size_of::<GuardedStack>() as u64, PAGE + DEFAULT_STACK_SIZE as u64);
    for b in blocks() {
        let all = stacks(b);
        assert_eq!(all.len(), guards_per_cpu());
        for (i, s) in all.iter().enumerate() {
            let guard = s.guard_base();
            assert_eq!(guard % PAGE, 0, "the guard is a page of its own");
            assert_eq!(s.stack.as_ptr() as u64, guard + PAGE, "the stack starts right above it");
            assert_eq!(s.top(), guard + PAGE + DEFAULT_STACK_SIZE as u64);
            assert_eq!(s.top() % 16, 0);
            if i > 0 {
                assert_eq!(all[i - 1].top(), guard, "the stack below ends where this guard begins");
            }
        }
        for n in 1..=7 {
            assert_eq!(b.ist_top(n), b.ist[n - 1].top(), "IST {n} counts from one as the TSS does");
        }
        assert_eq!(b.kernel_top(), b.kernel.top());
    }
}

#[test]
fn arming_takes_out_each_guard_and_no_page_of_a_stack() {
    let b = blocks()[2];
    assert_eq!(arm(b), guards_per_cpu());
    let mut want: Vec<u64> = stacks(b).iter().map(|s| s.guard_base()).collect();
    let mut got = unmapped();
    want.sort();
    got.sort();
    assert_eq!(got, want);
    for s in stacks(b) {
        let (lo, hi) = (s.stack.as_ptr() as u64, s.top());
        assert!(got.iter().all(|&p| p + PAGE <= lo || p >= hi), "a page of a stack was taken out");
    }
}

#[test]
fn a_guard_that_cannot_be_taken_out_leaves_the_count_short() {
    let b = blocks()[3];
    refuse(b.kernel.guard_base());
    assert_eq!(arm(b), guards_per_cpu() - 1);
    assert!(!unmapped().contains(&b.kernel.guard_base()));
}

#[test]
fn the_boot_cpu_says_whether_it_is_fully_guarded_and_each_ap_arms_its_own() {
    let read = |rel: &str| {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/").to_string() + rel;
        std::fs::read_to_string(p)
            .expect("source")
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
    };
    let init = read("kernel_core/init/entry/init_vm_and_protection.rs");
    assert!(init.contains("letarmed=gdt::arm_bsp_guards();letwant=gdt::guards_per_cpu();"));
    assert!(init.contains("ifarmed!=want{l.str(b\"WARNINGoverflowcanstillreachthenextstack\");}"));
    assert!(read("smp/ap/bring_up_late.rs")
        .contains("crate::arch::stack_guards::arm_ap_guards(cpu_id);"));
    // The arch boundary names the x86_64 GDT guards, which the BSP arms too.
    assert!(read("arch/stack_guards.rs")
        .contains("pub(crate)usesuper::x86_64::gdt::{arm_ap_guards,guards_per_cpu};"));
}

#[test]
fn an_ap_goes_on_only_with_every_guard_of_its_block_armed() {
    let want = guards_per_cpu();
    assert!(fully_guarded(want, want));
    for armed in 0..want {
        assert!(!fully_guarded(armed, want), "{armed} of {want}");
    }
    // The counts arming gives: a whole block, and one with a guard refused.
    let b = blocks()[1];
    refuse(b.ist[3].guard_base());
    assert!(!fully_guarded(arm(b), want));
    assert!(fully_guarded(arm(blocks()[0]), want));
}

#[test]
fn an_ap_short_of_a_guard_says_so_and_waits_to_be_parked_before_it_goes_on() {
    let read = |rel: &str| {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/").to_string() + rel;
        std::fs::read_to_string(p)
            .expect("source")
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
    };
    let late = read("smp/ap/bring_up_late.rs");
    let at = |what: &str| late.find(what).unwrap_or_else(|| panic!("finish: {what}"));
    let armed = at("letarmed=crate::arch::stack_guards::arm_ap_guards(cpu_id);");
    let want = at("letwant=crate::arch::stack_guards::guards_per_cpu();");
    let check = at("if!super::guard_check::fully_guarded(armed,want){");
    let said = at("str(b\":notbroughtonline\").end();");
    let wait = at("super::park::wait_to_park(cpu_id);");
    let idt = at("crate::interrupts::idt::load_idt();");
    let user = at("letuser=super::user_setup::prepare();");
    assert!(
        armed < want && want < check && check < said && said < wait && wait < idt && idt < user
    );
    // One step of `finish`, answered by the checkpoint after it.
    let step = at("arm_guards_or_park(cpu_id);checkpoint(cpu_id);");
    assert!(wait < step && step < idt);
    let park = read("smp/ap/park.rs");
    let body =
        &park[park.find("pub(super)fnwait_to_park(cpu_id:u32)->!{").expect("wait_to_park")..];
    assert!(
        body.starts_with("pub(super)fnwait_to_park(cpu_id:u32)->!{loop{checkpoint(cpu_id);"),
        "it parks at its checkpoint"
    );
}
