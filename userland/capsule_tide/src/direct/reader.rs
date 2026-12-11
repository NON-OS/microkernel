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
//! Model files read by the drive straight into the read surface
//! (docs/kernel/tide-direct-read.md), checked block by block (`checked`).

use super::checked::{Checked, Fail, Source};
use super::surface::Surface;
use nonos_libc::mk_data_import_read;

/// The direct reader: the read surface, checked.
pub type Direct = Checked<Surface>;

/// The reader for a model files as (bytes, sha256): the read surface,
/// each file read whole through it once and checked, `tick` as
/// `Checked::open` calls it.
pub fn open(files: &[(u64, [u8; 32])], tick: &mut dyn FnMut(u64, u64)) -> Result<Direct, Fail> {
    Checked::open(Surface::new().map_err(Fail::Refused)?, files, tick)
}

impl Source for Surface {
    /// The drive writes `len` bytes of the `bytes`-long import from `at`
    /// into the surface.
    fn fill(&mut self, bytes: u64, at: u64, len: u64) -> Result<(), i64> {
        match mk_data_import_read(self.handle, bytes, at, len) {
            n if n >= 0 && n as u64 == len => Ok(()),
            n if n < 0 => Err(n),
            _ => Err(-5),
        }
    }

    fn view(&mut self, n: usize) -> &[u8] {
        Surface::view(self, n)
    }
}
