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

//! Leveled boot log output: `info`, `ok`, `warn`, `error` and `stage` write
//! `[tag] msg` to serial as one line and draw it on screen in the tag
//! color when enabled.

use super::render::{write_line, FATAL};
use crate::sys::serial::Line;
use core::sync::atomic::{AtomicU32, Ordering};

const TAG_OK: u32 = 0x0000FF00;
const TAG_WARN: u32 = 0x0000AAFF;
const TAG_ERR: u32 = 0x000000FF;
const TAG_INFO: u32 = 0x00FFCC00;
const TAG_STAGE: u32 = 0x00AAAAAA;

/* "[tag] msg" to the serial port as one write under its lock, so another
 * The line of CPU never lands between the tag and the message (serial/line.rs). */
fn serial_line(tag: &str, msg: &str) {
    // This line is drawn by its caller; `mirror` leaves it be. A count, so a
    // tick that logs in the middle of one leaves the outer line marked.
    // Only while the log is on screen, so never before translation, where an
    // Apple core refuses the atomic (boot_cell.rs).
    let own = super::on_screen();
    if own {
        OWN.fetch_add(1, Ordering::Relaxed);
    }
    Line::new().str(b"[").str(tag.as_bytes()).str(b"] ").str(msg.as_bytes()).end();
    if own {
        OWN.fetch_sub(1, Ordering::Relaxed);
    }
}

static OWN: AtomicU32 = AtomicU32::new(0);

/// A serial line, on the screen as well in a NONOS_FBCONSOLE=1 build once
/// the boot log has it: with no serial in reach, a line the kernel only
/// prints (a bring-up summary, the reason for a refusal) would be lost.
/// A line the boot log draws itself, or a fatal one, is not drawn twice.
/// Called after the serial lock is let go, so a draw never holds it.
pub fn mirror(bytes: &[u8]) {
    if option_env!("NONOS_FBCONSOLE").is_none() || bytes.starts_with(b"[FATAL]") {
        return;
    }
    #[cfg(target_arch = "aarch64")]
    if !crate::arch::aarch64::boot_cell::translated() {
        return;
    }
    if !super::on_screen() || OWN.load(Ordering::Relaxed) != 0 {
        return;
    }
    let text = core::str::from_utf8(bytes).unwrap_or("a line that is not text").trim_end();
    match text.strip_prefix('[').and_then(|t| t.split_once("] ")) {
        Some((tag, msg)) => write_line(tag, msg, TAG_STAGE),
        None => write_line("LOG", text, TAG_STAGE),
    }
}

pub fn info(msg: &str) {
    serial_line("INFO", msg);
    write_line("INFO", msg, TAG_INFO);
}

pub fn ok(tag: &str, msg: &str) {
    serial_line(tag, msg);
    write_line(tag, msg, TAG_OK);
}

pub fn warn(msg: &str) {
    serial_line("WARN", msg);
    write_line("WARN", msg, TAG_WARN);
}

pub fn error(msg: &str) {
    serial_line("ERROR", msg);
    write_line("ERROR", msg, TAG_ERR);
}

pub fn stage(tag: &str, msg: &str) {
    serial_line(tag, msg);
    write_line(tag, msg, TAG_STAGE);
}

/// A fatal serial line, on the screen as well once the boot log is: a
/// machine with no serial in reach, a Mac, shows why it stopped. Drawn only,
/// the serial already has it (serial/print.rs, serial/core.rs).
pub fn fatal_line(bytes: &[u8]) {
    // Before translation the boot log is never on screen, and drawing takes
    // an atomic an Apple core refuses on Device memory (boot_cell.rs).
    #[cfg(target_arch = "aarch64")]
    if !crate::arch::aarch64::boot_cell::translated() {
        return;
    }
    if !super::owner::draws_fatal() {
        return;
    }
    let text = bytes.strip_prefix(b"[FATAL] ").unwrap_or(bytes);
    let text = core::str::from_utf8(text).unwrap_or("a fatal line that is not text");
    write_line(FATAL, text.trim_end(), TAG_ERR);
}
