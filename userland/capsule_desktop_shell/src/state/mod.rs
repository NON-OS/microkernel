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

pub mod apps;
pub mod attention;
pub mod brightness;
pub mod canvas_follow;
pub mod chrome;
pub mod context;
pub mod ctx;
pub mod delete_prompt;
pub mod dialog_keys;
pub mod disk_word;
pub mod display_keep;
pub mod display_safe;
pub mod display_start;
pub mod display_told;
pub mod grab_rule;
pub mod indicators;
pub mod input_menu;
pub mod input_menu_rule;
pub mod input_names;
pub mod input_offers;
pub mod input_source_rule;
pub mod instance;
pub mod launch;
#[cfg(feature = "desktop-dock")]
pub mod launchpad_pick;
#[cfg(feature = "desktop-dock")]
pub mod launchpad_wheel;
pub mod lid;
pub mod live_prompt;
pub mod lock;
pub mod login_terminal;
pub mod main_display;
pub mod menubar;
pub mod notify;
pub mod open_arg;
pub mod paste_line;
pub mod person_input;
pub mod pkg_prompt;
pub mod power_off;
pub mod quiet_gap;
mod request_id;
pub mod review_ask;
pub mod review_words;
pub mod roots;
pub mod router_notice;
pub mod says;
pub mod scale;
#[cfg(feature = "scene-direct")]
pub mod scene;
pub mod setup_said;
pub mod snap_frame;
pub mod store_word;
pub mod system_key;
pub mod taskbar;
pub mod toast;
pub mod toasts;
pub mod tool_apps;
pub mod tools_here;
pub mod tray;
pub mod trust_ask;
pub mod trust_words;
pub mod trusted;
pub mod trusted_rule;
pub mod volume;
pub mod wm_notice;

pub use apps::LAUNCHER_APPS;
pub use chrome::TOAST_WINDOW_ID;
pub use context::Context;
pub use menubar::{new_menubar_state, MenubarState};
pub use notify::NotifyLevel;
pub use pkg_prompt::PkgInstallPrompt;
pub use taskbar::{
    app_of_window, expect_run_window, expect_window, focus_moved, forget_dead_windows, go_step,
    new_taskbar_state, raise_tracked, reach_by, run_named, run_window_app, take_forgotten,
    track_window_closed, track_window_opened, windows_overdue, GoStep, Reach, TaskbarState, Uptime,
    TASKBAR_NO_ACTIVE,
};
pub use toasts::ToastQueue;
pub use tool_apps::TOOL_APPS;
pub use tray::{TrayEntry, TrayTable};
