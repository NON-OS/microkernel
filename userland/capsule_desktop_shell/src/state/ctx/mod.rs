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

//! The groups of the shell's context (`state/context.rs`).

pub mod consent_guard;
pub mod desk_ui;
pub mod flip;
pub mod launch_list;
#[cfg(feature = "desktop-dock")]
pub mod launchpad_ui;
pub mod links;
pub mod logo_kept;
pub mod pending;
pub mod pointer_shape;
pub mod ports;
pub mod readings;
pub mod store_apps;
pub mod switch;
pub mod toast_view;
