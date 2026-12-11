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

//! The serve loop answer to a call, and its ending of futex waits whose
//! timeout has passed, mounted as they ship over the family double.

#[path = "../../../capsule_linux/src/linux/serve/answer.rs"]
mod answer;
#[path = "host_family.rs"]
mod deliver;
#[path = "../../../capsule_linux/src/linux/serve/family_futex.rs"]
mod family_futex;

pub use answer::Answer;
pub use deliver::Family;
/* family_futex.rs names the family where serve/ keeps it. */
use deliver as family;
