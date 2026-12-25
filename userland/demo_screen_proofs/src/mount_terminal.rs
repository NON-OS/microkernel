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

// The terminal's modules, included at the crate root by lib.rs.

#[allow(clippy::all)]
#[path = "../../capsule_terminal/src/command/mod.rs"]
mod command;
#[path = "../../capsule_terminal/src/event/mod.rs"]
mod event;
#[path = "../../capsule_terminal/src/git/mod.rs"]
mod git;
#[path = "../../capsule_terminal/src/jobs/mod.rs"]
mod jobs;
#[path = "../../capsule_terminal/src/layout/mod.rs"]
pub mod layout;
#[path = "../../capsule_terminal/src/mixnet/mod.rs"]
mod mixnet;
#[path = "../../capsule_terminal/src/paint/mod.rs"]
mod paint;
#[path = "../../capsule_terminal/src/palette/mod.rs"]
mod palette;
#[path = "../../capsule_terminal/src/rail/mod.rs"]
mod rail;
#[path = "../../capsule_terminal/src/term/mod.rs"]
pub mod term;
#[path = "../../capsule_terminal/src/world/mod.rs"]
mod world;

/// Where the tab strip starts: after the WORLD/CONSOLE switch.
pub use paint::tab_bar::mode_switch::switch_w as terminal_switch_w;
// The cells the Terminal's body holds at a size and zoom, as it sizes its
// screen before painting: what help is held to fit.
pub use paint::grid_size as terminal_grid_size;
