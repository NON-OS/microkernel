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

//! The answer of an attempt the machine stopped is not asked for twice.
//! A run taken up puts the stopped attempt back and starts the next one;
//! when that one asks the coder the question the stopped one asked, word
//! for word, the answer kept in `talk/` is the answer, at no tokens. An
//! attempt stopped while its tests ran or its review was written so keeps
//! the change it had made. An answer that asks for a payment is the one
//! exception, and is asked again.

use std::fs;
use std::path::Path;

use super::steps::Work;
use super::talk::{question, MODEL};
use crate::engine::{Engine, Message};
use crate::purse::asked as asked_to_pay;

/// What a kept answer stands for in place of the engine: its text, no
/// tokens, its engine receipt and no session.
pub type Kept = (String, u64, (Option<[u8; 32]>, u64));

/// What the coder of task `i`, named `task`, answered in the attempt
/// before `n`, when the machine stopped that attempt and it was asked
/// exactly `asked`.
pub fn kept<E: Engine>(
    w: &Work<E>,
    (i, n): (u16, u16),
    task: &str,
    asked: &[Message],
) -> Option<Kept> {
    let n = n.checked_sub(1).filter(|n| w.stopped.contains(&(i, *n)))?;
    let dir: &Path = &w.dir;
    let name = format!("-coder-{task}-{n}.txt");
    let found = fs::read_dir(dir.join("talk")).ok()?.flatten().find(|e| {
        let file = e.file_name().to_string_lossy().into_owned();
        file.strip_suffix(&name).is_some_and(|seq| seq.bytes().all(|b| b.is_ascii_digit()))
    })?;
    let text = fs::read_to_string(found.path()).ok()?;
    let rest = text.strip_prefix(&question(asked))?;
    let rest = rest.rsplit_once(MODEL).map_or(rest, |(rest, _)| rest);
    let (answer, receipt) = match rest.rsplit_once("\n=== engine receipt\n") {
        Some((answer, hex)) => (answer, Some(unhex(hex.trim())?)),
        None => (rest.strip_suffix('\n')?, None),
    };
    // An answer that asks to pay is asked again: what the stopped attempt
    // paid is in the log, and no payment is made twice from a kept line.
    if !asked_to_pay(answer).is_empty() {
        return None;
    }
    w.cfg.tell("  the answer the stopped attempt got is used again");
    Some((answer.to_string(), 0, (receipt, 0)))
}

fn unhex(hex: &str) -> Option<[u8; 32]> {
    agent_graph::hash::unhex(hex.as_bytes())
}
