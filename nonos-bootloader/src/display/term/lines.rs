// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Where the screens go as lines: COM1 on x86, and the text console of the
//! firmware when there is no display the art screens can use. A console that
//! is only a serial terminal is left out where COM1 already carries the same
//! lines.

use core::sync::atomic::{AtomicU8, Ordering};

use uefi::prelude::*;
use uefi::proto::console::text::Output;
use uefi::proto::device_path::{DevicePath, DeviceSubType, DeviceType};
use uefi::table::boot::{OpenProtocolAttributes, OpenProtocolParams, SearchType};
use uefi::{CStr16, Identify};

use super::serial::{Serial, PRESENT};
use crate::display::scenes;
use crate::display::tui::text::{code_point, Sink};
use crate::log::{get_boot_services, get_system_table};

pub struct Lines;

/// Whether anyone can read the lines.
pub fn any() -> bool {
    PRESENT || console()
}

/// Whether the text console is the screen of this boot.
pub fn console() -> bool {
    !scenes::usable() && has_console()
}

impl Sink for Lines {
    fn line(&mut self, s: &[u8]) {
        if PRESENT {
            Serial.line(s);
        }
        if console() {
            with(|out| write(out, s));
        }
    }
}

/// Start a new page on the text console, so a screen replaces the last.
pub fn page() {
    if console() {
        with(|out| {
            let _ = out.clear();
        });
    }
}

fn with(f: impl FnOnce(&mut Output)) {
    let ptr = get_system_table();
    if ptr.is_null() {
        return;
    }
    // SAFETY: the logger keeps the firmware system table, non-null (checked
    // above) and valid until ExitBootServices, after which no screen is
    // written. The loader runs on one processor and `f` calls only the
    // console, so no other reference to the table is in use meanwhile.
    f(unsafe { &mut *ptr }.stdout());
}

fn write(out: &mut Output, s: &[u8]) {
    let mut buf = [0u16; 66];
    for part in s.chunks(64) {
        for (to, &b) in buf.iter_mut().zip(part) {
            let sign = code_point(b);
            *to = if (0x20..0x7F).contains(&sign) || sign >= 0xA0 { sign } else { b'.' as u16 };
        }
        buf[part.len()] = 0;
        put(out, &buf[..=part.len()]);
    }
    put(out, &[b'\r' as u16, b'\n' as u16, 0]);
}

fn put(out: &mut Output, s: &[u16]) {
    if let Ok(s) = CStr16::from_u16_with_nul(s) {
        let _ = out.output_string(s);
    }
}

/// Not looked yet, none, one.
static FOUND: AtomicU8 = AtomicU8::new(0);

/// Whether a text console stands on something COM1 does not already reach.
fn has_console() -> bool {
    let found = FOUND.load(Ordering::Relaxed);
    if found != 0 {
        return found == 2;
    }
    let ptr = get_boot_services();
    if ptr.is_null() {
        return false;
    }
    // SAFETY: the logger keeps the boot services table of the firmware,
    // non-null (checked above) and valid until ExitBootServices, after which
    // no screen is written.
    let yes = !PRESENT || beyond_serial(unsafe { &*ptr });
    FOUND.store(1 + yes as u8, Ordering::Relaxed);
    yes
}

fn beyond_serial(bs: &BootServices) -> bool {
    let Ok(handles) = bs.locate_handle_buffer(SearchType::ByProtocol(&Output::GUID)) else {
        return false;
    };
    /* The console the firmware splits over its devices has no path itself. */
    handles.iter().any(|&h| {
        let params = OpenProtocolParams { handle: h, agent: bs.image_handle(), controller: None };
        // SAFETY: the path of a console the firmware made is only read, here
        // and now, and nothing in between disconnects the device.
        let path =
            unsafe { bs.open_protocol::<DevicePath>(params, OpenProtocolAttributes::GetProtocol) };
        let Ok(path) = path else { return false };
        !path
            .node_iter()
            .any(|n| n.full_type() == (DeviceType::MESSAGING, DeviceSubType::MESSAGING_UART))
    })
}
