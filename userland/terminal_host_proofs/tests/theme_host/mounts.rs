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

//! The theme types and profiles, and the paint helpers that read them,
//! mounted by path.

#[path = "../../../capsule_terminal/src/term"]
pub mod term {
    pub mod theme {
        pub mod types;

        pub mod profiles;
    }
}

#[path = "../../../capsule_terminal/src/paint/shade.rs"]
pub mod shade;

#[path = "../../../capsule_terminal/src/paint/meta_ink.rs"]
pub mod meta_ink;
