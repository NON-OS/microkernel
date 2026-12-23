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

//! `Default` for the window, its search and its Wi-Fi parts, as this
//! crate mounts them, each the type's own `new()`. In the capsule these are
//! private types of a binary; mounted in a library they are public, where a
//! `new()` with no `Default` beside it is a lint. Implemented here, not in
//! the capsule, so no shipped binary changes for a host crate.

use crate::settings::state::search::Search;
use crate::settings::state::wifi::diag::WifiDiag;
use crate::settings::state::wifi::extra::WifiExtra;
use crate::settings::state::wifi::pass::WifiPass;
use crate::settings::Settings;

macro_rules! default_is_new {
    ($($t:ty),*) => {$(
        impl Default for $t {
            fn default() -> Self {
                Self::new()
            }
        }
    )*};
}

default_is_new!(Settings, Search, WifiDiag, WifiExtra, WifiPass);
