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

//! The apps the desktop launches, dock apps first, and how many have a
//! dock tile.

use super::kinds::{LauncherApp, LauncherIcon};
use super::make::{launchpad, opened_with, tile};

pub const LAUNCHER_APPS: [LauncherApp; 18] = [
    tile(LauncherIcon::Terminal, b"Terminal", b"app.terminal"),
    tile(LauncherIcon::FileManager, b"Files", b"app.file_manager"),
    tile(LauncherIcon::TextEditor, b"Editor", b"app.text_editor"),
    tile(LauncherIcon::Settings, b"Settings", b"app.settings"),
    tile(LauncherIcon::ProcessManager, b"Processes", b"app.process_manager"),
    tile(LauncherIcon::About, b"Proofs", b"app.about"),
    tile(LauncherIcon::Store, b"Marketplace", b"app.store"),
    tile(LauncherIcon::Calculator, b"Calculator", b"app.calculator"),
    tile(LauncherIcon::Wallet, b"Wallet", b"app.nonos_wallet"),
    tile(LauncherIcon::Browser, b"Browser", b"app.browser"),
    /* Not a capsule: the Linux personality runs qwenchat in a window of its
     * own (apps_off::qwen). */
    tile(LauncherIcon::Qwen, b"Qwen", b"tool.qwen"),
    tile(LauncherIcon::AudioPlayer, b"Music", b"app.audio_player"),
    tile(LauncherIcon::VideoPlayer, b"Video", b"app.video_player"),
    tile(LauncherIcon::Simplex, b"SimpleX", b"app.simplex"),
    tile(LauncherIcon::Install, b"Install", b"app.install"),
    /* The agents' work drawn as a city, replayable from its log. */
    tile(LauncherIcon::City, b"City", b"app.city"),
    /* Opened with a picture (a desktop icon, Files, Open With); no tile. */
    opened_with(LauncherIcon::ImageViewer, b"Image Viewer", b"app.image_viewer"),
    /* The clock window, in the images that carry it (make full); a tile in
     * the Launchpad, so the dock keeps the apps of every image. */
    launchpad(LauncherIcon::Clock, b"Clock", b"app.clock"),
];

/// How many apps have a tile on the dock. The apps of the dock lead the table, so
/// the position of a dock tile is the index of its app.
#[cfg(feature = "desktop-dock")]
pub const DOCK_APPS: usize = {
    let mut n = 0;
    while n < LAUNCHER_APPS.len() && LAUNCHER_APPS[n].dock {
        n += 1;
    }
    n
};
