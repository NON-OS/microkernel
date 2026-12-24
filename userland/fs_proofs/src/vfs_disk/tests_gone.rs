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

//! A disk that goes away part way through a keep: the store reads, and then
//! no disk takes the write. The keep is no disk, not a fault, and the
//! console is told in plain words that the drive holding the store was
//! removed and the file was not saved; on a boot where no store write ever
//! landed, that no disk holds the store.

use nonos_libc::{disk, take_debug_lines};

use super::blk::error::BlkError;
use super::blk::store_write::{append, no_device_line};
use super::fixture::{image, install, refs, three, Layout};

const GONE: &[u8] = b"[VFS] the drive holding the store was removed; the file was not saved";
const NONE: &[u8] = b"[VFS] no disk the kernel drives holds the store; the write did not land";

#[test]
fn a_disk_gone_in_the_middle_of_a_keep_is_said_in_plain_words() {
    install(&image(&refs(&three()), Layout::Installer));
    assert_eq!(append("/nonos/kept/first", b"landed"), Ok(()));
    let _ = take_debug_lines();
    disk::copy_only();
    assert_eq!(append("/nonos/kept/second", b"cut"), Err(BlkError::NoService));
    assert_eq!(take_debug_lines(), [GONE.to_vec()], "one line for the keep cut short");
}

#[test]
fn the_line_says_which_of_the_two_it_is() {
    assert_eq!(no_device_line(true), GONE);
    assert_eq!(no_device_line(false), NONE);
}

#[test]
fn a_keep_that_lands_says_nothing() {
    install(&image(&refs(&three()), Layout::Installer));
    let _ = take_debug_lines();
    assert_eq!(append("/nonos/kept/quiet", b"landed"), Ok(()));
    let said = take_debug_lines();
    assert!(!said.iter().any(|l| l.starts_with(b"[VFS] ")), "{said:?}");
}
