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

//! The commands the session answers from itself rather than a builtin:
//! `exit`, `clear`, and `NAME=VALUE` or a word that names no command.

use super::super::script::is_name;
use super::super::{Session, VAR_REFUSED};
use super::Done;
use crate::out::{ShellOut, Tone};

pub(super) fn exit(out: &mut dyn ShellOut, w: &[&[u8]]) -> Done {
    match w.get(1).map(|c| core::str::from_utf8(c).ok().and_then(|c| c.parse::<i32>().ok())) {
        None => Done::Exit(0),
        Some(Some(code)) if w.len() == 2 => Done::Exit(code),
        _ => {
            out.writeln(b"usage: exit [status]");
            Done::Status(2)
        }
    }
}

/// The cursor home and the screen erased, for the terminal at the other
/// end; a session keeps no screen of its own.
pub const CLEAR: &[u8] = b"\x1b[H\x1b[2J";

pub(super) fn clear(out: &mut dyn ShellOut) -> bool {
    out.writeln(CLEAR);
    true
}

/// `NAME=VALUE` alone sets a variable; any other word is not a command.
pub(super) fn assign(s: &mut Session, out: &mut dyn ShellOut, word: &[u8], words: usize) -> Done {
    if let Some(eq) = word.iter().position(|c| *c == b'=') {
        if words == 1 && is_name(&word[..eq]) {
            if s.set_var(&word[..eq], &word[eq + 1..]) {
                return Done::Status(0);
            }
            out.writeln(VAR_REFUSED);
            return Done::Status(1);
        }
    }
    out.styled(&[(Tone::Name, word), (Tone::Bad, b": command not found")]);
    Done::Status(127)
}
