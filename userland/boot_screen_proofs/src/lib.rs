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

//! The loader screens drawn on the host through the loader paint
//! code. The display stack (fx, ink, text, version), the boot menu and the
//! refusal card are the real sources, mounted by #[path] at the module paths
//! their files name (crate::display, crate::bootmenu, crate::security, ...).
//! Only the framebuffer is local: `screen` points the GOP state at a host
//! buffer, so every pixel the loader writes lands in a picture a test reads.

extern crate alloc;

pub mod arch;
pub mod bootmenu;
pub mod display;
pub mod handoff;
pub mod kernel_verify;
pub mod loader;
pub mod menu;
pub mod screen;
pub mod security;
pub mod setup;
