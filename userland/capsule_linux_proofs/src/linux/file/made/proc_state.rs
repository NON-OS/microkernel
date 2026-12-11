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

//! A family in any state a guest can bring it to, from arbitrary bytes,
//! for /proc/<pid>/stat, statm, status, cmdline, environ and limits: the
//! name it was started by (comm_of cut of any argv[0]: any bytes but
//! NUL and '/', fifteen at most), any ids, threads, signal masks, start
//! time and argument bounds, the bytes of the argument block, NULs and all, at
//! any size, and, through the host doubles, any measured use, nice values
//! and resource limits.

use super::proc_check::{family, Bytes};
use super::view::View;
use crate::linux::call::{set_limits, set_nice};
use crate::linux::file::cpu::{set_usage, Usage};

/// Where the argument of each process block lies in its memory.
pub const ARGS_AT: u64 = 0x7fff_f000_0000;

fn usage(b: &mut Bytes) -> Usage {
    let mut n = || if b.n(1) & 1 != 0 { b.n(8) } else { b.n(2) };
    Usage { user: n(), system: n(), faults: n(), switches: n(), resident_kb: n() }
}

/// An argument bound: inside the block, past it, or anywhere at all.
fn bound(b: &mut Bytes, len: u64) -> u64 {
    match b.n(1) % 4 {
        0 => ARGS_AT + b.n(2) % (len + 1),
        1 => ARGS_AT + len + b.n(3),
        2 => b.n(8),
        _ => ARGS_AT,
    }
}

/// The family, and the memory at ARGS_AT of the process whose argument
/// block the peer reads (the first), which is set in the host double.
pub fn any_family(data: &[u8]) -> (View, Vec<u8>) {
    let (mut view, rest) = family(data);
    let mut b = Bytes(rest);
    let mut rows = Vec::new();
    for p in view.procs.iter_mut() {
        let comm = b.text().into_iter().filter(|c| *c != 0 && *c != b'/');
        p.exe.comm = comm.take(15).collect();
        (p.ppid, p.pgid, p.sid) = (b.n(4) as u32, b.n(4) as u32, b.n(4) as u32);
        (p.sleeping, p.umask) = (b.n(1) & 1 != 0, b.n(2) as u16 & 0o777);
        (p.caught, p.ignored, p.brk) = (b.n(8), b.n(8), (b.n(8), b.n(8)));
        (p.exe.start_ms, p.exe.stack, p.reaped) = (b.n(8), b.n(8), usage(&mut b));
        for t in 0..b.n(1) % 3 {
            p.tids.push((b.n(4) as u32, p.kernel + 100 + t as u32));
        }
        for &(_, k) in p.tids.iter().chain([(p.ns, p.kernel)].iter()) {
            rows.push((k, usage(&mut b)));
        }
        let len = b.n(3) % (256 << 10);
        (p.exe.args, p.exe.env, p.exe.end) = (bound(&mut b, len), bound(&mut b, len), b.n(8));
        if b.n(1) & 1 != 0 {
            p.exe.end = bound(&mut b, len);
        }
    }
    set_usage(rows);
    set_nice(view.procs.iter().map(|p| (p.kernel, b.n(1) as i8 as i64)).collect());
    let set: Vec<u64> = (0..16).filter(|_| b.n(1) & 1 != 0).collect();
    set_limits(set.into_iter().map(|r| (r, limit(&mut b))).collect());
    let image = argument_block(&mut b, view.procs[0].exe.end.saturating_sub(ARGS_AT));
    nonos_libc::peer::set_image(view.procs[0].kernel, ARGS_AT, image.clone());
    (view, image)
}

fn limit(b: &mut Bytes) -> (u64, u64) {
    let mut one = || if b.n(1) & 1 != 0 { u64::MAX } else { b.n(8) };
    (one(), one())
}

/// Strings and NULs from the input, repeated out to `len` bytes, at most
/// 256 KiB: past the 64 KiB a read is cut to.
fn argument_block(b: &mut Bytes, len: u64) -> Vec<u8> {
    let seed = b.text();
    let len = len.min(256 << 10) as usize;
    match seed.is_empty() {
        true => vec![0; len],
        false => seed.iter().copied().cycle().take(len).collect(),
    }
}
