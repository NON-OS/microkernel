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

//! The four fixed themes. Each is a choice the user made by name, so its colours
//! are its own and do not move with the OS theme.

use super::fields::Theme;

#[path = "named_dark.rs"]
mod dark;
#[path = "named_light.rs"]
mod light;
use dark::{DOCS, DRACULA, NORD};
use light::LIGHT;

/// The fixed themes' names, in `THEMES` order.
pub const NAMES: [&str; 4] = ["NONOS Docs", "Light", "Dracula", "Nord"];

/// The fixed themes, in the order the theme button and Ctrl+K T reach them after
/// System. NONOS Docs is cyan on deep navy, matching the shell's own identity.
pub const THEMES: [Theme; 4] = [DOCS, LIGHT, DRACULA, NORD];
