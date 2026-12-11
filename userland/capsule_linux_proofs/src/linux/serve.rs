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

//! The answer of the serve loop to a call, its ending of futex waits whose
//! timeout has passed, and the calls it refuses on purpose, mounted as
//! they ship over the family double.

#[path = "../../../capsule_linux/src/linux/serve/answer.rs"]
mod answer;
#[path = "host_family.rs"]
mod deliver;
#[path = "../../../capsule_linux/src/linux/serve/family_futex.rs"]
mod family_futex;

/* Where a pid crosses between a guest and the kernel, and the numbering
 * of the family: one static, so one test alone may use it. */
#[path = "../../../capsule_linux/src/linux/serve/pid_map.rs"]
pub mod pid_map;
#[path = "../../../capsule_linux/src/linux/serve/pid_ns.rs"]
pub mod pid_ns;
#[path = "../../../capsule_linux/src/linux/serve/pid_space.rs"]
mod pid_space;

/* The calls refused on purpose, each table as it ships. */
#[path = "../../../capsule_linux/src/linux/serve/refused_absent.rs"]
mod refused_absent;
#[path = "../../../capsule_linux/src/linux/serve/refused_gone.rs"]
mod refused_gone;
#[path = "../../../capsule_linux/src/linux/serve/refused_own.rs"]
pub mod refused_own;

pub use answer::Answer;
pub use deliver::Family;
/* family_futex.rs names the family where serve/ keeps it. */
use deliver as family;
