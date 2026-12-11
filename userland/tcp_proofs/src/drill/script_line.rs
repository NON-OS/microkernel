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
//! The readers for one line of a script: a shell block, the time of a step and
//! a socket call.

use std::format;
use std::string::String;
use std::vec::Vec;

use super::script::{At, Kind};

/// The include every suite script opens with, at the depth of its directory; it
/// sets the defaults of Linux, which a shell block holding nothing else leaves
/// as they are.
const DEFAULTS: &str = "common/defaults.sh";

/// A shell block, from line `at`: one that only includes the defaults is
/// passed over; any other command sets what the host cannot.
pub fn shell_block(at: usize, block: &str) -> Result<(), String> {
    let cmds: Vec<&str> = block.lines().map(|l| l.trim().trim_matches('`').trim()).filter(|l| !l.is_empty()).collect();
    match cmds.iter().find(|c| !c.ends_with(DEFAULTS)) {
        None => Ok(()),
        Some(c) => Err(format!("line {at}: a shell command: {c}")),
    }
}

/// `0`, `0.1`, `+.1`, `+0`, and a range `+.01...0.011` read as its start.
pub fn time_of(t: &str) -> Option<At> {
    let t = t.split("...").next()?;
    match t.strip_prefix('+') {
        Some(r) => r.parse().ok().map(At::Rel),
        None => t.parse().ok().map(At::Abs),
    }
}

/// `name(args) = ret`, the arguments to the parenthesis that closes the
/// first, so a result with its own (`= -1 EPIPE (Broken pipe)`) reads.
pub fn call(s: &str) -> Option<Kind> {
    let open = s.find('(')?;
    let mut depth = 0;
    let close = s.char_indices().skip(open).find(|&(_, c)| {
        depth += match c {
            '(' => 1,
            ')' => -1,
            _ => 0,
        };
        depth == 0
    })?.0;
    let ret = s[close + 1..].trim().strip_prefix('=')?.trim();
    Some(Kind::Call { name: s[..open].trim().into(), args: s[open + 1..close].trim().into(), ret: ret.into() })
}
