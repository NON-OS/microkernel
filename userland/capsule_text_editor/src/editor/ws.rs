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
//! The window's own handlers on `Editor`, past the document: closing a tab
//! and the window, routing each event to the screen on show, the info and
//! menu panels, the menu bar, opening a file, the paint of the screens, and
//! the pointer and the wheel.

#[path = "ws_close.rs"]
mod close;
#[path = "ws_event.rs"]
mod event;
#[path = "ws_info.rs"]
mod info;
#[path = "ws_menu.rs"]
mod menu;
#[path = "ws_menu_ptr.rs"]
mod menu_ptr;
#[path = "ws_menubar.rs"]
mod menubar;
#[path = "ws_open.rs"]
mod open;
#[path = "ws_paint.rs"]
mod paint;
#[path = "ws_pointer.rs"]
mod pointer;
#[path = "ws_wheel.rs"]
mod wheel;
