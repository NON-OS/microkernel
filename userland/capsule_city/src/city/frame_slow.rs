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
//! The slowest paint of each window of 60, by stage, for the release gate:
//! said beside [CITY-FRAMES] as [CITY-SLOW], so a frame far past the median
//! names where it went. Stages: the city and its look drawn
//! (`AFTER_LOOK`), the art direction graded over it (`AFTER_GRADE`), and
//! the rest (the display over it), with what the heap mapped during that
//! frame. Compiles to nothing without `city-frametime`.

/// The marks a paint sets as it passes each stage.
pub const AFTER_LOOK: usize = 0;
pub const AFTER_GRADE: usize = 1;

#[cfg(feature = "city-frametime")]
mod on {
    use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

    static MARKS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
    /// The ms of the slowest frame, its look, grade and rest ms, and its growth.
    static SLOW: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];
    static MAPPED: AtomicU64 = AtomicU64::new(0);

    pub fn mark(stage: usize) {
        MARKS[stage].store(nonos_libc::mk_uptime_ms() as u64, Relaxed);
    }

    /// A paint from `start` to `end` (uptime ms) ended.
    pub fn frame(start: u64, end: u64) {
        let mapped = nonos_libc::heap_stats().mapped as u64;
        let grew = mapped.saturating_sub(MAPPED.swap(mapped, Relaxed));
        let took = end.saturating_sub(start);
        if took < SLOW[0].load(Relaxed) {
            return;
        }
        let (look, grade) = (MARKS[0].load(Relaxed), MARKS[1].load(Relaxed));
        let split = [
            took,
            look.saturating_sub(start),
            grade.saturating_sub(look),
            end.saturating_sub(grade),
        ];
        for (s, v) in SLOW.iter().zip(split.into_iter().chain([grew >> 10])) {
            s.store(v, Relaxed);
        }
    }

    /// The window slowest frame as a line, and the window begun again.
    pub fn said((w, h): (u32, u32)) -> alloc::string::String {
        let [ms, look, grade, rest, grew] = SLOW.each_ref().map(|s| s.swap(0, Relaxed));
        alloc::format!(
            "[CITY-SLOW] slowest of the last 60: ms={ms} look_ms={look} grade_ms={grade} rest_ms={rest} heap_mapped_kb={grew} at {w}x{h}\n"
        )
    }
}

#[cfg(not(feature = "city-frametime"))]
mod on {
    pub fn mark(_stage: usize) {}
}

pub use on::*;
