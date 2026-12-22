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

//! What a stat of a path under `/toolchains` answers: the size of a file
//! and its mode from its entry, 0644 or 0755, so a program shows as one;
//! a directory as 0755. The bundles keep no times.

use super::shelf::Shelf;
use super::spot::{spot, Spot};
use super::tree::Node;
use crate::store::StoreError;

/// The mode of a directory, as the format holds it, without its type.
const DIR_MODE: u16 = 0o755;

impl Shelf {
    /// (size, is_dir, mtime, mode), as Store::stat answers; the handlers
    /// take the write bits off, as for every tree served read only.
    pub fn stat(&self, path: &str) -> Result<(u64, bool, u64, u16), StoreError> {
        let mut st = self.state.borrow_mut();
        match spot(path)? {
            Spot::Top if st.listed()?.is_empty() => Err(StoreError::NotFound),
            Spot::Top => Ok((0, true, 0, DIR_MODE)),
            Spot::In(name, inside) => match st.node(&name, inside)?.1 {
                Node::Dir => Ok((0, true, 0, DIR_MODE)),
                Node::File { len, mode, .. } => {
                    let bits = u16::try_from(mode.word() & 0o777).map_err(|_| StoreError::Io)?;
                    Ok((len, false, 0, bits))
                }
            },
        }
    }

    /// Whether the kernel lists a bundle: `/toolchains` then shows in the
    /// listing of its parent. A list not answered yet shows nothing.
    pub fn present(&self) -> bool {
        self.state.borrow_mut().listed().is_ok_and(|all| !all.is_empty())
    }
}
