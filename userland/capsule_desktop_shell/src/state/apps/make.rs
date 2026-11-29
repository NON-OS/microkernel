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

//! The two kinds of entry the app table holds: an app with a dock tile, and
//! one opened with a file handed to it. With no dock neither has a tile.

use super::kinds::{LauncherApp, LauncherIcon};

/// An app with a dock tile.
pub(super) const fn tile(
    icon: LauncherIcon,
    label: &'static [u8],
    service: &'static [u8],
) -> LauncherApp {
    LauncherApp {
        icon,
        label,
        service,
        #[cfg(feature = "desktop-dock")]
        dock: true,
    }
}

/// An app opened with a file handed to it, listed in the Launchpad only.
pub(super) const fn opened_with(
    icon: LauncherIcon,
    label: &'static [u8],
    service: &'static [u8],
) -> LauncherApp {
    LauncherApp {
        icon,
        label,
        service,
        #[cfg(feature = "desktop-dock")]
        dock: false,
    }
}
