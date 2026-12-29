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

//! The desktop shell tray, scale, Launchpad and dialog rules, at the
//! `crate::` paths its files use.

// The tray table of the desktop shell, under the `crate::protocol` path its files
// name the label size by, and the proof of its `Default` (tray_default.rs).
#[path = "../../../capsule_desktop_shell/src/protocol/limits.rs"]
pub mod protocol;

#[path = "../../../capsule_desktop_shell/src/state/tray/mod.rs"]
pub mod tray;
mod tray_default;

// The desktop shell scale: the brand rule by the canvas, and its type and
// geometry sizes taken through it.
#[path = "../../../capsule_desktop_shell/src/state/scale.rs"]
pub mod shell_scale;

#[path = "../../../capsule_desktop_shell/src/render/ui_font/mod.rs"]
pub mod ui_font;

/// Which key types into the Launchpad search, and where an arrow selects.
#[path = "../../../capsule_desktop_shell/src/state/launchpad_pick.rs"]
pub mod launchpad_pick;

/// One scene request of a composed shot, parsed and bounded, and who may send
/// it.
#[path = "../../../capsule_desktop_shell/src/state/scene/mod.rs"]
pub mod shell_scene;

/// The frame that passes Super and an arrow on to the focused window.
#[path = "../../../capsule_desktop_shell/src/state/snap_frame.rs"]
pub mod shell_snap_frame;

/// How the wheel turns the pages of the Launchpad.
#[path = "../../../capsule_desktop_shell/src/state/launchpad_wheel.rs"]
pub mod launchpad_wheel;

// When the desktop offers the installer: once, on a live session only.
#[path = "../../../capsule_desktop_shell/src/state/live_prompt.rs"]
pub mod live_prompt;

// The Terminal opened once at login when there is no dock.
#[path = "../../../capsule_desktop_shell/src/state/login_terminal.rs"]
pub mod login_terminal;

// What the shell holds of the grabs of the router while a menu, a dialog, the
// Launchpad, a drag or a rename is up.
#[path = "../../../capsule_desktop_shell/src/state/grab_rule.rs"]
pub mod grab_rule;

// The keys a desktop dialog answers, and which button has the keyboard.
#[path = "../../../capsule_desktop_shell/src/state/dialog_keys.rs"]
pub mod dialog_keys;
