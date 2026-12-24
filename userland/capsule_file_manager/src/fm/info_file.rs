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

extern crate alloc;

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;

use super::entries::Entry;
use super::fmt_time::fmt_time;
use super::human_size::human_size;
use super::info_row::{kv, kv_h};
use super::layout::kv_adv;
use super::open_with_table::handlers_for;

// The manager only ever reports what the store told it, so an unknown size or
// time renders as a dash rather than as a zero.
const UNKNOWN: &str = "--";

/// Size, time and permissions for a file, then every handler registered for its
/// extension, as label and value. A file with no registered handler says so
/// instead of showing an empty list. The painter draws these rows and
/// `info_sizes::body_h` measures the same ones.
pub fn file_rows(entry: &Entry) -> Vec<(&'static str, String)> {
    let size = entry.size.map(human_size).unwrap_or_else(|| UNKNOWN.to_string());
    let when = if entry.mtime == 0 { UNKNOWN.to_string() } else { fmt_time(entry.mtime) };
    let perms = if entry.writable { "read / write" } else { "read only" };
    let mut rows =
        alloc::vec![("Size", size), ("Modified", when), ("Permissions", perms.to_string())];
    let handlers = handlers_for(&entry.full_path);
    if handlers.is_empty() {
        rows.push(("Opens with", "no handler".to_string()));
    }
    for (i, handler) in handlers.iter().enumerate() {
        rows.push((if i == 0 { "Opens with" } else { "" }, handler.name.to_string()));
    }
    rows
}

/// How tall `file_body` runs for `entry` in a panel `w` wide.
pub fn file_h(entry: &Entry, w: u32) -> u32 {
    file_rows(entry).iter().map(|(l, v)| kv_h(w, l, v)).sum::<u32>() + kv_adv() / 2
}

/// The rows of `file_rows`, each a label and its value, as many as end
/// above `bottom`: in a short panel at a large text size the last rows give
/// way rather than run out of it.
pub fn file_body(
    fb: &mut PaintBuffer,
    entry: &Entry,
    x: u32,
    top: u32,
    w: u32,
    bottom: u32,
) -> u32 {
    let mut y = top;
    for (label, value) in file_rows(entry) {
        if y + kv_h(w, label, &value) > bottom {
            break;
        }
        y += kv(fb, x, y, w, label, &value);
    }
    y + kv_adv() / 2
}
