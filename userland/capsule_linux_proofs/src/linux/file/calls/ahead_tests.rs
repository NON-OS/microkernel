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

//! readahead answers as Linux does by the kind of descriptor
//! (file/calls/size/ahead.rs): a regular file takes the hint, any other
//! open descriptor is EINVAL, and no descriptor is EBADF.

use super::ahead::readahead_answer;
use crate::linux::guest::Kind;

const EBADF: i64 = 9;
const EINVAL: i64 = 22;

fn answer(kind: Option<Kind>) -> Result<(), i64> {
    readahead_answer(kind, EBADF, EINVAL)
}

#[test]
fn a_regular_file_takes_the_hint() {
    assert_eq!(answer(Some(Kind::File)), Ok(()));
    assert_eq!(answer(Some(Kind::Memfd)), Ok(()), "a memfd is a regular file to Linux");
}

#[test]
fn no_descriptor_is_ebadf() {
    assert_eq!(answer(None), Err(EBADF));
    assert_eq!(answer(Some(Kind::Free)), Err(EBADF), "a closed slot");
}

#[test]
fn every_other_kind_is_einval() {
    for kind in [
        Kind::Stdin,
        Kind::Stdout,
        Kind::Stderr,
        Kind::Dir,
        Kind::Socket,
        Kind::Unix,
        Kind::Epoll,
        Kind::Timer,
        Kind::Pipe,
        Kind::Resolver,
        Kind::Event,
        Kind::Device,
        Kind::Signal,
        Kind::Pty,
        Kind::Pidfd,
    ] {
        assert_eq!(answer(Some(kind)), Err(EINVAL));
    }
}
