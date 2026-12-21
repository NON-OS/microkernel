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
//! The ink of the duration beside a command block.
//! The palette's fixed actions, in the order it lists them: what the
//! window's own controls do, each one reachable from the keyboard here.

use super::entry::Action;

/// Each action's label, its hint and what accepting the row does.
pub const ACTIONS: [(&str, &str, Action); 6] = [
    ("New Session", "another tab", Action::NewSession),
    ("Add Project", "keep this directory", Action::AddProject),
    ("Toggle Monitor", "the telemetry rail", Action::ToggleMonitor),
    ("Change Theme", "try each on the window", Action::ChangeTheme),
    ("Change Street Look", "glacier or the street's own colours", Action::WorldLook),
    ("Split Side by Side", "Ctrl+Shift+D", Action::Split),
];
