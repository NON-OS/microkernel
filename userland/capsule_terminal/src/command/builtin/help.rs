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

//! `help`: the commands, grouped, one plain line each, and the way to each
//! deeper page. Keys and shell syntax were in the same wall once, which
//! filled the window and pushed the command that asked for it out of sight;
//! now `help keys`, `help shell`. Every row fits a small screen at the
//! largest text size (help_lines.rs).

use crate::command::output::Output;

use super::help_layout::{plain_row, DEEPER, DEEPER_PAD, GROUPS, INTRO, OUTRO, PAGE_PAD};
use super::help_lines::{line_of, LINE_PAD};

/// Each group under its name, each command on a row of its own with one
/// plain line, then the tools and the way to each deeper page.
pub fn run(out: &mut Output<'_>) {
    INTRO.iter().for_each(|line| out.writeln(line));
    out.writeln(b"");
    for (group, names) in GROUPS {
        heading(out, group);
        for name in names.split(|&b| b == b' ').filter(|n| !n.is_empty()) {
            row(out, name, line_of(name).unwrap_or_default(), LINE_PAD);
        }
    }
    super::help_tools::tools(out);
    out.writeln(b"");
    for (name, what) in DEEPER {
        row(out, name, what, DEEPER_PAD);
    }
    out.writeln(b"");
    out.writeln(OUTRO);
}

/// A group's name, in bold, over its commands.
pub(super) fn heading(out: &mut Output<'_>, name: &[u8]) {
    let mut styled = alloc::vec::Vec::with_capacity(name.len() + 8);
    styled.extend_from_slice(b"\x1b[1m");
    styled.extend_from_slice(name);
    styled.extend_from_slice(b"\x1b[0m");
    out.writeln_styled(name, &styled);
}

/// `help keys` and `help shell`; false for anything else.
pub fn topic(out: &mut Output<'_>, name: &[u8]) -> bool {
    let lines: &[(&[u8], &[u8])] = match name {
        b"keys" => &super::help_pages::KEYS,
        b"shell" => &super::help_pages::SHELL,
        _ => return false,
    };
    for (name, what) in lines {
        row(out, name, what, PAGE_PAD);
    }
    true
}

/// A label in the accent colour, padded to `pad`, then the text.
pub(super) fn row(out: &mut Output<'_>, name: &[u8], text: &[u8], pad: usize) {
    let plain = plain_row(name, text, pad);
    let mut styled = alloc::vec::Vec::with_capacity(plain.len() + 12);
    styled.extend_from_slice(b"  \x1b[36m");
    styled.extend_from_slice(name);
    styled.extend_from_slice(b"\x1b[0m");
    styled.extend_from_slice(&plain[2 + name.len()..]);
    out.writeln_styled(&plain, &styled);
}
