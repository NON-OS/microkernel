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

//! The rows each menu-bar title drops down. A row left out with no dock (the
//! Launchpad's and the dock's) takes its action with it, moving no other.

use super::action::{MenuAction as A, Row};

// Power Off is last in the first menu, which is there whatever has focus.
#[cfg(feature = "desktop-dock")]
pub(super) const APP_ITEMS: &[Row] = &[
    ("Focus Window", A::FocusWindow),
    ("Show all apps", A::ShowLaunchpad),
    ABOUT,
    INPUT,
    POWER_OFF,
];
#[cfg(not(feature = "desktop-dock"))]
pub(super) const APP_ITEMS: &[Row] = &[("Focus Window", A::FocusWindow), ABOUT, INPUT, POWER_OFF];
#[cfg(feature = "desktop-dock")]
pub(super) const DESKTOP_ITEMS: &[Row] = &[
    ("Refresh Desktop", A::RefreshDesktop),
    ("Show all apps", A::ShowLaunchpad),
    ABOUT,
    INPUT,
    POWER_OFF,
];
#[cfg(not(feature = "desktop-dock"))]
pub(super) const DESKTOP_ITEMS: &[Row] =
    &[("Refresh Desktop", A::RefreshDesktop), ABOUT, INPUT, POWER_OFF];
const ABOUT: Row = ("About this system", A::About);
const INPUT: Row = ("Switch monitor input", A::DisplayInput);
const POWER_OFF: Row = ("Power Off", A::PowerOff);
pub(super) const FILE_ITEMS: &[Row] =
    &[("New Folder", A::NewFolder), ("New File", A::NewFile), ("Open Files", A::OpenFiles)];
#[cfg(feature = "desktop-dock")]
pub(super) const VIEW_ITEMS: &[Row] = &[
    ("Show Launchpad", A::ShowLaunchpad),
    ("Show Dock", A::ShowDock),
    ("Refresh Desktop", A::RefreshDesktop),
];
#[cfg(not(feature = "desktop-dock"))]
pub(super) const VIEW_ITEMS: &[Row] = &[("Refresh Desktop", A::RefreshDesktop)];
pub(super) const GO_ITEMS: &[Row] =
    &[("Terminal", A::Terminal), ("Browser", A::Browser), ("Settings", A::Settings)];
pub(super) const HELP_ITEMS: &[Row] = &[ABOUT, ("Processes", A::Processes)];
