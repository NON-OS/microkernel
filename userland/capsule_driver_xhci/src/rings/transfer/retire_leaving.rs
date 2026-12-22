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

//! TRBs retired up to a TD that completed, leaving those queued after it.

use super::state::TransferRing;

impl TransferRing {
    /// A TD on the ring completed with `still` TRBs queued after it, which
    /// the controller has not yet been seen to run: an isoch ring holds the
    /// next batch while the last is played. Buffers kept stay kept; no
    /// isoch request keeps one.
    pub fn retire_leaving(&self, still: usize) {
        self.pending.set(still.min(self.pending.get()));
    }
}
