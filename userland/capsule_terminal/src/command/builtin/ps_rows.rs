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

//! The lines of `ps`, as a person reads them: each process by its name,
//! what it is doing in plain words, and the memory it holds in MB. They
//! are laid out for the width of the Terminal: a table where it fits, and
//! where it does not, at a large text size, each process on two lines, its
//! name and then the rest, so nothing is cut at the right edge.

use alloc::vec;
use alloc::vec::Vec;

use crate::term::util::format_u64;

/// One process, as the kernel process table hands it (MkProcStat).
#[derive(Clone, Copy, Debug)]
pub struct Proc<'a> {
    pub pid: u32,
    pub name: &'a [u8],
    /// The scheduler state code (procstat_codes.rs).
    pub state: u8,
    /// Its resident memory, in KiB.
    pub mem_kb: u64,
}

/// The state code of the scheduler in plain words: runnable or on a CPU is
/// running; sleeping, as in a wait for a message, a signal or a time, is
/// waiting; stopped is stopped; a process that has ended and is not yet
/// gone from the table has ended.
pub fn state_said(state: u8) -> &'static [u8] {
    match state {
        0..=2 => b"running",
        3 => b"waiting",
        4 => b"stopped",
        _ => b"ended",
    }
}

/// `kb` in MB with one decimal, rounded; memory held but less than a tenth
/// of a MB is shown as 0.1, so a process holding some is never shown none.
pub fn mb(kb: u64) -> Vec<u8> {
    let mut tenths = kb.saturating_mul(10).saturating_add(512) / 1024;
    if kb > 0 && tenths == 0 {
        tenths = 1;
    }
    let mut num = [0u8; 20];
    let n = format_u64(tenths / 10, &mut num);
    let mut out = Vec::from(&num[..n]);
    out.push(b'.');
    out.push(b'0' + (tenths % 10) as u8);
    out.extend_from_slice(b" MB");
    out
}

fn number(v: u32) -> Vec<u8> {
    let mut num = [0u8; 12];
    let n = format_u64(u64::from(v), &mut num);
    Vec::from(&num[..n])
}

/// The gap between two columns of the table.
const GAP: usize = 2;
/// The widest the column of names grows; a longer name runs into the gap
/// and its row is written as two lines instead.
const NAME_MAX: usize = 24;
const STATE: usize = 7;
/// How far the rest of a process stands under its name.
const INDENT: usize = 2;

fn pad(line: &mut Vec<u8>, to: usize) {
    line.resize(line.len().max(to), b' ');
}

/// The lines of `ps` for `procs` at a Terminal `cols` characters wide.
pub fn lines(procs: &[Proc<'_>], cols: usize) -> Vec<Vec<u8>> {
    // Each said once: the widths are read from them, and the rows written.
    let mems: Vec<Vec<u8>> = procs.iter().map(|p| mb(p.mem_kb)).collect();
    let pids: Vec<Vec<u8>> = procs.iter().map(|p| number(p.pid)).collect();
    let name_w = procs.iter().map(|p| p.name.len()).max().unwrap_or(0).clamp(4, NAME_MAX);
    let mem_w = mems.iter().map(Vec::len).max().unwrap_or(0).max(6);
    let pid_w = pids.iter().map(Vec::len).max().unwrap_or(0).max(3);
    let wide = name_w + GAP + STATE + GAP + mem_w + GAP + pid_w;
    let mut out = Vec::with_capacity(procs.len() + 1);
    if wide <= cols {
        let mut head = Vec::from(&b"name"[..]);
        pad(&mut head, name_w + GAP);
        head.extend_from_slice(b"state");
        pad(&mut head, name_w + GAP + STATE + GAP + mem_w - 6);
        head.extend_from_slice(b"memory");
        pad(&mut head, wide - 3);
        head.extend_from_slice(b"pid");
        out.push(head);
    }
    for ((p, mem), pid) in procs.iter().zip(&mems).zip(&pids) {
        let state = state_said(p.state);
        if wide <= cols && p.name.len() <= name_w {
            // Made at the row's width, so padding it grows nothing.
            let mut line = Vec::with_capacity(wide);
            line.extend_from_slice(p.name);
            pad(&mut line, name_w + GAP);
            line.extend_from_slice(state);
            pad(&mut line, name_w + GAP + STATE + GAP + mem_w - mem.len());
            line.extend_from_slice(mem);
            pad(&mut line, wide - pid.len());
            line.extend_from_slice(pid);
            out.push(line);
            continue;
        }
        // Two lines: the name, broken at the right edge when it is longer
        // than the Terminal is wide, then the rest beneath it, indented.
        let edge = cols.max(1);
        out.extend(p.name.chunks(edge).map(Vec::from));
        let mut pid_said = Vec::from(&b"pid "[..]);
        pid_said.extend_from_slice(pid);
        let parts = [state, mem.as_slice(), pid_said.as_slice()];
        let joined = parts.iter().map(|w| w.len()).sum::<usize>() + 2 * (parts.len() - 1);
        if INDENT + joined <= cols {
            let mut rest = vec![b' '; INDENT];
            rest.extend_from_slice(&parts.join(&b", "[..]));
            out.push(rest);
        } else {
            for part in parts {
                let mut rest = vec![b' '; INDENT];
                rest.extend_from_slice(part);
                out.push(rest);
            }
        }
    }
    out
}
