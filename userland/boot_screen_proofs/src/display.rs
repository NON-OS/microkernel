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

//! The display code of the loader: the drawing, the scenes and the checks as
//! they are, over a framebuffer and a console of the host.

#[path = "display_boot.rs"]
pub mod boot;
#[path = "../../../nonos-bootloader/src/display/constants/stages.rs"]
pub mod constants;
#[allow(dead_code)]
#[path = "gop.rs"]
pub mod gop;
#[path = "../../../nonos-bootloader/src/display/look.rs"]
pub mod look;
#[path = "../../../nonos-bootloader/src/display/scenes.rs"]
pub mod scenes;
#[path = "term.rs"]
pub mod term;
#[path = "../../../nonos-bootloader/src/display/text.rs"]
pub mod text;
#[path = "../../../nonos-bootloader/src/display/tui/mod.rs"]
pub mod tui;
#[path = "../../../nonos-bootloader/src/display/version.rs"]
pub mod version;
