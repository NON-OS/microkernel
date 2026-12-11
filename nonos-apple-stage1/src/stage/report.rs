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

//! How the stage reports: the step reached in `STAGE1_STATUS` (and to
//! QEMU semihosting), the console on the framebuffer of iBoot, and the stop
//! that shows its reason and waits.

use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};

use super::stop::Stop;
use crate::boot_args::BootArgs;
use crate::cpu;
use crate::fbcon::Console;

#[no_mangle]
static mut STAGE1_STATUS: u64 = 0;
/// Where the console draws, so what it drew with caching on can be cleaned.
static mut FB_BASE: u64 = 0;
/// The framebuffer as the console found it: base, width, height, stride
/// in bytes, depth; read by the exception report (fault.rs).
static mut VIDEO: [u64; 5] = [0; 5];

pub(super) fn status_now() -> u64 {
    // SAFETY: a read of a value only the booting core writes.
    unsafe { read_volatile(addr_of!(STAGE1_STATUS)) }
}

/// The framebuffer the console drew on, once there is one.
pub(super) fn video() -> Option<(u64, u64, u64, u64, u64)> {
    // SAFETY: a read of what `console` wrote, on the booting core.
    let [b, w, h, s, d] = unsafe { read_volatile(addr_of!(VIDEO)) };
    (b != 0).then_some((b, w, h, s, d))
}

pub(super) fn status(v: u64) {
    // SAFETY: only the booting core writes it, and nothing else runs yet.
    unsafe { write_volatile(addr_of_mut!(STAGE1_STATUS), v) };
    #[cfg(feature = "semihosting")]
    crate::semihosting::report(v);
}

/// The framebuffer iBoot left lit, as a console, when the arguments describe
/// one this stage can draw on.
pub(super) fn console(args: &BootArgs) -> Option<Console<'static>> {
    let v = &args.video;
    let (width, height, stride) = (v.width as usize, v.height as usize, v.stride as usize);
    let len = stride.checked_mul(height)? / 4;
    if v.base == 0 || len == 0 {
        return None;
    }
    // SAFETY: iBoot hands the framebuffer over with the boot arguments; it is
    // memory the stage may write, `stride * height` bytes long.
    let fb = unsafe { core::slice::from_raw_parts_mut(v.base as *mut u32, len) };
    let c = Console::new(fb, width, height, stride, v.depth)?;
    // SAFETY: only the booting core writes these.
    unsafe {
        write_volatile(addr_of_mut!(FB_BASE), v.base);
        write_volatile(addr_of_mut!(VIDEO), [v.base, v.width, v.height, v.stride, v.depth]);
    }
    Some(c)
}

/// With caching on, push what the console drew out to the framebuffer.
pub(super) fn show(con: &Option<Console>) {
    if let Some(c) = con {
        // SAFETY: only the booting core writes it.
        let base = unsafe { read_volatile(addr_of!(FB_BASE)) };
        cpu::clean(base, base + c.drawn_bytes() as u64);
    }
}

pub(super) fn stop(con: &mut Option<Console>, why: Stop) -> ! {
    if let Some(c) = con {
        c.write(b"\n");
        c.write(why.says());
        c.write(b" (status ");
        c.hex(why as u64);
        c.write(b")\n");
    }
    show(con);
    status(why as u64);
    #[cfg(feature = "semihosting")]
    crate::semihosting::exit(why as u64);
    #[cfg(not(feature = "semihosting"))]
    loop {
        // SAFETY: waiting for an event changes no state.
        unsafe { core::arch::asm!("wfe", options(nostack, preserves_flags)) };
    }
}
