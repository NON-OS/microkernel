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

//! /proc/<pid>/stat, status, cmdline, environ and limits on processes the
//! proc_files fuzz target found rendered unlike Linux: a name that is not
//! UTF-8, as comm_of cut of fifteen bytes makes of a name whose
//! characters take two, was shown as no name at all; a name with a
//! the Name line of newline split status in two.

use super::proc::pid_files::content;
use super::proc_check::family;
use super::proc_files_check::{limits_ok, memory_ok, stat_ok, statm_ok, status_ok};
use super::view::Proc;
use crate::linux::call::set_limits;

const AT: u64 = 0x7000_0000;

fn named(comm: &[u8]) -> Proc {
    let mut p = family(&[]).0.procs.remove(0);
    p.exe.comm = comm.to_vec();
    p
}

#[test]
fn a_name_cut_inside_a_character_is_shown_as_its_bytes() {
    let comm = &"ééééééééé".as_bytes()[..15];
    let p = named(comm);
    let stat = content(&p, p.ns, b"stat").unwrap();
    assert!(stat.starts_with(&[&b"1 ("[..], comm, b") R "].concat()), "{stat:?}");
    assert!(stat_ok(&p, p.ns, &stat));
    let status = content(&p, p.ns, b"status").unwrap();
    assert!(status.starts_with(&[&b"Name:\t"[..], comm, b"\n"].concat()));
    assert!(status_ok(&p, &status));
}

#[test]
fn a_name_with_a_newline_or_backslash_is_escaped_in_status_alone() {
    let p = named(b"a\nb\\c");
    let status = content(&p, p.ns, b"status").unwrap();
    assert!(status.starts_with(b"Name:\ta\\nb\\\\c\nUmask:\t"), "{status:?}");
    assert!(status_ok(&p, &status));
    let stat = content(&p, p.ns, b"stat").unwrap();
    assert!(stat.starts_with(b"1 (a\nb\\c) R "), "stat shows the name as it is");
    assert_eq!(content(&p, p.ns, b"comm").unwrap(), b"a\nb\\c\n");
}

#[test]
fn a_name_holding_a_paren_ends_at_the_last_one() {
    let p = named(b"x) R (y z");
    assert!(stat_ok(&p, p.ns, &content(&p, p.ns, b"stat").unwrap()));
    assert!(statm_ok(&content(&p, p.ns, b"statm").unwrap()));
}

#[test]
fn the_argument_block_is_its_own_bytes_cut_at_64_kib() {
    let mut p = named(b"sh");
    let image: Vec<u8> = b"sh\0-c\0\0x\0".iter().copied().cycle().take(100 << 10).collect();
    nonos_libc::peer::set_image(p.kernel, AT, image.clone());
    (p.exe.args, p.exe.env, p.exe.end) = (AT, AT + 9, AT + (100 << 10));
    let cmdline = content(&p, p.ns, b"cmdline").unwrap();
    assert_eq!(cmdline, b"sh\0-c\0\0x\0");
    let environ = content(&p, p.ns, b"environ").unwrap();
    assert_eq!(environ.len(), 64 << 10);
    assert!(memory_ok(&environ, &image, AT, p.exe.env, p.exe.end));
    (p.exe.env, p.exe.end) = (u64::MAX, 0);
    assert!(content(&p, p.ns, b"cmdline").unwrap().len() == 64 << 10);
    assert!(content(&p, p.ns, b"environ").unwrap().is_empty(), "an end before its start");
}

#[test]
fn limits_show_any_limit_in_linux_table() {
    set_limits(vec![(0, (0, u64::MAX)), (7, (u64::MAX - 1, 1024)), (15, (7, 7))]);
    let p = named(b"sh");
    let out = content(&p, p.ns, b"limits").unwrap();
    assert!(limits_ok(&out), "{}", String::from_utf8_lossy(&out));
    let open = String::from_utf8(out).unwrap().lines().nth(8).unwrap().to_string();
    assert_eq!(
        open,
        format!("{:<25} {:<20} {:<20} {:<10}", "Max open files", u64::MAX - 1, 1024, "files")
    );
}
