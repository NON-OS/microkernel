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

//! The first FPU state of the x86_64 handler: tick.rs makes the unit clean and
//! only then enters, the first act of tick_enter is FXSAVE into the area the
//! trampoline FXRSTORs on the way out, and that area, saved from the clean
//! image, is the clean image: FCW 0x037F, MXCSR 0x1F80, every register zero.

const TICK: &str = include_str!("../../../../src/process/redirect/tick.rs");
const FRAME: &str = include_str!("../../../../src/arch/x86_64/guest/tick_frame.rs");
const FPU_AREA: &str = include_str!("../../../../src/process/userspace/fpu.rs");

#[repr(C, align(64))]
struct Area([u8; 512]);

#[test]
fn the_unit_is_cleaned_after_the_keep_and_before_the_entry() {
    let keep = TICK.find("fpu_keep_into(&mut slot.fpu)").expect("keep");
    let clean = TICK.find("fpu_clean();").expect("clean");
    let enter = TICK.find("tick_enter(frame, fx, &to, tls)").expect("enter");
    assert!(keep < clean && clean < enter);
    let body = &FRAME[FRAME.find("pub unsafe fn tick_enter").expect("tick_enter")..];
    let first = body.find("unsafe {").expect("first block");
    assert!(body[first..].starts_with("unsafe { core::arch::asm!(\"fxsave64 [{}]\", in(reg) fx"));
    for set in ["data[0] = 0x7F;", "data[1] = 0x03;", "data[24] = 0x80;", "data[25] = 0x1F;"] {
        assert!(FPU_AREA.contains(set), "the clean image sets {set}");
    }
}

#[cfg(target_arch = "x86_64")]
#[test]
fn the_area_saved_after_a_clean_restore_is_the_clean_image() {
    let mut clean = Area([0; 512]);
    clean.0[..2].copy_from_slice(&0x037Fu16.to_le_bytes());
    clean.0[24..28].copy_from_slice(&0x1F80u32.to_le_bytes());
    let (mut kept, mut out) = (Area([0; 512]), Area([0xA5; 512]));
    // SAFETY: each area is 512 bytes, 16-byte aligned (64 here), as FXSAVE
    // and FXRSTOR need; the clean image has reserved MXCSR bits clear, and
    // the state of the thread is saved first and put back last.
    unsafe {
        core::arch::asm!("fxsave64 [{}]", in(reg) kept.0.as_mut_ptr(), options(nostack));
        core::arch::asm!("fxrstor64 [{}]", in(reg) clean.0.as_ptr(), options(nostack));
        core::arch::asm!("fxsave64 [{}]", in(reg) out.0.as_mut_ptr(), options(nostack));
        core::arch::asm!("fxrstor64 [{}]", in(reg) kept.0.as_ptr(), options(nostack));
    }
    assert_eq!(u16::from_le_bytes([out.0[0], out.0[1]]), 0x037F, "FCW");
    assert_eq!(u32::from_le_bytes(out.0[24..28].try_into().unwrap()), 0x1F80, "MXCSR");
    assert_eq!(out.0[4], 0, "every x87 register empty");
    assert!(out.0[32..160].iter().all(|&b| b == 0), "x87 registers zero");
    assert!(out.0[160..416].iter().all(|&b| b == 0), "XMM registers zero");
}
