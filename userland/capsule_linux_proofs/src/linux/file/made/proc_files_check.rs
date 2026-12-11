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

//! The shape Linux gives /proc/<pid>/stat, statm, status, cmdline,
//! environ and limits (fs/proc/array.c, base.c), for the tests and the
//! proc_files fuzz target: stat is the pid, the name as it is between
//! parentheses, and fifty numbers after the last ')'; status is one
//! "Key:\tvalue" a line, in the order of Linux, the name with '\n' and '\\'
//! escaped; cmdline and environ the bytes of the argument block, cut at
//! 64 KiB; limits the table of Linux.

use super::view::Proc;
use crate::linux::call::limit_for;

#[rustfmt::skip]
const KEYS: [&str; 33] = [
    "Name", "Umask", "State", "Tgid", "Ngid", "Pid", "PPid", "TracerPid", "Uid", "Gid",
    "FDSize", "Groups", "NStgid", "NSpid", "NSpgid", "NSsid", "VmSize", "VmRSS", "VmData",
    "VmStk", "Threads", "SigBlk", "SigIgn", "SigCgt", "CapInh", "CapPrm", "CapEff", "CapBnd",
    "CapAmb", "NoNewPrivs", "Seccomp", "Cpus_allowed", "Cpus_allowed_list",
];

pub fn stat_ok(p: &Proc, tid: u32, out: &[u8]) -> bool {
    let head = [format!("{tid} (").as_bytes(), &p.exe.comm, b")"].concat();
    let Some(after) = out.strip_prefix(&head[..]) else { return false };
    let close = out.iter().rposition(|c| *c == b')');
    let Ok(rest) = core::str::from_utf8(after) else { return false };
    let Some(rest) = rest.strip_prefix(' ').and_then(|r| r.strip_suffix('\n')) else {
        return false;
    };
    let fields: Vec<&str> = rest.split(' ').collect();
    let numbers = fields[1..].iter().all(|f| f.parse::<u64>().is_ok() || f.parse::<i64>().is_ok());
    let state = matches!(fields[0], "R" | "S");
    close == Some(head.len() - 1) && fields.len() == 50 && state && numbers
}

pub fn statm_ok(out: &[u8]) -> bool {
    let text = core::str::from_utf8(out).unwrap_or("");
    let Some(line) = text.strip_suffix('\n') else { return false };
    let fields: Vec<&str> = line.split(' ').collect();
    let zero = [2, 4, 6].iter().all(|i| fields.get(*i) == Some(&"0"));
    fields.len() == 7 && zero && fields.iter().all(|f| f.parse::<u64>().is_ok())
}

/// Linux escape of a name in status: '\n' and '\\' alone.
pub fn escaped(comm: &[u8]) -> Vec<u8> {
    let one = |c: &u8| match c {
        b'\n' => b"\\n".to_vec(),
        b'\\' => b"\\\\".to_vec(),
        c => vec![*c],
    };
    comm.iter().flat_map(one).collect()
}

pub fn status_ok(p: &Proc, out: &[u8]) -> bool {
    let Some(body) = out.strip_suffix(b"\n") else { return false };
    let lines: Vec<&[u8]> = body.split(|c| *c == b'\n').collect();
    let keyed = |(l, k): (&&[u8], &&str)| l.starts_with(format!("{k}:\t").as_bytes());
    let name = [&b"Name:\t"[..], &escaped(&p.exe.comm)].concat();
    let values = lines[1..].iter().all(|l| core::str::from_utf8(l).is_ok());
    lines.len() == KEYS.len()
        && lines.iter().zip(KEYS.iter()).all(keyed)
        && lines[0] == name
        && values
}

/// cmdline or environ: the bytes from `from` to `to`, at most 64 KiB of
/// them, as `image` (mapped at `at`) holds them, or nothing.
pub fn memory_ok(out: &[u8], image: &[u8], at: u64, from: u64, to: u64) -> bool {
    let len = to.saturating_sub(from).min(64 << 10) as usize;
    let start = from.checked_sub(at).and_then(|s| usize::try_from(s).ok());
    let held = start.and_then(|s| image.get(s..s.checked_add(len)?));
    match held {
        Some(bytes) if len > 0 => out == bytes,
        _ => out.is_empty(),
    }
}

pub fn limits_ok(out: &[u8]) -> bool {
    let text = core::str::from_utf8(out).unwrap_or("");
    let lines: Vec<&str> = text.lines().collect();
    let head = format!("{:<25} {:<20} {:<20} {:<10}", "Limit", "Soft Limit", "Hard Limit", "Units");
    let shown = |v: u64| if v == u64::MAX { "unlimited".to_string() } else { v.to_string() };
    let row = |(i, l): (usize, &&str)| {
        let (soft, hard) = limit_for(i as u64).unwrap_or((u64::MAX, u64::MAX));
        let named = l.get(..25).is_some_and(|n| n.trim_end().starts_with("Max "));
        let at = |from: usize| l.get(from..from + 20).map(str::trim_end);
        named && at(26) == Some(&shown(soft)) && at(47) == Some(&shown(hard))
    };
    let rows = lines.get(1..).is_some_and(|r| r.iter().enumerate().all(row));
    text.ends_with('\n') && lines.len() == 17 && lines[0] == head && rows
}
