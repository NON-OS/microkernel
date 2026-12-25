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

//! The shared short-flag parser, mounted by path.

#[path = "../../../nonos_shell/src/flags"]
pub mod flags {
    pub mod cluster;
    pub mod err;
    pub mod num;
    pub mod parse;
    pub mod spec;
}

/// How the flag errors show a name, from the library itself.
pub use nonos_shell::edit;
