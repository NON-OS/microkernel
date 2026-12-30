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

pub mod attention;
pub mod bond_notice;
pub mod brightness_key;
pub mod consent;
pub mod delete_prompt;
pub mod dialog_key;
pub mod escape_chord;
pub mod focus_child;
pub mod frame_trace;
pub mod hand_over;
pub mod health;
pub mod input_menu;
pub mod input_menu_geometry;
pub mod installed_launch;
pub mod installed_launch_poll;
pub mod instances;
pub mod keys_given_up;
pub mod launch_by_name;
mod launch_children;
mod launch_find;
mod launch_say;
mod launch_wake;
pub mod launcher_focus;
mod launcher_launch;
pub mod launcher_request;
pub mod launchpad;
pub mod launchpad_gate;
pub mod launchpad_key;
mod launchpad_launch;
pub mod lid;
pub mod linux_window;
pub mod live_prompt;
pub mod lock_prompt;
pub(crate) mod market_call;
pub(crate) mod menu_key;
pub mod menubar_action;
pub mod menubar_click;
pub mod menubar_key;
pub mod notify;
mod notify_from;
pub mod open_with;
pub mod pkg_consent;
pub mod pkg_install;
pub mod power_off;
pub mod prompt_click;
pub mod relay_table;
pub mod review_ask;
pub mod run_linux;
#[cfg(feature = "scene-direct")]
pub mod scene;
pub mod settings_relay;
pub mod snap_key;
pub mod spotlight_open;
pub mod spotlight_toggle;
pub mod switch_key;
pub mod system_keys;
pub mod take_open_arg;
pub mod tray_register;
pub mod tray_remove;
pub mod tray_update;
pub mod trust_key;
mod u32_at;

pub(crate) use u32_at::u32_at;
