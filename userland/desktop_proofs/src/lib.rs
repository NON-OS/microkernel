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

//! Host proofs for the pointer path of the desktop, end to end. A press on a window
//! travels: the input router hit-tests it through the window manager, focuses
//! the window there, arms its press grab and delivers the press in window
//! coordinates; the window manager raises the window and tells the compositor,
//! which restacks its layer; the window app_skeleton routes the press to its
//! frame, which starts a drag; every motion after that comes back through the
//! press grab, the app moves its layer and its window. Each step is the real
//! source, included under the `crate::` paths its files name each other by.

extern crate alloc;

#[cfg(test)]
mod app_calls;
mod from_wm;
mod pointer_path;
pub mod runner;
mod shell_actions;
mod shell_desk;
mod shell_dock;
mod shell_frames;
#[cfg(test)]
mod vfs_client;

// Whether a fresh desktop listing differs from the one shown.
#[cfg(test)]
#[path = "../../capsule_desktop_shell/src/server/desktop/same.rs"]
mod desktop_same;
#[cfg(test)]
mod desktop_same_tests;

// Whether a Launchpad entry answers a search, by its label or another name.
#[cfg(test)]
#[path = "../../capsule_desktop_shell/src/render/launchpad/find.rs"]
mod launchpad_find;
#[cfg(test)]
mod launchpad_find_tests;

pub use from_wm::*;
pub use pointer_path::*;
pub use shell_actions::*;
pub use shell_desk::*;
pub use shell_dock::*;
pub use shell_frames::*;

#[cfg(test)]
mod tests;
// The launch requests a Terminal makes of the shell, and who may make them.
pub mod shell_launch;

// Who the shell believes a key event or a window notice from: only the
// process the registry names for the input router or the window manager.
#[path = "../../capsule_desktop_shell/src/server/peer_rule.rs"]
pub mod shell_peer_rule;

#[cfg(test)]
mod peer_rule_tests;

// When the shell subscribes to the window manager again: one that init
// started again knows no subscriber.
#[path = "../../capsule_desktop_shell/src/server/wm_follow_rule.rs"]
pub mod shell_wm_follow_rule;

#[cfg(test)]
mod wm_follow_rule_tests;

// When the shell makes its input subscription and overlays again: with an
// input router or compositor that init started again.
pub mod shell_peer_follow;

#[cfg(test)]
mod peer_follow_tests;

// The capsule market, asked afresh on each call to it.
#[cfg(test)]
mod market_afresh_tests;

// The window switcher order and run, and where its strip sits.
#[path = "../../capsule_desktop_shell/src/state/ctx/switch/mod.rs"]
pub mod shell_switch;
#[path = "../../capsule_desktop_shell/src/render/switch/geometry.rs"]
pub mod switch_geometry;

// The serial line the shell says when a window closes.
#[cfg(test)]
mod close_line_tests;
#[path = "../../capsule_desktop_shell/src/server/close_line.rs"]
pub mod shell_close_line;
#[path = "../../capsule_desktop_shell/src/server/window_line.rs"]
pub mod shell_window_line;
#[cfg(test)]
mod window_line_tests;

// The colours of the shell, from the roles of the theme.
pub mod shell_palette;

#[cfg(test)]
mod launchpad_palette_tests;
#[cfg(test)]
mod palette_contrast;
#[cfg(test)]
mod shell_palette_tests;

// The shared widgets as the shell draws them, and its install prompt.
mod shell_views;
pub use shell_views::{
    shell_dock_view, shell_layer, shell_menu_rows, shell_menu_view, shell_page_tabs,
    shell_prompt_buttons, shell_prompt_view, shell_tip_view, shell_toast_view,
};
pub mod shell_pkg_prompt;
pub use shell_pkg_prompt::server;

#[cfg(test)]
mod shell_cut_tests;
#[cfg(all(test, feature = "desktop-dock"))]
mod shell_dock_tests;
#[cfg(test)]
mod shell_label_tests;
#[cfg(test)]
mod shell_layer_tests;
#[cfg(test)]
mod shell_menu_rows_tests;
#[cfg(test)]
mod shell_menu_tests;
#[cfg(test)]
mod shell_page_tabs_tests;
#[cfg(test)]
mod shell_prompt_paint;
#[cfg(test)]
mod shell_prompt_tests;
#[cfg(test)]
mod shell_toast_tests;
