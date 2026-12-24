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

//! The layers of the shell seen as the `Surface` of the toolkit, and the
//! shared menus, dialogs, toasts, dock tiles and page tabs it draws on them.

#[path = "../../capsule_desktop_shell/src/render/dock_view.rs"]
pub mod shell_dock_view;
#[path = "../../capsule_desktop_shell/src/render/layer.rs"]
pub mod shell_layer;
#[path = "../../capsule_desktop_shell/src/render/desktop_menu/rows.rs"]
pub mod shell_menu_rows;
#[path = "../../capsule_desktop_shell/src/render/menu_view.rs"]
pub mod shell_menu_view;
#[path = "../../capsule_desktop_shell/src/render/page_tabs.rs"]
pub mod shell_page_tabs;
#[path = "../../capsule_desktop_shell/src/render/prompt_buttons.rs"]
pub mod shell_prompt_buttons;
#[path = "../../capsule_desktop_shell/src/render/prompt_view.rs"]
pub mod shell_prompt_view;
#[path = "../../capsule_desktop_shell/src/render/tip_view.rs"]
pub mod shell_tip_view;
#[path = "../../capsule_desktop_shell/src/render/toast_view.rs"]
pub mod shell_toast_view;
