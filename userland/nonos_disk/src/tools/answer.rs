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

//! What an installer makes of each answer of MkToolchainList and
//! MkToolchainRead, apart from the calls, so the host tests hold it. A
//! short read is no read, and a read is asked again only while another
//! caller holds the claim on the hashes of the bundle (EAGAIN).

use super::source::{Listed, LISTED_LEN};

pub const ENOENT: i64 = -2;
pub const EIO: i64 = -5;
pub const EAGAIN: i64 = -11;

/// What one MkToolchainRead answer for `want` bytes means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadAnswer {
    /// Every byte asked, each checked by the kernel.
    Whole,
    /// Another caller reads the hashes of the bundle: ask again.
    Again,
    /// The read failed with this errno; any answer that is not an errno
    /// and not the whole length is EIO.
    Failed(i64),
}

pub fn read_answer(rc: i64, want: usize) -> ReadAnswer {
    match rc {
        EAGAIN => ReadAnswer::Again,
        rc if rc < 0 => ReadAnswer::Failed(rc),
        rc if usize::try_from(rc) == Ok(want) => ReadAnswer::Whole,
        _ => ReadAnswer::Failed(EIO),
    }
}

/// The bundle MkToolchainList answered `rc` for, with `raw` its answer:
/// `None` past the last, else the errno.
pub fn list_answer(rc: i64, raw: &[u8; LISTED_LEN]) -> Result<Option<Listed>, i64> {
    match rc {
        0 => Ok(Some(Listed::from_answer(raw))),
        ENOENT => Ok(None),
        rc if rc < 0 => Err(rc),
        _ => Err(EIO),
    }
}
