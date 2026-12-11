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
//! The direct reader opened, its answer said once on the log.

use super::{Direct, Fail};
use crate::stats::note;

/// The direct reader for a model files as (bytes, sha256), or None, said:
/// the disk cannot be lent to, or nothing confines it, or a file on the
/// disk is not that of its catalogue.
pub fn open_said(files: &[(u64, [u8; 32])]) -> Option<Direct> {
    match super::reader::open(files) {
        Ok(d) => {
            note(
                b"[TIDE] direct reads: the drive writes the model's blocks into the read surface\n",
            );
            Some(d)
        }
        // The disk plan has no import of the size of the file: the file is not
        // on this disk as an import, which the volume then says for itself.
        Err(Fail::Refused(e)) if e == i64::from(tide_abi::errno::ENOENT) => {
            note(b"[TIDE] direct reads: no import of the file's size on this disk; reading through the volume\n");
            None
        }
        Err(Fail::Refused(e)) => {
            note(
                alloc::format!(
                    "[TIDE] direct reads refused, errno {e}: reading through the volume\n"
                )
                .as_bytes(),
            );
            None
        }
        Err(Fail::Changed) => {
            note(b"[TIDE] direct reads: a file on the disk is not its catalogue's; reading through the volume\n");
            None
        }
    }
}
