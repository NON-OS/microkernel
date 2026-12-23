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

//! Whether the compositor heard of every row put on the surface it reads.
//! The copy takes a changed row once, so a commit that fails would leave its
//! old picture on the screen for good. It is owed instead: the next commit is
//! of the whole surface, and the loop that draws comes back for it.

use super::row_bands::{Band, Bands};

/// How long to wait before an owed commit is tried again.
pub const RETRY_MS: u64 = 100;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Commits {
    owed: bool,
}

impl Commits {
    /// A commit failed, and the whole surface has not been committed since.
    pub fn owed(&self) -> bool {
        self.owed
    }

    /// Commit `bands` of a surface of `rows` rows, or all of it when one is
    /// owed. `send` commits a band and says whether the compositor took it.
    pub fn send(&mut self, bands: Bands, rows: usize, mut send: impl FnMut(Band) -> bool) {
        let bands = if self.owed { Bands::whole(rows) } else { bands };
        self.owed = !bands.as_slice().iter().all(|&band| send(band));
    }
}
