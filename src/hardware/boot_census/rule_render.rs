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

//! A census row and its summary as the serial lines the boot matrix and
//! tools/nonos-bringup-gate read.

use super::rule::{Row, Tally};
use super::rule_words::{class_name, seen_word};

fn dec(n: u8, put: &mut dyn FnMut(&[u8])) {
    let digits = [b'0' + n / 100, b'0' + n / 10 % 10, b'0' + n % 10];
    let from = if n >= 100 {
        0
    } else if n >= 10 {
        1
    } else {
        2
    };
    put(&digits[from..]);
}

/// `[CENSUS] <class> <up|absent|missing|held> expected=<n> up=<n>[ why=<reason>]`
pub(crate) fn render(r: &Row, why: Option<&str>, put: &mut dyn FnMut(&[u8])) {
    put(b"[CENSUS] ");
    put(class_name(r.class).as_bytes());
    put(b" ");
    put(seen_word(r.seen).as_bytes());
    put(b" expected=");
    dec(r.expected, put);
    put(b" up=");
    dec(r.up, put);
    if let Some(why) = why {
        put(b" why=");
        put(why.as_bytes());
    }
}

/// `[CENSUS] summary up=<n> absent=<n> held=<n> missing=<n> verdict=<green|red>`:
/// the line the boot matrix and tools/nonos-bringup-gate read.
pub(crate) fn render_summary(t: &Tally, put: &mut dyn FnMut(&[u8])) {
    put(b"[CENSUS] summary up=");
    dec(t.up, put);
    put(b" absent=");
    dec(t.absent, put);
    put(b" held=");
    dec(t.held, put);
    put(b" missing=");
    dec(t.missing, put);
    put(if t.green() { b" verdict=green" } else { b" verdict=red" });
}
