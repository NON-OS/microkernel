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

//! A file the firmware reads, said before the read, and said again every
//! ten seconds while it runs, so a slow disk shows "reading NAME, 40 s" and
//! not a still screen.
//!
//! The count comes from a firmware timer event. Its callback runs at
//! TPL_CALLBACK, when the firmware lets the priority drop, and writes the
//! line straight to the console from the stack: it takes no lock the boot
//! path may hold and asks for no memory. A read the firmware makes at a
//! higher priority all through gives no count until it returns; the line
//! said before it still names the file.

use core::ffi::c_void;
use core::ptr::NonNull;
use core::sync::atomic::{AtomicU16, AtomicU32, Ordering};

use uefi::table::boot::{BootServices, EventType, TimerTrigger, Tpl};
use uefi::{CStr16, Event};

use super::reading_line::{line, LINE_MAX, NAME_MAX};
use crate::log::logger::log_info;

/// Ten seconds, in the 100 ns units of SetTimer.
const TICK: u64 = 100_000_000;
const TICK_SECS: u32 = 10;

static NAME: [AtomicU16; NAME_MAX + 1] = [const { AtomicU16::new(0) }; NAME_MAX + 1];
static SECS: AtomicU32 = AtomicU32::new(0);

/// `read`, with `path` said before it and every ten seconds while it runs.
pub fn reading<R>(bs: &BootServices, path: &CStr16, read: impl FnOnce() -> R) -> R {
    log_info("file", &alloc::format!("reading {path}"));
    let chars = path.to_u16_slice();
    for (i, slot) in NAME.iter().enumerate() {
        slot.store(chars.get(i).copied().unwrap_or(0), Ordering::Relaxed);
    }
    SECS.store(0, Ordering::Release);
    // SAFETY: `tick` is an efiapi function that touches only the statics
    // above and the console, and the event is closed before this returns.
    let event = unsafe {
        bs.create_event(
            EventType::TIMER | EventType::NOTIFY_SIGNAL,
            Tpl::CALLBACK,
            Some(tick),
            None,
        )
    }
    .ok();
    let armed =
        event.as_ref().is_some_and(|e| bs.set_timer(e, TimerTrigger::Periodic(TICK)).is_ok());
    let out = read();
    if let Some(e) = event {
        if armed {
            let _ = bs.set_timer(&e, TimerTrigger::Cancel);
        }
        let _ = bs.close_event(e);
    }
    out
}

unsafe extern "efiapi" fn tick(_event: Event, _ctx: Option<NonNull<c_void>>) {
    let secs = SECS.fetch_add(TICK_SECS, Ordering::AcqRel) + TICK_SECS;
    let mut name = [0u16; NAME_MAX + 1];
    for (c, slot) in name.iter_mut().zip(NAME.iter()) {
        *c = slot.load(Ordering::Relaxed);
    }
    let mut buf = [0u16; LINE_MAX];
    let n = line(&name, secs, &mut buf);
    let Ok(text) = CStr16::from_u16_with_nul(&buf[..n]) else { return };
    let mut table = uefi_services::system_table();
    // SAFETY: the system table uefi_services keeps is valid until boot
    // services end, and this event is closed before then; the console is
    // called at TPL_CALLBACK, which its interface allows.
    let st = unsafe { table.as_mut() };
    let _ = st.stdout().output_string(text);
}
