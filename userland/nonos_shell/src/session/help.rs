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
//! Who a session belongs to, as whatever admitted it says, and `whoami`,
//! `help` (also `commands`), and `help NAME` (also `man NAME`): every
//! command listed by group with what it does, or one command's page, all
//! from the one table in `pages`.

use super::pages::{find, Group, Page, PAGES};
use crate::out::{ShellOut, Tone};
use alloc::vec::Vec;

/// The column the summaries start at in the list.
const NAME_COL: usize = 12;

const GROUPS: &[(Group, &[u8])] = &[
    (Group::Text, b"Text"),
    (Group::System, b"System"),
    (Group::Network, b"Network"),
    (Group::Session, b"Session"),
    (Group::Filter, b"Filters, after |"),
    (Group::Control, b"Control flow"),
];

/// `help`, `commands`, `help NAME`, `man NAME`.
pub(super) fn help(out: &mut dyn ShellOut, w: &[&[u8]]) -> bool {
    match w {
        [_] if w[0] != b"man" => {
            list(out);
            true
        }
        [_, name] => match find(name) {
            Some(p) => {
                show(out, p);
                true
            }
            None => {
                let mut l = w[0].to_vec();
                l.extend_from_slice(b": no command named ");
                l.extend_from_slice(&printable(name));
                l.extend_from_slice(b"; help lists them");
                out.writeln(&l);
                false
            }
        },
        _ => {
            out.writeln(match w[0] {
                b"man" => b"usage: man NAME",
                _ => b"usage: help [NAME]",
            });
            false
        }
    }
}

fn list(out: &mut dyn ShellOut) {
    for (i, (group, title)) in GROUPS.iter().enumerate() {
        if i > 0 {
            out.writeln(b"");
        }
        out.styled(&[(Tone::Heading, title)]);
        for p in PAGES.iter().filter(|p| p.group == *group) {
            // Words that are only part of another (`then`, `fi`) are listed
            // with it, not alone.
            if *group == Group::Control && !matches!(p.name, b"if" | b"for" | b"while") {
                continue;
            }
            let pad = NAME_COL.saturating_sub(p.name.len() + 2).max(1);
            let gap = &b"            "[..pad];
            out.styled(&[(Tone::Plain, b"  "), (Tone::Name, p.name), (Tone::Plain, gap), (Tone::Plain, p.summary)]);
        }
    }
    out.writeln(b"");
    out.writeln(b"help NAME (or man NAME) explains one. Tab completes a name; Ctrl-R searches");
    out.writeln(b"the history.");
}

fn show(out: &mut dyn ShellOut, p: &Page) {
    out.styled(&[(Tone::Name, p.name), (Tone::Plain, b" - "), (Tone::Plain, p.summary)]);
    out.writeln(b"");
    for u in p.usage {
        out.writeln(&[b"  ", *u].concat());
    }
    out.writeln(b"");
    for b in p.body {
        out.writeln(&[b"  ", *b].concat());
    }
    if !p.examples.is_empty() {
        out.writeln(b"");
        out.styled(&[(Tone::Plain, b"  "), (Tone::Heading, b"Try:")]);
        for e in p.examples {
            out.writeln(&[b"    ", *e].concat());
        }
    }
    if let Some(also) = p.also {
        out.writeln(b"");
        out.styled(&[(Tone::Plain, b"  "), (Tone::Quiet, b"See also: "), (Tone::Name, also)]);
    }
}

/// A name as printable ASCII, any other byte `?`.
fn printable(name: &[u8]) -> Vec<u8> {
    name.iter().map(|b| if (0x20..0x7f).contains(b) { *b } else { b'?' }).collect()
}
