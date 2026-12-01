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

//! The prefs codec mounted by path inside a `term` tree that mirrors the shipping one.

#[path = "../../../capsule_terminal/src/term"]
pub mod term {
    pub mod dimensions {
        pub const MIN_FONT_SCALE: u32 = 1;
        pub const MAX_FONT_SCALE: u32 = 6;
    }

    pub mod theme {
        pub mod choice {
            pub const SYSTEM: u16 = 0;
            pub const COUNT: u16 = 5;
        }
    }

    pub mod prefs {
        pub mod types;

        pub mod project;

        pub mod projects;

        pub mod rail_flags;

        pub mod codec;
    }
}
