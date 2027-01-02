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

//! Backing a span of the address space of a guest with fresh frames.

use crate::memory::addr::VirtAddr;
use crate::memory::paging::manager::{map_page_in_asid, translate_in_asid};
use crate::syscall::microkernel::errnos::{ERRNO_INVAL, ERRNO_NOMEM};

use super::lazy::LAZY;
use super::peer_guard::{in_user_half, supervised_asid, MAX_SPAN, PAGE};
use super::peer_prot::wx_refused;
use super::peer_protect::perms_of;

/// A span a supervisor may back: never in the device windows of the broker, whose
/// pages teardown leaves to the broker (NKA-2026-041).
fn span_ok(addr: u64, len: u64) -> bool {
    len != 0
        && len <= MAX_SPAN
        && addr % PAGE == 0
        && in_user_half(addr, len)
        && !crate::hardware::broker::touches_device_window(addr, len)
}

/// Say a refused map on the serial console, in numbers alone: a guest run on
/// a terminal prints nowhere else, and is only told there is no memory.
fn say_refused(pid: u64, addr: u64, len: u64, why: &dyn core::fmt::Debug) {
    let line = alloc::format!("[PEER] pid {pid} refused {len:#x} bytes at {addr:#x}: {why:?}");
    crate::sys::serial::println(line.as_bytes());
}

/// `MkPeerMap`: back `[addr, addr + len)` of a supervised guest, now or (LAZY) when touched.
pub fn sys_peer_map(pid: u64, addr: u64, len: u64, prot: u64) -> i64 {
    let Some(caller) = crate::process::current_pid() else {
        return ERRNO_INVAL;
    };
    let (asid, _held) = match supervised_asid(caller, pid) {
        Ok(pair) => pair,
        Err(e) => {
            say_refused(pid, addr, len, &e);
            return e;
        }
    };
    if !span_ok(addr, len) || wx_refused(prot) {
        say_refused(pid, addr, len, &"span");
        return ERRNO_INVAL;
    }
    if prot & LAZY != 0 && super::lazy::mark(asid, addr, addr + len, prot & !LAZY) {
        return 0;
    }
    let perms = perms_of(prot);
    let mut mapped = 0;
    for i in 0..len.div_ceil(PAGE) {
        let va = VirtAddr::new(addr + i * PAGE);
        if translate_in_asid(asid, va).is_some() {
            continue;
        }
        let Some(frame) = crate::memory::frame_alloc::allocate_zeroed_frame() else {
            /*
             * Out of frames is said once per refused call, with the numbers,
             * on the serial console: warnings reach only the screen by then.
             */
            let (n, free) = (len.div_ceil(PAGE), crate::memory::frame_alloc::total_free_frames());
            let line = alloc::format!(
                "[PEER] pid {pid} got {i} of {n} pages at {addr:#x}; {free} frames free"
            );
            crate::sys::serial::println(line.as_bytes());
            return ERRNO_NOMEM;
        };
        if let Err(e) = map_page_in_asid(asid, va, frame, perms) {
            say_refused(pid, addr, len, &e);
            let _ = crate::memory::frame_alloc::deallocate_frame(frame);
            super::guest_stats::resident(pid as u32, mapped, 0);
            return ERRNO_NOMEM;
        }
        mapped += 1;
    }
    super::guest_stats::resident(pid as u32, mapped, 0);
    0
}
