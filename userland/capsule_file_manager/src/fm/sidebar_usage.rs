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

extern crate alloc;

use alloc::string::{String, ToString};

use super::human_size::human_size;
use super::state::State;

/// How full the store is: the share of its byte budget in use, when the vfs
/// sends the budget, else of the file-slot count, the one ceiling an older
/// vfs reports.
pub fn fill_pct(state: &State) -> u32 {
    if let Some((budget, free)) = state.space.filter(|&(budget, _)| budget > 0) {
        return (budget.saturating_sub(free.min(budget)) as u128 * 100 / budget as u128) as u32;
    }
    match state.usage {
        Some((files, _, max)) if max > 0 => (files.min(max) as u64 * 100 / max as u64) as u32,
        _ => 0,
    }
}

/// The line under the bar: the slot count the bar actually measures, with the
/// bytes in use stated separately because they are scaled against nothing.
/// With the budget known, the free space comes first, plainly: "1.2G free of
/// 4.0G", or "Full: no space left of 4.0G" when none is.
pub fn occupancy(state: &State) -> String {
    if let (Some((budget, free)), Some((files, _, _))) = (state.space, state.usage) {
        if budget > 0 {
            return match free {
                0 => alloc::format!("Full: no space left of {}", human_size(budget)),
                _ => alloc::format!(
                    "{} free of {} · {files} files",
                    human_size(free),
                    human_size(budget)
                ),
            };
        }
    }
    match state.usage {
        Some((files, bytes, max)) if max > 0 => {
            alloc::format!("{files} of {max} files · {} used", human_size(bytes))
        }
        Some((files, bytes, _)) => {
            alloc::format!("{files} files · {} used", human_size(bytes))
        }
        None => "usage unavailable".to_string(),
    }
}
