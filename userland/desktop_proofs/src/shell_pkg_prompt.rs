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

//! The capability names of the install prompt, and the whole body it asks
//! the shared `Dialog` for. A bit with no name is spelt by `push_i32`, which
//! the shell keeps beside its install handler and is spelt the same way here.

#[cfg(test)]
#[path = "../../capsule_desktop_shell/src/render/cap_names.rs"]
pub mod cap_names;
#[cfg(test)]
#[path = "../../capsule_desktop_shell/src/render/cap_table.rs"]
pub mod cap_table;
#[cfg(test)]
#[path = "shell_pkg_prompt_tests.rs"]
pub(crate) mod tests;
#[path = "../../capsule_desktop_shell/src/render/whole_prompt.rs"]
pub mod whole_prompt;

pub mod server {
    pub mod handlers {
        pub mod pkg_install {
            pub fn push_i32(out: &mut Vec<u8>, v: i32) {
                out.extend_from_slice(v.to_string().as_bytes());
            }
        }
    }
}
