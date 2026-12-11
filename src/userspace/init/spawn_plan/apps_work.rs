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

//! Boot spawns for the browser, NONOS wallet, terminal, file manager, audio
//! player and Linux personality apps, each through `boot::capsule` when its
//! feature is on.

pub(super) fn spawn() {
    spawn_browser();
    spawn_wallet_nonos();
    spawn_terminal();
    spawn_file_manager();
    spawn_audio_player();
    spawn_linux();
}

#[cfg(feature = "nonos-capsule-browser")]
fn spawn_browser() {
    use crate::userspace::capsule_browser as b;
    super::boot::capsule("APP-BROWSER", "app_browser", b::spawn_browser_capsule, b::shared_state);
}
#[cfg(not(feature = "nonos-capsule-browser"))]
fn spawn_browser() {}

#[cfg(feature = "nonos-capsule-wallet-nonos")]
fn spawn_wallet_nonos() {
    use crate::userspace::capsule_wallet_nonos as c;
    super::boot::capsule(
        "APP-NONOS-WALLET",
        "app_nonos_wallet",
        c::spawn_wallet_nonos_capsule,
        c::shared_state,
    );
}
#[cfg(not(feature = "nonos-capsule-wallet-nonos"))]
fn spawn_wallet_nonos() {}

#[cfg(feature = "nonos-capsule-terminal")]
fn spawn_terminal() {
    use crate::userspace::capsule_terminal as c;
    super::boot::capsule(
        "APP-TERMINAL",
        "app_terminal",
        c::spawn_terminal_capsule,
        c::shared_state,
    );
}
#[cfg(not(feature = "nonos-capsule-terminal"))]
fn spawn_terminal() {}

#[cfg(feature = "nonos-capsule-file-manager")]
fn spawn_file_manager() {
    use crate::userspace::capsule_file_manager as c;
    super::boot::capsule(
        "APP-FILE-MANAGER",
        "app_file_manager",
        c::spawn_file_manager_capsule,
        c::shared_state,
    );
}
#[cfg(not(feature = "nonos-capsule-file-manager"))]
fn spawn_file_manager() {}

#[cfg(feature = "nonos-capsule-audio-player")]
fn spawn_audio_player() {
    use crate::userspace::capsule_audio_player as c;
    super::boot::capsule(
        "APP-AUDIO-PLAYER",
        "app_audio_player",
        c::spawn_audio_player_capsule,
        c::shared_state,
    );
}
#[cfg(not(feature = "nonos-capsule-audio-player"))]
fn spawn_audio_player() {}

/*
 * The Linux personality. Spawned at boot while it hosts one embedded
 * guest and proves the mechanism; once it takes its guest from the
 * filesystem it moves to the on-demand path the other apps use.
 */
#[cfg(feature = "nonos-capsule-linux")]
fn spawn_linux() {
    use crate::userspace::capsule_linux as c;
    super::boot::capsule("APP-LINUX", "app_linux", c::spawn_linux_capsule, c::shared_state);
}

#[cfg(not(feature = "nonos-capsule-linux"))]
fn spawn_linux() {}
