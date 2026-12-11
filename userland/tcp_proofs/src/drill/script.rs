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
//! A packetdrill script read as data: each line a step at a time, a call
//! into the socket API, a segment the peer sends (`<`) or one the stack
//! must send (`>`). Comments, blank lines and the shared defaults include
//! are passed over; a shell line, an option line or a block the runner does
//! not read makes the script not applicable, with the line named.

use std::string::String;
use std::vec::Vec;

use super::script_line::{call, shell_block, time_of};

/// When a step happens: seconds from the start of the script, or from the last
/// the time of step when relative (`+`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    Abs(f64),
    Rel(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// A segment the peer sends, or one the stack must send.
    In(String),
    Out(String),
    /// A socket call, its arguments as written, and what it must return.
    Call { name: String, args: String, ret: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub line: usize,
    pub at: At,
    /// Written over a span of time (`+0...0.1`): a call that blocks until
    /// later segments let it complete.
    pub blocks: bool,
    pub kind: Kind,
}

/// Command-line options naming addresses and timing slack, which the host
/// harness has no use for.
const HARMLESS: [&str; 6] = ["--remote_ip=", "--local_ip=", "--gateway_ip=", "--netmask_ip=", "--tolerance_usecs=", "--tolerance_percent="];

/// The steps of `text`, or why the runner cannot read it.
pub fn read(text: &str) -> Result<Vec<Step>, String> {
    let mut steps = Vec::new();
    let mut shell: Option<(usize, String)> = None;
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split("//").next().unwrap_or("").trim();
        if let Some((at, mut block)) = shell.take() {
            block.push_str(line);
            block.push('\n');
            if line.contains('`') {
                shell_block(at, &block)?;
            } else {
                shell = Some((at, block));
            }
            continue;
        }
        if line.is_empty() {
            continue;
        }
        if let Some(cmd) = line.strip_prefix('`') {
            match cmd.strip_suffix('`') {
                Some(one) => shell_block(n + 1, one)?,
                None => shell = Some((n + 1, format!("{cmd}\n"))),
            }
            continue;
        }
        if HARMLESS.iter().any(|h| line.starts_with(h)) {
            continue;
        }
        if line.starts_with("--") || line.contains('{') || line.contains('}') {
            return Err(format!("line {}: not read by the runner: {line}", n + 1));
        }
        let (time, rest) = line.split_once(char::is_whitespace).ok_or(format!("line {}: no step", n + 1))?;
        let at = time_of(time).ok_or(format!("line {}: a time the runner does not read: {time}", n + 1))?;
        let rest = rest.trim();
        let kind = if let Some(p) = rest.strip_prefix('<') {
            Kind::In(p.trim().into())
        } else if let Some(p) = rest.strip_prefix('>') {
            Kind::Out(p.trim().into())
        } else {
            call(rest).ok_or(format!("line {}: not a call: {rest}", n + 1))?
        };
        steps.push(Step { line: n + 1, at, blocks: time.contains("..."), kind });
    }
    Ok(steps)
}
