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
//! Whether `nonos dev build` keeps what its run wrote. Only a run that ended
//! with 0 and wrote an ELF image is tagged, and the program is kept only
//! when both tags were made: the start tag over what it needs, the ceiling
//! tag over that and what it may ask for. Anything else keeps nothing, so
//! out/ stays as it was, and says why. A terminal without LocalSign (a
//! those of release image) is refused its tags and keeps nothing.

use alloc::string::String;
use alloc::vec::Vec;

/// The answer of the kernel to a tag asked for without LocalSign (EPERM).
pub const NO_LOCAL_SIGN: i64 = -1;

/// Why nothing was kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotKept {
    /// The run ended with this status.
    Failed(i32),
    /// The run wrote something that is not an ELF image.
    NoProgram,
    /// The kernel refused a tag with this errno.
    NotTagged(i64),
}

impl NotKept {
    /// The line after `nonos dev build: `.
    pub fn says(&self, name: &str) -> String {
        match self {
            NotKept::Failed(s) => {
                alloc::format!("{name} did not build (status {s}); the toolchain's messages are above")
            }
            NotKept::NoProgram => alloc::format!("the build of {name} wrote no program"),
            NotKept::NotTagged(NO_LOCAL_SIGN) => alloc::format!(
                "{name} was built but not tagged: the Terminal holds no LocalSign on this image; out/ is as it was"
            ),
            NotKept::NotTagged(e) => {
                alloc::format!("{name} was built but not tagged: refused, {e}; out/ is as it was")
            }
        }
    }
}

/// The two tags to write beside `program`, or why nothing is kept. `tag`
/// asks the kernel for the tag of this machine over the program holding `caps`.
pub fn judge(
    status: i32,
    program: &[u8],
    tag: &mut dyn FnMut(u64) -> Result<Vec<u8>, i64>,
    required: u64,
    ceiling: u64,
) -> Result<(Vec<u8>, Vec<u8>), NotKept> {
    if status != 0 {
        return Err(NotKept::Failed(status));
    }
    if !program.starts_with(b"\x7fELF") {
        return Err(NotKept::NoProgram);
    }
    let start = tag(required).map_err(NotKept::NotTagged)?;
    let top = tag(ceiling).map_err(NotKept::NotTagged)?;
    Ok((start, top))
}
