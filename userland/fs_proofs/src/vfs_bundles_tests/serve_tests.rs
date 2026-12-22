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

//! A file of a bundle opened, read, read at an offset across chunks,
//! sought and closed; a stat of each kind; reads that ask the kernel only
//! for bytes inside the file, and nothing at its end.

use nonos_libc::toolchain::toolchain_reads;
use nonos_toolchain_bundle::CHUNK;

use super::fixture::{bytes, go_bundle, open_read, store_over, OWNER};
use crate::bundles::is_bundle_fd;
use crate::store::{SeekWhence, StoreError};

#[test]
fn a_file_opens_reads_seeks_and_closes() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    let fd = open_read(&mut s, "/toolchains/go/bin/go").expect("open");
    assert!(is_bundle_fd(fd) && !crate::pkg::is_pkg_fd(fd));
    assert_eq!(s.read(fd, OWNER, 4).unwrap(), b"\x7fELF");
    assert_eq!(s.seek(fd, OWNER, SeekWhence::Cur, 1).unwrap(), 5);
    assert_eq!(s.read(fd, OWNER, 64).unwrap(), b"go");
    assert_eq!(s.read(fd, OWNER + 1, 1).err(), Some(StoreError::BadFd), "another process");
    assert_eq!(s.seek(fd, OWNER, SeekWhence::End, -2).unwrap(), 5);
    assert_eq!(s.seek(fd, OWNER, SeekWhence::Set, -1).err(), Some(StoreError::Inval));
    s.close(fd, OWNER).unwrap();
    assert_eq!(s.read(fd, OWNER, 1).err(), Some(StoreError::BadFd));
    assert_eq!(s.close(fd, OWNER).err(), Some(StoreError::BadFd));
}

#[test]
fn a_read_at_the_end_asks_the_kernel_nothing() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    let fd = open_read(&mut s, "/toolchains/go/src/fmt.go").expect("open");
    assert_eq!(s.read(fd, OWNER, 4096).unwrap(), b"package fmt\n");
    let asked = toolchain_reads();
    assert_eq!(s.read(fd, OWNER, 4096).unwrap(), b"");
    assert_eq!(s.seek(fd, OWNER, SeekWhence::Set, 1 << 40).unwrap(), 1 << 40);
    assert_eq!(s.read(fd, OWNER, 4096).unwrap(), b"");
    assert_eq!(s.read(fd, OWNER, 0).unwrap(), b"");
    assert_eq!(toolchain_reads(), asked, "no kernel read at or past the end");
}

#[test]
fn a_read_never_passes_the_end_of_its_file() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    let fd = open_read(&mut s, "/toolchains/go/bin/go").expect("open");
    assert_eq!(s.read(fd, OWNER, 1 << 16).unwrap(), b"\x7fELF go", "not the next payload");
}

#[test]
fn pread_across_chunks_reads_the_bytes_and_keeps_the_position() {
    let big = bytes(3 * CHUNK as usize + 77);
    let mut s = store_over(vec![go_bundle(&big)]);
    let fd = open_read(&mut s, "/toolchains/go/pkg/runtime.a").expect("open");
    assert_eq!(s.read(fd, OWNER, 3).unwrap(), &big[..3]);
    for at in [CHUNK - 5, 2 * CHUNK - 1, 3 * CHUNK] {
        let want = &big[at as usize..(at as usize + 4000).min(big.len())];
        assert_eq!(s.read_at(fd, OWNER, at, 4000).unwrap(), want, "at {at}");
    }
    assert_eq!(s.seek(fd, OWNER, SeekWhence::Cur, 0).unwrap(), 3, "pread moves nothing");
    let tail = s.read_at(fd, OWNER, big.len() as u64 - 2, 10).unwrap();
    assert_eq!(tail, &big[big.len() - 2..]);
}

#[test]
fn one_read_asks_at_most_a_mebibyte() {
    let big = bytes((1 << 20) + 300);
    let mut s = store_over(vec![go_bundle(&big)]);
    let fd = open_read(&mut s, "/toolchains/go/pkg/runtime.a").expect("open");
    let asked = toolchain_reads();
    assert_eq!(s.read(fd, OWNER, 4 << 20).unwrap(), &big[..1 << 20]);
    assert_eq!(s.read(fd, OWNER, 4 << 20).unwrap(), &big[1 << 20..]);
    assert_eq!(toolchain_reads(), asked + 2);
}

#[test]
fn stat_answers_the_size_and_mode_of_each_entry() {
    let s = store_over(vec![go_bundle(&bytes(5000))]);
    assert_eq!(s.stat("/toolchains/go/bin/go").unwrap(), (7, false, 0, 0o755), "a program");
    assert_eq!(s.stat("/toolchains/go/pkg/runtime.a").unwrap(), (5000, false, 0, 0o644));
    assert_eq!(s.stat("/toolchains/go/bin").unwrap(), (0, true, 0, 0o755));
    assert_eq!(s.stat("/toolchains/go").unwrap(), (0, true, 0, 0o755));
    assert_eq!(s.stat("/toolchains").unwrap(), (0, true, 0, 0o755));
    assert!(crate::is_read_only("/toolchains/go/bin/go"), "the handler takes the write bits off");
    let t = s.times("/toolchains/go/bin/go").unwrap();
    assert_eq!((t.accessed, t.modified, t.born), (0, 0, 0));
}

#[test]
fn each_path_has_its_own_fixed_number_apart_from_pkg() {
    let s = store_over(vec![go_bundle(&bytes(10))]);
    let go = s.ino("/toolchains/go/bin/go").unwrap();
    let fmt = s.ino("/toolchains/go/src/fmt.go").unwrap();
    assert_ne!(go, fmt);
    assert_eq!(go, s.ino("/toolchains/go/bin/go").unwrap());
    assert_eq!(go >> 62, 1, "the bundle bit, never the /pkg one");
    assert_eq!(s.ino("/toolchains/go/nope").err(), Some(StoreError::NotFound));
}

#[test]
fn opening_a_directory_or_the_top_is_refused() {
    let mut s = store_over(vec![go_bundle(&bytes(10))]);
    assert_eq!(open_read(&mut s, "/toolchains/go/bin").err(), Some(StoreError::IsDir));
    assert_eq!(open_read(&mut s, "/toolchains/go").err(), Some(StoreError::IsDir));
    assert_eq!(open_read(&mut s, "/toolchains").err(), Some(StoreError::IsDir));
}
