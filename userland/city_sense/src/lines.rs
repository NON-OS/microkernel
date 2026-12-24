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
//! The kernel refusal lines and the report of the box, read into records:
//!
//!   [CAP-DENY] pid=41 syscall=MkLogTail(1196379981)
//!   [CAP-KILL] pid=41 capsule=hello syscall=MkLogTail(0x474f4c4d) allowlist=manifest:0x1819
//!   [BOX] v=2 preset=strict ... policy=<hex64> refused=3 write=1 ... started=yes exit=0 source=capsule_linux
//!   (a v1 line, from an older log, has no memory count)
//!
//! (src/syscall/contract/dispatch.rs, deny/line.rs; capsule_linux
//! boxed/line.rs). A line that does not read whole is not a record.

use nonos_eventlog::BOX_KIND_NAMES;

/// The value of `key=` in `line`, up to the next space.
pub fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let at = line.match_indices(key).find(|(i, _)| *i == 0 || line.as_bytes()[i - 1] == b' ')?.0;
    let rest = line[at + key.len()..].strip_prefix('=')?;
    Some(rest.split(' ').next().unwrap_or(rest))
}

fn number(s: &str) -> Option<u64> {
    match s.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16).ok(),
        None => s.parse().ok(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refused<'a> {
    pub pid: u32,
    pub syscall: u64,
    pub killed: bool,
    /// The capsule a kill line names; a deny line names none.
    pub capsule: Option<&'a str>,
}

/// The refusal a `[CAP-DENY]` or `[CAP-KILL]` line reports; a line without
/// either is none, and one with either that does not read is named.
/// A syscall the kernel refused, from a `[CAP-DENY]` or `[CAP-KILL]` line.
/// An IPC send or a name lookup the kernel refused is written as a
/// `[CAP-DENY]` line too, naming the target and no syscall. The event log
/// refusal record is a syscall (abi/event_log.md), so such a line is
/// known and not one of these, rather than one that does not read.
pub fn refusal(line: &str) -> Result<Option<Refused<'_>>, &'static str> {
    let killed = line.contains("[CAP-KILL]");
    if !killed && !line.contains("[CAP-DENY]") {
        return Ok(None);
    }
    if !killed && (line.contains(" ipc to ") || line.contains(" lookup ")) {
        return Ok(None);
    }
    refused(line, killed).map(Some).ok_or("a capability refusal line that does not read")
}

fn refused(line: &str, killed: bool) -> Option<Refused<'_>> {
    let call = field(line, "syscall")?;
    let nr = call.split_once('(')?.1.strip_suffix(')')?;
    Some(Refused {
        pid: field(line, "pid")?.parse().ok()?,
        syscall: number(nr)?,
        killed,
        capsule: if killed { Some(field(line, "capsule")?) } else { None },
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Boxed<'a> {
    pub preset: &'a str,
    pub policy: [u8; 32],
    pub refused: [u32; BOX_KIND_NAMES.len()],
    pub started: bool,
    pub exit: i32,
}

/// What a `[BOX] v=1` or `v=2` line reports; a line without it is none, and one
/// with it that does not read is named.
pub fn box_report(line: &str) -> Result<Option<Boxed<'_>>, &'static str> {
    let v1 = line.contains("[BOX] v=1 ");
    if !v1 && !line.contains("[BOX] v=2 ") {
        return Ok(None);
    }
    boxed(line, v1).map(Some).ok_or("a sandbox report line that does not read")
}

/// A v1 line, from a log written before the memory kind, names no memory
/// count: it reads as none refused. A v2 line names every kind.
fn boxed(line: &str, v1: bool) -> Option<Boxed<'_>> {
    let hex = field(line, "policy")?;
    let mut policy = [0u8; 32];
    if hex.len() != 64 {
        return None;
    }
    for (i, b) in policy.iter_mut().enumerate() {
        *b = u8::from_str_radix(hex.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    let mut refused = [0u32; BOX_KIND_NAMES.len()];
    for (n, name) in refused.iter_mut().zip(BOX_KIND_NAMES) {
        *n = match (field(line, name), v1 && name == "memory") {
            (None, true) => 0,
            (value, _) => value?.parse().ok()?,
        };
    }
    let started = match field(line, "started")? {
        "yes" => true,
        "no" => false,
        _ => return None,
    };
    Some(Boxed {
        preset: field(line, "preset")?,
        policy,
        refused,
        started,
        exit: field(line, "exit")?.parse().ok()?,
    })
}
