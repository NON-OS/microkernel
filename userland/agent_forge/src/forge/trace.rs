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

//! The NEVL records no NTGE event carries: each file an attempt changed,
//! with the lines it added and removed and the size it left.

use super::error::ForgeError;
use super::steps::Work;
use crate::engine::Engine;
use crate::nevl::Body;
use crate::tree::{counts, Change};

const EDIT: u16 = 0x0103;

pub fn edits<E: Engine>(w: &mut Work<E>, i: u16, change: &[Change]) -> Result<(), ForgeError> {
    for c in change {
        let (added, removed) = counts(c);
        let size = c.after.as_ref().map_or(0, |b| b.len() as u64);
        let body = Body::default()
            .u32(u32::from(i))
            .u16(i)
            .u32(added)
            .u32(removed)
            .u64(size)
            .text(&c.path);
        w.rec.nevl().append(EDIT, &body.0)?;
    }
    Ok(())
}
