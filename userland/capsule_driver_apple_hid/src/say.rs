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

//! The lines of the driver on the boot console. They hold counts and an
//! errno, never a key, a report or when one came.

use alloc::string::String;

use nonos_libc::slice::bytes::debug_line;

use crate::count::{Counts, Posts};
use crate::hid::post_failures::key_post_failures;

/// A line of the mounted files of the I2C touchpad driver.
pub fn line(s: String) {
    let _ = debug_line(s.as_bytes());
}

pub fn opened() {
    let _ = debug_line(b"driver.apple_hid: the keyboard transport is up\n");
}

pub fn closed(c: &Counts, posts: &Posts) {
    let line = alloc::format!(
        "driver.apple_hid: the transport went down; {} gaps, {} refused, {} interfaces and {} \
         reports not read, {} posts refused\n",
        c.gaps,
        c.refused,
        c.ignored,
        c.unknown,
        key_post_failures().saturating_add(posts.post_failures)
    );
    let _ = debug_line(line.as_bytes());
}

pub fn trackpad(read: bool) {
    let line: &[u8] = match read {
        true => b"driver.apple_hid: the trackpad is read\n",
        false => b"driver.apple_hid: the trackpad is off, it gave no surface\n",
    };
    let _ = debug_line(line);
}

pub fn failed(errno: i64) {
    let _ = debug_line(alloc::format!("driver.apple_hid: a read failed ({errno})\n").as_bytes());
}
