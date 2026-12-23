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

//! The kernel side read as text: the pass runs just before the remapping
//! units are probed, a stop clears bus mastering, and a block also keeps
//! the function out of every domain and names it.

const INIT: &str = include_str!("../../../../src/kernel_core/init/entry/microkernel_init.rs");
const HW: &str = include_str!("../../../../src/arch/x86_64/dma_pass/hw.rs");
const PASS: &str = include_str!("../../../../src/arch/x86_64/dma_pass/pass.rs");

fn flat(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

fn body<'a>(text: &'a str, head: &str) -> &'a str {
    let at = &text[text.find(head).expect(head)..];
    &at[..at.find("\n    }\n").expect("its end")]
}

#[test]
fn the_pass_runs_right_before_dma_protection() {
    let init = flat(INIT);
    let pass = "crate::arch::x86_64::dma_pass::run_boot_pass();init_dma_protection();";
    assert!(init.contains(&format!("#[cfg(target_arch=\"x86_64\")]{pass}")));
    assert_eq!(init.matches("run_boot_pass()").count(), 1);
}

#[test]
fn the_pass_acts_only_on_an_accepted_record() {
    let pass = flat(PASS);
    assert!(pass.contains("DmaVerdict::Accepted(acc)=>acc,_=>{"));
    assert!(pass.contains("say(run(&muthw,&acc,&h.dma,fb,&mutroom));"));
    assert!(pass.contains("vec![blank;devices.len()]"), "room for every function");
}

#[test]
fn stop_and_block_clear_bus_mastering_and_block_is_kept_and_named() {
    let stop = flat(body(HW, "fn stop("));
    assert!(stop.contains("update_command(|c|c&!CMD_BUS_MASTER)"));
    let block = flat(body(HW, "fn block("));
    for step in ["self.stop(ep);", "kept::block((ep.segment,ep.bus,ep.devfn));", "say_blocked(ep);"]
    {
        assert!(block.contains(step), "{step}");
    }
    let map = flat(body(HW, "fn map("));
    assert!(map.contains("kept::map((ep.segment,ep.bus,ep.devfn),base,len);"));
}

#[test]
fn the_windows_are_memory_bars_and_rmrrs_only_on_segment_zero() {
    let bars = flat(body(HW, "fn bars("));
    assert!(bars.contains("b.address()?.as_u64(),b.size()"));
    assert!(bars.contains("filter(|w|w.1!=0)"));
    let rmrrs = flat(body(HW, "fn rmrrs("));
    assert!(rmrrs.contains("ifep.segment!=0{return0;}"));
    assert!(rmrrs.contains("reserved_for(ep.bus,ep.devfn>>3,ep.devfn&7)"));
}
