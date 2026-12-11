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

//! Where a boot that cannot go on stops. It says the step on serial, as
//! `[FATAL] <step>: <detail>`, and on the panel as a notice band, because
//! most laptops have no serial port and the screen is all the owner
//! sees. The band is drawn through whichever framebuffer exists
//! by then (sys::boot_log screen.rs), so this works from the first stage on.

use crate::sys::{boot_log, serial};

const TITLE: &[u8] = b"NONOS BOOT STOPPED";
const HINT: &[u8] = b"The log on this panel, or the serial log, has the rest.";

pub fn stop(step: &str, detail: &str) -> ! {
    stop_with(step, detail, b"")
}

/// A stop whose band carries one more line, `more`, the facts that say why
/// (the DART bring-up on an Apple machine), so they never depend on what
/// the log above still shows.
pub fn stop_with(step: &str, detail: &str, more: &[u8]) -> ! {
    let mut l = serial::Line::new();
    l.str(b"[FATAL] ").str(step.as_bytes());
    if !detail.is_empty() {
        l.str(b": ").str(detail.as_bytes());
    }
    l.end_fatal();
    let mut lines: [&[u8]; 4] = [step.as_bytes(), HINT, HINT, HINT];
    let mut n = 1;
    for extra in [detail.as_bytes(), more] {
        if !extra.is_empty() {
            lines[n] = extra;
            n += 1;
        }
    }
    lines[n] = HINT;
    boot_log::show_notice(TITLE, &lines[..=n]);
    crate::arch::halt_loop()
}
