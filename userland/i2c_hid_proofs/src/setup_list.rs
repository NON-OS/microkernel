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

//! Setup's layout list as setup moves it by key, with the key codes every
//! app reads, so a key the driver posts is seen to move the list.

#[path = "../../app_skeleton/src/input/keys.rs"]
pub mod keys;
pub use keys::{KEY_DOWN, KEY_END, KEY_HOME, KEY_UP};
#[path = "../../capsule_setup_wizard/src/server/list_nav.rs"]
pub mod list_nav;
