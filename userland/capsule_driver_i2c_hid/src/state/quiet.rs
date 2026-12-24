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

//! When a touchpad's click is let go for silence. A pad reports its
//! contacts at its report rate for as long as a finger touches, a still one
//! included, so a click held with no touch report for SILENT_MS is a lift
//! report lost; it would otherwise stay pressed until the next touch.
//! Pure, so the host proofs and the fuzz target hold it.

/// How long a held click may go with no touch report.
pub const SILENT_MS: u64 = 300;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct PadQuiet {
    /// A touch report came since the last tick; none has since `from`.
    heard: bool,
    from: u64,
}

impl PadQuiet {
    /// A touch report was read, a repeat of the last one included.
    pub fn heard(&mut self) {
        self.heard = true;
    }

    /// One serving pass at `now_ms`, the gesture's click `held` or not:
    /// whether to let the click go now.
    pub fn due(&mut self, now_ms: u64, held: bool) -> bool {
        if !held {
            self.heard = false;
            self.from = now_ms;
            return false;
        }
        if core::mem::take(&mut self.heard) {
            self.from = now_ms;
            return false;
        }
        now_ms.saturating_sub(self.from) >= SILENT_MS
    }
}
