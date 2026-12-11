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

//! The view of a family made from arbitrary bytes, and what the lines of /proc must
//! look like, for the proc_views fuzz target and the tests. Every process
//! has descriptors of any kind, taken through the real open_fds, and an
//! address space whose regions lie in user space, as guest/region.rs keeps
//! them, the ending of the stack at STACK_TOP; every path it holds is absolute.

use super::exe::Exe;
use super::proc::{fds, maps};
use super::view::{Proc, View};
use crate::linux::guest::{Fd, Guest, Kind, Region, STACK_TOP, USER_MAX};

#[rustfmt::skip]
const KINDS: [Kind; 18] = [
    Kind::Free, Kind::Stdin, Kind::Stdout, Kind::Stderr, Kind::File, Kind::Dir, Kind::Socket,
    Kind::Unix, Kind::Memfd, Kind::Epoll, Kind::Timer, Kind::Pipe, Kind::Resolver, Kind::Event,
    Kind::Device, Kind::Signal, Kind::Pty, Kind::Pidfd,
];

/// Bytes read off the front, as numbers or short strings; zeros once out.
pub struct Bytes<'a>(pub &'a [u8]);

impl Bytes<'_> {
    pub fn n(&mut self, len: usize) -> u64 {
        let (now, rest) = self.0.split_at(len.min(self.0.len()));
        self.0 = rest;
        now.iter().rev().fold(0, |v, b| v << 8 | u64::from(*b))
    }

    pub fn text(&mut self) -> Vec<u8> {
        let len = self.n(1) as usize % 24;
        let (now, rest) = self.0.split_at(len.min(self.0.len()));
        self.0 = rest;
        now.to_vec()
    }
}

/* A path as a guest descriptors and working directory hold one. */
fn absolute(name: Vec<u8>) -> Vec<u8> {
    [&b"/"[..], &name].concat()
}

fn process(b: &mut Bytes, ns: u32) -> Proc {
    let mut guest = Guest::default();
    for _ in 0..b.n(1) % 6 {
        let mut fd = Fd::new(KINDS[b.n(1) as usize % KINDS.len()], absolute(b.text()));
        (fd.handle, fd.offset, fd.writable) = (b.n(4) as u32, b.n(8), b.n(1) & 1 != 0);
        (fd.nonblock, fd.cloexec) = (b.n(1) & 1 != 0, b.n(1) & 1 != 0);
        guest.fds.push(fd);
    }
    let mut regions = Vec::new();
    for _ in 0..b.n(1) % 6 {
        let (page, len) = (b.n(5) & !0xfff, (b.n(3) & !0xfff) + 0x1000);
        let at = if page & 0x1000 != 0 { STACK_TOP - len.min(STACK_TOP) } else { page % USER_MAX };
        let (len, bits) = (len.min(USER_MAX - at), b.n(1));
        let (write, exec, backed) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
        regions.push(Region { at, len, write, exec, backed, ..Region::default() });
    }
    let tids = (0..b.n(1) % 4).map(|i| (ns + 1 + i as u32 * b.n(1) as u32, 0)).collect();
    let exe = Exe { path: b.text(), comm: b.text(), ..Exe::default() };
    let (cwd, brk, fds) = (absolute(b.text()), (b.n(5), b.n(5)), fds::open_fds(&guest));
    let (ppid, pgid, sid, umask, reaped) = (0, ns, ns, 0o22, Default::default());
    let (sleeping, caught, ignored, kernel) = (false, 0, 0, ns);
    #[rustfmt::skip]
    let p = Proc {
        ns, kernel, ppid, pgid, sid, tids, sleeping, exe, cwd, fds, regions, brk, umask, caught,
        ignored, reaped,
    };
    p
}

/// One to three processes, numbered 1, 8 and 15, made from the front of
/// `data`; the bytes left over are returned too.
pub fn family(data: &[u8]) -> (View, &[u8]) {
    let mut b = Bytes(data);
    let procs = (0..b.n(1) % 3 + 1).map(|i| process(&mut b, 1 + i as u32 * 7)).collect();
    (View { me: 1, thread: 1, procs }, b.0)
}

/// Whether `out` is text of whole lines, each one `ok` passes.
pub fn lines_ok(out: &[u8], ok: impl FnMut(&str) -> bool) -> bool {
    let text = core::str::from_utf8(out).unwrap_or("");
    text.ends_with('\n') && text.lines().all(ok)
}

/// Whether /proc/<pid>/maps is one line per region in address order, each
/// `start-end perms 00000000 00:00 0`, private, and named only [stack] or
/// [heap], past the column Linux names at.
pub fn maps_ok(p: &Proc) -> bool {
    let out = maps::maps(p);
    let mut last = 0;
    let line = |l: &str| {
        let Some((span, rest)) = l.split_once(' ') else { return false };
        let Some((from, to)) = span.split_once('-') else { return false };
        let num = |h: &str| u64::from_str_radix(h, 16).ok().filter(|_| h.len() >= 8);
        let (Some(from), Some(to)) = (num(from), num(to)) else { return false };
        let (plain, name) = rest.split_at(rest.len().min(21));
        let padded = l.get(..72).is_some_and(|p| p.trim_end().len() == span.len() + 22);
        let names = [" [stack]", " [heap]"];
        let named = name.is_empty() || padded && l.get(72..).is_some_and(|n| names.contains(&n));
        let perms = plain.len() == 21 && plain.ends_with("p 00000000 00:00 0");
        let ordered = last <= from && from <= to;
        last = from;
        perms && named && ordered
    };
    let one_each = out.iter().filter(|c| **c == b'\n').count() == p.regions.len();
    one_each && (out.is_empty() || lines_ok(&out, line))
}
