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

//! The pure call rules of the capsule, mounted at the crate paths they name in
//! the capsule (`crate::linux::abi::errno`, `crate::linux::guest`), so each
//! compiles here exactly as it ships and finds what it uses where it looks.

pub mod abi;
pub mod boxed;
pub mod call;
pub mod console;
#[path = "../../../capsule_linux/src/linux/env.rs"]
pub mod env;

/// What env.rs asks of gtk_prep: the real shipped-cache lines, and a host
/// with no store, which carries none.
pub mod gtk_prep {
    pub use crate::gtk_shipped as shipped;

    pub fn carried() -> shipped::Shipped {
        shipped::Shipped::default()
    }
}
pub mod file;
pub mod guest;
#[path = "../../../capsule_linux/src/linux/heap_choice.rs"]
pub mod heap_choice;
pub mod keep;
pub mod net;
pub mod pty;
#[path = "../../../capsule_linux/src/linux/run_room.rs"]
pub mod run_room;
/* What the serve loop does with the answer of a call (serve/answer.rs). */
pub mod serve;
pub mod unix;
#[path = "../../../capsule_linux/src/linux/whole.rs"]
pub mod whole;
