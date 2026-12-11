// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The display stack of the loader, as the menu and the refusal card reach it.
//! Every module but `gop` is a file of the loader itself.

#[path = "../../../nonos-bootloader/src/display/fx/mod.rs"]
pub mod fx;

#[path = "../../../nonos-bootloader/src/display/ink/mod.rs"]
pub mod ink;

#[path = "../../../nonos-bootloader/src/display/text.rs"]
pub mod text;

#[path = "../../../nonos-bootloader/src/display/version.rs"]
pub mod version;

#[path = "../../../nonos-bootloader/src/display/constants/stages.rs"]
pub mod constants;

#[path = "../../../nonos-bootloader/src/display/look.rs"]
pub mod look;

#[path = "gop.rs"]
pub mod gop;

#[path = "display_boot.rs"]
pub mod boot;
