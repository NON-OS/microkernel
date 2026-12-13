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

//! The kernel half of the loop of MkMmap, read as text: the window opens only a
//! masked CPU and masks it again, and MkMmap backs its range through the loop.

/// map_fresh.rs, map_kernel.rs and window.rs without whitespace: the
/// kernel half, read as text.
fn kernel_side() -> String {
    ["map_fresh.rs", "map_kernel.rs", "window.rs"]
        .iter()
        .map(|f| {
            let path = format!(
                "{}/../../src/syscall/microkernel/memory/va/{f}",
                env!("CARGO_MANIFEST_DIR")
            );
            std::fs::read_to_string(path).unwrap()
        })
        .collect::<String>()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

#[test]
fn the_kernels_window_opens_only_a_masked_cpu_and_masks_it_again() {
    let k = kernel_side();
    let at = k.find("fnwindow(&mutself){").expect("the kernel's window");
    let window = &k[at..at + k[at..].find("fnallocate").unwrap()];
    assert!(window.contains("super::window::take_pending_interrupts();"));
    let at = k.find("pub(insuper::super)fntake_pending_interrupts(){").expect("the shared window");
    let body = &k[at..];
    assert!(
        body.contains("ifcrate::arch::cpu::interrupts_enabled(){return;}"),
        "a CPU already taking interrupts is left as it is"
    );
    let open = body.find("crate::arch::enable_interrupts();").expect("opened");
    let shadow = body.find("core::hint::spin_loop();").expect("one instruction in STI's shadow");
    let close = body.find("crate::arch::disable_interrupts();").expect("masked again");
    assert!(open < shadow && shadow < close);
}

#[test]
fn mkmmap_backs_its_range_through_the_loop_with_the_kernels_own_steps() {
    let k = kernel_side();
    assert!(
        k.contains(
            "letmutkernel=Kernel{base,perms,taken:false};ifmap_loop(&mutkernel,pagesasusize)"
        ),
        "map_fresh goes through map_loop"
    );
    assert!(
        k.contains("letzeroed=unsafe{crate::memory::frame_alloc::zero_frame(frame)};"),
        "zero is the allocator's zeroing"
    );
    assert!(
        k.contains(
            "if!zeroed{crate::sys::serial::println(b\"[MMAP]frame_outside_directmap\");}zeroed"
        ),
        "an uncleared frame is reported, never mapped"
    );
    assert!(k.contains("matchmap_page_fresh(va,frame,self.perms){Ok(())=>true,"));
    assert!(k.contains("crate::smp::serve_shootdowns();"));
    assert!(k.contains("rollback_mapped_pages(self.base,mapped);"));
    assert!(k.contains("letlen=pages*PAGE_SIZEasu64;let_busy=crate::kernel_core::surface_registry::pin::busy::begin(base,len);"));
}
