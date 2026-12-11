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

pub use from_wm::*;
pub use pointer_path::*;
pub use shell_actions::*;
pub use shell_desk::*;
pub use shell_dock::*;
pub use shell_frames::*;

#[cfg(test)]
mod tests;
// The launch list a Terminal was last answered, and its generation.
#[path = "../../capsule_desktop_shell/src/state/ctx/launch_list.rs"]
pub mod shell_launch_list;

// Who may ask the shell for its launch list or a launch.
#[path = "../../capsule_desktop_shell/src/server/handlers/launch_by_name/may_ask.rs"]
pub mod shell_launch_sender;

#[cfg(test)]
mod launch_by_name_pins;
#[cfg(test)]
mod launch_by_name_tests;
#[cfg(test)]
mod launch_sender_tests;

// The launch requests a Terminal makes of the shell, and who may make them.
pub mod shell_launch;

// Who the shell believes a key event or a window notice from: only the
// process the registry names for the input router or the window manager.
#[path = "../../capsule_desktop_shell/src/server/peer_rule.rs"]
pub mod shell_peer_rule;

#[cfg(test)]
mod peer_rule_tests;

// The window switcher order and run, and where its strip sits.
#[path = "../../capsule_desktop_shell/src/state/ctx/switch/mod.rs"]
pub mod shell_switch;
#[path = "../../capsule_desktop_shell/src/render/switch/geometry.rs"]
pub mod switch_geometry;

// The colours of the shell, worked out from the roles of the theme, under the module
// names its palette files give each other.
#[path = "."]
pub mod shell_palette {
    #[path = "../../capsule_desktop_shell/src/render/palette/alpha.rs"]
    mod alpha;
    #[path = "../../capsule_desktop_shell/src/render/palette/from_roles.rs"]
    pub mod from_roles;
    #[path = "../../capsule_desktop_shell/src/render/palette/glass.rs"]
    mod glass;
    #[path = "../../capsule_desktop_shell/src/render/palette/table.rs"]
    pub mod table;
}

#[cfg(test)]
mod launchpad_palette_tests;
#[cfg(test)]
mod palette_contrast;
#[cfg(test)]
mod shell_palette_tests;

// The layers of the shell seen as the toolkit `Surface`, which the shared
// widgets draw on.
#[path = "../../capsule_desktop_shell/src/render/layer.rs"]
pub mod shell_layer;
// A shared `Menu` lit by the shell `Pointer`, as both shell menus draw it.
#[path = "../../capsule_desktop_shell/src/render/menu_view.rs"]
pub mod shell_menu_view;
// The rows of the right-click menu, whose Delete is the danger row.
#[path = "../../capsule_desktop_shell/src/render/desktop_menu/rows.rs"]
pub mod shell_menu_rows;
// The shell prompt buttons, and a shared `Dialog` lit by the shell
// `Pointer`, as the prompts draw it.
#[path = "../../capsule_desktop_shell/src/render/prompt_buttons.rs"]
pub mod shell_prompt_buttons;
#[path = "../../capsule_desktop_shell/src/render/prompt_view.rs"]
pub mod shell_prompt_view;
// The shell toasts as a stack of shared `Toast`s.
#[path = "../../capsule_desktop_shell/src/render/toast_view.rs"]
pub mod shell_toast_view;
// The tiles of the dock as shared `IconButton`s, and the Launchpad page tabs as
// shared `Tabs`, both lit by the shell `Pointer`.
#[path = "../../capsule_desktop_shell/src/render/dock_view.rs"]
pub mod shell_dock_view;
#[path = "../../capsule_desktop_shell/src/render/page_tabs.rs"]
pub mod shell_page_tabs;

// The install prompt capability names, and the whole body it asks the
// shared `Dialog` for. A bit with no name is spelt by `push_i32`, which the
// shell keeps beside its install handler and is spelt the same way here.
#[path = "."]
pub mod shell_pkg_prompt {
    #[cfg(test)]
    #[path = "../../capsule_desktop_shell/src/render/cap_names.rs"]
    pub mod cap_names;
    #[cfg(test)]
    #[path = "../../capsule_desktop_shell/src/render/cap_table.rs"]
    pub mod cap_table;
    #[path = "../../capsule_desktop_shell/src/render/whole_prompt.rs"]
    pub mod whole_prompt;
    #[cfg(test)]
    #[path = "shell_pkg_prompt_tests.rs"]
    pub(crate) mod tests;
}

pub mod server {
    pub mod handlers {
        pub mod pkg_install {
            pub fn push_i32(out: &mut Vec<u8>, v: i32) {
                out.extend_from_slice(v.to_string().as_bytes());
            }
        }
    }
}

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
