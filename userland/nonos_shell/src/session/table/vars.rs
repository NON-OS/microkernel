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

//! The variables of the session: `env`, `set`, `unset`, and `read` from input.

use super::super::script::is_name;
use super::super::{Session, VAR_REFUSED};
use crate::host::Host;
use crate::out::ShellOut;

pub(super) fn env(s: &Session, out: &mut dyn ShellOut) -> bool {
    for (n, v) in &s.vars {
        out.writeln(&[&n[..], b"=", &v[..]].concat());
    }
    true
}

pub(super) fn set(s: &mut Session, out: &mut dyn ShellOut, w: &[&[u8]]) -> bool {
    match w {
        [_, name, value @ ..] if is_name(name) => keep(s, out, name, &value.join(&b' ')),
        _ => {
            out.writeln(b"usage: set NAME [VALUE...]");
            false
        }
    }
}

pub(super) fn unset(s: &mut Session, out: &mut dyn ShellOut, w: &[&[u8]]) -> bool {
    match w {
        [_, name] => {
            s.vars.retain(|(n, _)| n != name);
            true
        }
        _ => {
            out.writeln(b"usage: unset NAME");
            false
        }
    }
}

/// `read NAME`: the next input line, without its newline, as NAME. At the end
/// of input, or with none (the Terminal, nsh), NAME stays and read fails.
pub(super) fn read(s: &mut Session, o: &mut dyn ShellOut, h: &mut dyn Host, w: &[&[u8]]) -> bool {
    let name = match w {
        [_, name] if is_name(name) => *name,
        _ => {
            o.writeln(b"usage: read NAME");
            return false;
        }
    };
    let Some(line) = h.read_line() else { return false };
    keep(s, o, name, &line)
}

fn keep(s: &mut Session, out: &mut dyn ShellOut, name: &[u8], value: &[u8]) -> bool {
    let set = s.set_var(name, value);
    if !set {
        out.writeln(VAR_REFUSED);
    }
    set
}
