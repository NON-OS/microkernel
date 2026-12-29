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

//! An error answer's words: the error's type and, when it has one, the type
//! of the fault under it. An agent's error names its own kind and the fault
//! under that, as a relay the core could not reach does: `errorAgent BROKER
//! NETWORK`, where the kind alone said only that the agent failed.

use alloc::format;
use alloc::string::String;

use super::json::Value;

/// The members an agent error's kind keeps its own fault in.
const AGENT_FAULTS: [&str; 6] = ["brokerErr", "connErr", "smpErr", "cmdErr", "xftpErr", "ntfErr"];

pub fn error(v: &Value) -> String {
    let e = v.get("chatError");
    let kind = e.get("type").str().unwrap_or("error");
    let detail = e.at(&["errorType", "type"]).str().or(e.at(&["storeError", "type"]).str());
    let words = match (detail, agent(e.get("agentError"))) {
        (Some(d), _) => format!("{kind} {d}"),
        (None, Some(a)) => format!("{kind} {a}"),
        (None, None) => String::from(kind),
    };
    match full(e.at(&["storeError", "message"]).str()) {
        true => format!("{words} {FULL}"),
        false => words,
    }
}

/// The word added to an error the core gave because it could not write.
pub const FULL: &str = "full";

/// The messages SQLite's errors carry when the disk under a database is
/// full: its own words, or, as the core says it on a volume with no room
/// (seen with the pinned core on a full volume), a commit after SQLite
/// rolled the transaction back by itself.
const FULL_SAID: [&str; 2] =
    ["database or disk is full", "cannot commit - no transaction is active"];

/// Whether a store error's message says the disk was full. The message
/// itself is never shown: it may name a file.
fn full(message: Option<&str>) -> bool {
    message.is_some_and(|m| FULL_SAID.iter().any(|said| m.contains(said)))
}

/// An agent error's kind, and the type of its fault when it names one.
pub(super) fn agent(a: &Value) -> Option<String> {
    let kind = a.get("type").str()?;
    let fault = AGENT_FAULTS.iter().find_map(|m| a.at(&[m, "type"]).str());
    Some(match fault {
        Some(f) => format!("{kind} {f}"),
        None => String::from(kind),
    })
}
