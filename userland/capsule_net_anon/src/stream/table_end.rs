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

//! A stream granted more cells, or ended with its circuit.

use crate::circuit::window::STREAM_INCREMENT;

use super::stage::StreamStage;
use super::table::{Stream, REASON_DESTROY};

impl Stream {
    /// The far end granted this stream another STREAM_INCREMENT cells.
    pub fn credit_package(&mut self) {
        self.package_window = self.package_window.saturating_add(STREAM_INCREMENT);
    }

    /// End a stream whose circuit is gone, unless it has already ended.
    pub fn end_with_circuit(&mut self) {
        if !matches!(self.stage, StreamStage::Ended(_)) {
            self.stage = StreamStage::Ended(REASON_DESTROY);
        }
    }
}
