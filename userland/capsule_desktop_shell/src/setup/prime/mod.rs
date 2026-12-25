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

pub(crate) mod bands;
#[cfg(feature = "desktop-dock")]
mod keep_band;
#[cfg(feature = "desktop-dock")]
mod open_chrome_windows;
pub(crate) mod overlay;
pub(crate) mod patient;
mod peers;
pub(crate) mod register;
mod run;
pub mod wallpaper_policy;

pub use run::{run, subscribe_input, subscribe_wm};
