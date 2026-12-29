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

// The real allocator every capsule linking `nonos_userland_libc` frees
// through. `nonos_alloc` carries a copy of the same wrapper for the capsules
// that link it instead; the test here covers this one, and the two are kept
// identical deliberately.
#[cfg(test)]
#[path = "../../../../userland/libc/src/heap/zero_on_free.rs"]
pub mod zero_on_free;
// the copy of nonos_alloc, so the wipe both give is proved the same.
#[cfg(test)]
#[path = "../../../../userland/nonos_alloc/src/zero_on_free.rs"]
pub mod zero_on_free_alloc;
// The sizes the wrapper keeps freed small blocks of.
#[cfg(test)]
#[path = "../../../../userland/libc/src/heap/classes.rs"]
pub mod classes;
#[cfg(test)]
mod classes_tests;
#[cfg(test)]
#[path = "../../../../userland/libc/src/heap/size_class.rs"]
pub mod size_class;
// The counters the wrapper bumps on each alloc and free.
#[cfg(test)]
#[path = "../../../../userland/libc/src/heap/stats.rs"]
pub mod stats;
#[cfg(test)]
mod stats_tests;
// The regions the wrapper allocates from, and their growth on exhaustion over
// the host memory crate::mem hands out.
#[cfg(test)]
#[path = "../../../../userland/libc/src/heap/error.rs"]
pub mod error;
#[cfg(test)]
#[path = "../../../../userland/libc/src/heap/failed.rs"]
pub mod failed;
#[cfg(test)]
#[path = "../../../../userland/libc/src/heap/growth.rs"]
pub mod growth;
#[cfg(test)]
mod growth_double_tests;
#[cfg(test)]
#[path = "../../../../userland/libc/src/heap/growth_map.rs"]
pub mod growth_map;
#[cfg(test)]
mod growth_race_tests;
#[cfg(test)]
mod growth_refused_tests;
#[cfg(test)]
mod growth_step_tests;
#[cfg(test)]
pub(crate) mod growth_tests;
#[cfg(test)]
mod growth_words_tests;
#[cfg(test)]
mod short_start_tests;
// Whole free pages given back after a peak, and taken back before growth.
#[cfg(test)]
#[path = "../../../../userland/libc/src/heap/park.rs"]
pub mod park;
#[cfg(test)]
mod park_short_tests;
#[cfg(test)]
mod park_tests;
#[cfg(test)]
#[path = "../../../../userland/libc/src/heap/regions.rs"]
pub mod regions;
#[cfg(test)]
mod regions_race_tests;
#[cfg(test)]
mod replay_tests;
#[cfg(test)]
#[path = "../../../../userland/libc/src/heap/span.rs"]
pub mod span;
// A heap's first map, halved on each refusal down to its least.
#[cfg(test)]
#[path = "../../../../userland/libc/src/heap/start.rs"]
pub mod start;
#[cfg(test)]
mod start_tests;
