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

extern crate alloc;

use alloc::format;
use uefi::prelude::*;

use crate::log::buffer::{utf8_to_utf16, Utf16Buffer};
use crate::log::global::{get_boot_services, increment_log_count, is_initialized};
use crate::log::types::LogLevel;

/// Write a log line to UEFI console using SystemTable
pub fn write_log_st(st: &mut SystemTable<Boot>, level: LogLevel, category: &str, message: &str) {
    let log_line = format!("[{}] {}: {}\r\n", level.as_str(), category, message);

    let mut buf = [0u16; 512];
    let len = utf8_to_utf16(&log_line, &mut buf);

    if let Ok(s) = uefi::CStr16::from_u16_with_nul(&buf[..len]) {
        let _ = st.stdout().output_string(s);
    }

    increment_log_count();
}

/// Write a log line to UEFI console using global state
pub fn write_log_global(level: LogLevel, category: &str, message: &str) {
    if !is_initialized() {
        return;
    }

    let bs_ptr = get_boot_services();
    if bs_ptr.is_null() {
        return;
    }

    let log_line = format!("[{}] {}: {}\r\n", level.as_str(), category, message);

    // SAFETY: Boot Services pointer is valid while logger is initialized
    unsafe {
        let bs = &*bs_ptr;
        write_to_console_via_bs(bs, &log_line);
    }

    increment_log_count();
}

/// Write to ConOut, the console splitter that reaches the screen and every
/// serial terminal the firmware drives. An EXCLUSIVE open of the first
/// handle carrying text output made the firmware stop the splitter on that
/// device (UEFI OpenProtocol) where the handle was a device, so later lines
/// written through the system table no longer reached it.
unsafe fn write_to_console_via_bs(_bs: &BootServices, message: &str) {
    let mut buf = [0u16; 512];
    let len = utf8_to_utf16(message, &mut buf);
    if let Ok(s) = uefi::CStr16::from_u16_with_nul(&buf[..len]) {
        let mut table = uefi_services::system_table();
        // SAFETY: uefi_services keeps the system table the loader was started
        // with, valid until ExitBootServices; the logger writes nothing after.
        let st = unsafe { table.as_mut() };
        let _ = st.stdout().output_string(s);
    }
}

/// Write raw UTF-16 string to console
pub fn write_raw_st(st: &mut SystemTable<Boot>, message: &uefi::CStr16) {
    let _ = st.stdout().output_string(message);
}

/// Write a pre-formatted UTF-16 buffer to console
pub fn write_buffer_st(st: &mut SystemTable<Boot>, buf: &Utf16Buffer) {
    if let Some(s) = buf.as_cstr16() {
        let _ = st.stdout().output_string(s);
    }
}

/// Write a newline to console
pub fn write_newline_st(st: &mut SystemTable<Boot>) {
    let _ = st.stdout().output_string(cstr16!("\r\n"));
}

/// Clear the console screen
pub fn clear_console_st(st: &mut SystemTable<Boot>) {
    let _ = st.stdout().clear();
}

/// Set console cursor position
pub fn set_cursor_st(st: &mut SystemTable<Boot>, col: usize, row: usize) {
    let _ = st.stdout().set_cursor_position(col, row);
}

/// Enable or disable cursor visibility
pub fn set_cursor_visible_st(st: &mut SystemTable<Boot>, visible: bool) {
    let _ = st.stdout().enable_cursor(visible);
}
