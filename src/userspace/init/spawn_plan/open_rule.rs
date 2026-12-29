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
//! Which boot apps wait to be opened. A desktop app started at boot only to
//! be ready sits idle until its first open (app_skeleton runner/idle.rs),
//! yet holds its stack, program and heap from the start. On a machine with
//! about a GiB, the apps started together left the wallpaper, the login and
//! Settings no heap. Below ROOM_BYTES free, an app of ON_OPEN starts when
//! the desktop shell first opens it: the shell asks for a window
//! (MkSpawnInstance), and init starts the app held back under its own
//! name. Pure: kernel_proofs mounts it.

/// Free memory at the boot spawn below which ON_OPEN apps wait to be opened.
pub(super) const ROOM_BYTES: u64 = 2048 << 20;

/// Boot name of each app that may wait, and the service the shell opens it
/// by. Every one opens through the instance queue (instance_spawn/named.rs);
/// an app reached only by its boot process, or one that holds keys, is not
/// here.
pub(super) const ON_OPEN: [(&str, &str); 11] = [
    ("app_about", "app.about"),
    ("app_calculator", "app.calculator"),
    ("app_clock", "app.clock"),
    ("app_browser", "app.browser"),
    ("app_terminal", "app.terminal"),
    ("app_file_manager", "app.file_manager"),
    ("app_audio_player", "app.audio_player"),
    ("video_player", "app.video_player"),
    ("app_text_editor", "app.text_editor"),
    ("app_settings", "app.settings"),
    ("app_process_manager", "app.process_manager"),
];

/// Whether the boot app `name` waits to be opened with `free_bytes` free.
pub(super) fn waits_to_open(name: &str, free_bytes: u64) -> bool {
    free_bytes < ROOM_BYTES && ON_OPEN.iter().any(|(n, _)| *n == name)
}

/// The boot name of the app the shell opens as `service`.
pub(super) fn boot_name(service: &str) -> Option<&'static str> {
    ON_OPEN.iter().find(|(_, s)| *s == service).map(|(n, _)| *n)
}
