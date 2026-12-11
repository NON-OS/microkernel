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

use super::budget_size::limit;
use super::types::{Store, MAX_FILES};

/// The steps a caller other than the hidden trees' own sees their share
/// rounded up to: never less than they hold, so free space reads low, never
/// high, and their size is told to that step only.
pub const HIDDEN_FILES_STEP: u64 = 256;
pub const HIDDEN_BYTES_STEP: u64 = 16 << 20;
/// The step other files are counted to when a request is held to the
/// budget (NKA-2026-076), rounded down: a refusal moves in this step only.
pub const FULL_STEP: usize = HIDDEN_BYTES_STEP as usize;

/// `others` bytes as the budget counts them, rounded down to FULL_STEP.
pub(super) fn counted(others: usize) -> usize {
    others - others % FULL_STEP
}

impl Store {
    // Store occupancy: current entry count, total bytes held, and the entry
    // ceiling, exactly, as the hidden trees' own caller and capacity need it.
    // It walks every node, the guarded and owned trees included, as capacity
    // must; `usage_seen` is what any other caller is told.
    pub fn usage(&self) -> (u32, u64, u32) {
        let bytes = self.files.iter().map(|f| f.data.len() as u64).sum();
        (self.files.len() as u32, bytes, MAX_FILES as u32)
    }

    // Occupancy as a caller outside the hidden trees sees it: the visible
    // part exactly, and the hidden trees' files and bytes each rounded up to
    // its step. Usage less the visible totals of "/" then says how large the
    // The trees of Linux personality are only to 256 names and 16 MiB, never to
    // the name or byte, and never what they hold. The count stays within the
    // ceiling, and never below the true total.
    pub fn usage_seen(&self) -> (u32, u64, u32) {
        let hidden = |f: &&super::types::File| crate::store::owned::hidden(&f.name);
        let (mut files, mut bytes, mut h_files, mut h_bytes) = (0u64, 0u64, 0u64, 0u64);
        for f in &self.files {
            let len = f.data.len() as u64;
            if hidden(&f) {
                (h_files, h_bytes) = (h_files + 1, h_bytes + len);
            } else {
                (files, bytes) = (files + 1, bytes + len);
            }
        }
        let up = |n: u64, step: u64| n.div_ceil(step).saturating_mul(step);
        let max = MAX_FILES as u64;
        let seen = (files + up(h_files, HIDDEN_FILES_STEP)).min(max).max(files + h_files);
        (seen as u32, bytes.saturating_add(up(h_bytes, HIDDEN_BYTES_STEP)), MAX_FILES as u32)
    }

    // The clients' byte budget and how much of it is free, which statvfs
    // reports: exactly to the hidden trees' own caller, and to anyone else
    // with the free part rounded down to HIDDEN_BYTES_STEP, so it reads low,
    // never high, and tells what the hidden trees hold only to that step,
    // as usage_seen does.
    pub fn space(&self, exact: bool) -> (u64, u64) {
        let budget = limit() as u64;
        let free = budget.saturating_sub(self.held_except(None) as u64);
        (budget, if exact { free } else { free - free % HIDDEN_BYTES_STEP })
    }
}
