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
//! A direct read asked again while the disk is not ready: EAGAIN is asked
//! again for as long as the wait allows and the file then reads back
//! whole; a wait that says no passes the EAGAIN on as a refusal; and
//! another errno is never asked again. EAGAIN is the number the ABI gives.

use crate::blocks::BLOCK;
use crate::checked::{Checked, Fail, Source};
use crate::direct_checked_tests::{disk, model, Disk};
use crate::ready::{Ready, EAGAIN};
use nonos_hash::sha256;

/// A disk that answers EAGAIN to its first `left` fills.
struct Late {
    disk: Disk,
    left: u32,
}

impl Source for Late {
    fn fill(&mut self, bytes: u64, at: u64, len: u64) -> Result<(), i64> {
        if self.left > 0 {
            self.left -= 1;
            return Err(EAGAIN);
        }
        self.disk.fill(bytes, at, len)
    }

    fn view(&mut self, n: usize) -> &[u8] {
        self.disk.view(n)
    }
}

fn yes() -> bool {
    true
}

fn no() -> bool {
    false
}

fn never() -> bool {
    panic!("only EAGAIN is asked again")
}

fn open(left: u32, refuse: Option<i64>, wait: fn() -> bool) -> Result<Checked<Ready<Late>>, Fail> {
    let file = model(2 * BLOCK as usize + 9);
    let source = Ready { source: Late { disk: disk(&file, refuse).0, left }, wait };
    Checked::open(source, &[(file.len() as u64, sha256(&file))], &mut |_, _| {})
}

#[test]
fn a_disk_not_ready_yet_is_asked_again_and_then_reads_whole() {
    let file = model(2 * BLOCK as usize + 9);
    let mut d = open(5, None, yes).expect("read once the disk is ready");
    let mut out = vec![0u8; file.len()];
    let n = d.read(0, 0, &mut out).expect("a checked read");
    assert_eq!(&out[..n], &file[..n]);
    assert_eq!(open(0, None, never).err(), None, "a ready disk never waits");
}

#[test]
fn a_wait_that_says_no_or_another_errno_is_a_refusal() {
    assert_eq!(open(1, None, no).err(), Some(Fail::Refused(EAGAIN)));
    assert_eq!(open(0, Some(-19), never).err(), Some(Fail::Refused(-19)));
    let abi = include_str!("../../../abi/syscalls.toml");
    assert!(abi.lines().any(|l| l.split_whitespace().eq(["EAGAIN", "=", &EAGAIN.to_string()])));
}
