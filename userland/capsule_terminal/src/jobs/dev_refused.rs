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

//! What a person reads when a program `nonos dev run` started was refused
//! something they can grant it. The kernel says a refusal only on its log, as
//! a `[CAP-DENY]` line naming the pid: a call whose gate the program failed
//! (`syscall=NAME(NR)`, the gate in dev_gates.rs) or a service it may not
//! reach (`ipc to NAME needs caps R, holds H`). Once the program ended, each
//! of its lines whose missing capabilities are all ones a person grants
//! (nonos_dev's words) is said in those words, with how to allow it: `nonos
//! dev grant` when the manifest's `may ask for` names it, else the line to
//! add first. A refusal no grant would undo is left to the log.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// A program `nonos dev run` started: its folder name, what its manifest
/// says it needs, which it was started holding, and what it may ask for.
pub struct DevApp {
    pub name: String,
    pub held: u64,
    pub optional: u64,
}

const TAG: &[u8] = b"[CAP-DENY] pid=";

/// The capabilities a `[CAP-DENY]` line about `pid` says it lacked, given
/// that it held `held` when it started; None for a line about another
/// process, of another form, or that names nothing it lacked.
pub fn lacked(line: &[u8], pid: u32, held: u64, gates: &[(u64, u64)]) -> Option<u64> {
    let rest = line.strip_prefix(TAG)?;
    let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 || number(&rest[..digits], 10)? != u64::from(pid) {
        return None;
    }
    let rest = rest[digits..].strip_prefix(b" ")?;
    let missing = if let Some(call) = rest.strip_prefix(b"syscall=") {
        let open = call.iter().position(|b| *b == b'(')?;
        let close = call.iter().position(|b| *b == b')')?;
        let nr = number(call.get(open + 1..close)?, 10)?;
        let gate = gates.iter().find(|(n, _)| *n == nr)?.1;
        gate & !held
    } else if rest.starts_with(b"ipc to ") {
        let needs = after(rest, b" needs caps 0x")?;
        let holds = after(rest, b", holds 0x")?;
        needs & !holds
    } else {
        return None;
    };
    (missing != 0).then_some(missing)
}

/// The hex number right after `key` in `line`.
fn after(line: &[u8], key: &[u8]) -> Option<u64> {
    let at = line.windows(key.len()).position(|w| w == key)? + key.len();
    let hex = line[at..].iter().take_while(|b| b.is_ascii_hexdigit()).count();
    number(&line[at..at + hex], 16)
}

fn number(digits: &[u8], radix: u32) -> Option<u64> {
    u64::from_str_radix(core::str::from_utf8(digits).ok()?, radix).ok()
}

/// The phrases of `words` that `missing` takes whole, when they cover every
/// bit of it; None when a bit of it is none a person grants.
fn phrases<'w>(missing: u64, words: &[(&'w str, u64)]) -> Option<Vec<&'w str>> {
    let taken: Vec<(&str, u64)> = words.iter().copied().filter(|(_, b)| missing & b != 0).collect();
    let covered = taken.iter().fold(0, |all, (_, b)| all | b);
    (missing & !covered == 0).then(|| taken.into_iter().map(|(w, _)| w).collect())
}

/// What the person reads about the refusals of `app`, run as `pid`, in the
/// kernel log `tail`: one line for each phrase, in the order of `words`.
pub fn said(
    app: &DevApp,
    pid: u32,
    tail: &[u8],
    words: &[(&str, u64)],
    gates: &[(u64, u64)],
) -> Vec<String> {
    let mut wanted = 0u64;
    for line in tail.split(|b| *b == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if let Some(missing) = lacked(line, pid, app.held, gates) {
            if phrases(missing, words).is_some() {
                wanted |= missing;
            }
        }
    }
    let name = &app.name;
    let mut lines = Vec::new();
    for (phrase, bits) in words.iter().copied().filter(|(_, b)| wanted & b != 0) {
        lines.push(if app.optional & bits == bits {
            format!(
                "{name} was refused: it wanted to {phrase}. To allow it, type \
                 \"nonos dev grant {name} {phrase}\", then \"nonos dev confirm\" with \
                 the code the console shows, and run it again."
            )
        } else {
            format!(
                "{name} was refused: it wanted to {phrase}, which its manifest does not \
                 ask for. To allow it, add \"{phrase}\" to the \"may ask for:\" line of \
                 {name}/app.manifest, run \"nonos dev build {name}\", then \
                 \"nonos dev grant {name} {phrase}\"."
            )
        });
    }
    lines
}
