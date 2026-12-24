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
const WALK: &str = include_str!("../../../../src/arch/x86_64/dma_pass/walk.rs");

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
    assert!(init.contains("crate::arch::dma_boot_pass::run_boot_pass();init_dma_protection();"));
    let facade = flat(include_str!("../../../../src/arch/dma_boot_pass.rs"));
    assert!(facade
        .contains("#[cfg(target_arch=\"x86_64\")]pubusesuper::x86_64::dma_pass::run_boot_pass;"));
    assert_eq!(init.matches("run_boot_pass()").count(), 1);
}

#[test]
fn the_pass_runs_whole_on_an_accepted_record() {
    // Pinned whole, comments aside: a return before the pass is seen.
    let text: String = PASS
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<String>()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let at = &text[text.find("pubfnrun_boot_pass(){").expect("run_boot_pass")..];
    assert!(at.starts_with(
        "pubfnrun_boot_pass(){\
         letSome(h)=crate::boot::handoff::get_handoff()else{return};\
         letfb=h.framebuffer().map(|f|(f.ptr,f.size));\
         letpresent=h.has_flag(flags::DMA_HANDOFF);\
         lethardened=h.has_flag(flags::PROFILE_HARDENED);\
         letacc=matchcheck(present,&h.dma,fb,hardened,crate::boot::handoff::chipset_bridge){\
         DmaVerdict::Accepted(acc)=>acc,"
    ));
    let tail = &at[at.find("letmap=unsafe{h.mmap.entries()};").expect("the map")..];
    assert!(tail.starts_with(
        "letmap=unsafe{h.mmap.entries()};\
         letdevices=crate::drivers::pci::scan_and_collect();"
    ));
    assert!(tail.contains(
        "letmutroom=vec![blank;devices.len()];\
         letmuthw=KernelHw{devices,map};\
         if!acc.entries_trusted{\
         crate::sys::serial::println(b\"[DMA]recordoverflowed:allbuttheownerkeptout,nodisk\",);}\
         say(run(&muthw,&acc,&h.dma,fb,&mutroom));}"
    ));
    assert_eq!(
        at[..at.find("letmap=").unwrap()].matches("return").count(),
        3,
        "absent, refused, no hand-off"
    );
}

#[test]
fn stop_reads_back_block_is_kept_and_named() {
    let stop = flat(body(HW, "fn stop("));
    assert!(stop.contains("stop_rule::stop(&mutCmd(config(ep)))"));
    let walk = flat(WALK);
    assert!(walk.contains("fnclear(&mutself,bits:u16){let_=self.0.update_command(|c|c&!bits);}"));
    assert!(walk.contains("fnread(&self)->Option<u16>{self.0.read16(CFG_COMMAND).ok()}"));
    let block = flat(body(HW, "fn block("));
    assert!(block.contains(
        "matchkept::block(key){kept::Added::Named=>super::pass::say_blocked(key),\
         kept::Added::Again=>{}kept::Added::Full=>super::pass::say_full(key),}"
    ));
    let requester = flat(body(HW, "fn requester("));
    assert!(requester.contains("letr=dma_requester(address(ep));"));
}

#[test]
fn the_windows_are_memory_bars_and_rmrrs_only_on_segment_zero() {
    let bars = flat(body(HW, "fn bars("));
    assert!(bars.contains("b.address()?.as_u64(),b.size()"));
    assert!(bars.contains("filter(|w|w.1!=0)"));
    let rmrrs = flat(body(HW, "fn rmrrs("));
    assert!(rmrrs.contains("ifep.segment!=0{return0;}"));
    assert!(rmrrs.contains("let(d,f)=(ep.devfn>>3,ep.devfn&7);letranges=reserved_for(ep.bus,d,f);"));
}

#[test]
fn only_ranges_the_record_kept_are_counted() {
    let steps = include_str!("../../../../src/boot/handoff/types/dma_steps.rs");
    let text: String = steps.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(text.contains("out.mapped+=u16::from(hw.map(o,b,l));"));
    assert!(flat(body(HW, "fn map(")).contains("kept::map(ep.key(),base,len)"));
}
