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

//! The audio server plays what it is sent through the sound card: it is held
//! to the capsules that call it, Music, Settings and the shell, in each of
//! their windows, and no other capsule reaches it by name or by pid.

use super::common::{holding, owner, IPC};
use super::held::{callers_of, endpoint_admits, inbox_admits};

const CLIENTS: [&str; 7] = [
    "app.audio_player",
    "app.audio_player.1",
    "app.audio_player.2",
    "app.settings",
    "app.settings.1",
    "app.settings.2",
    "desktop_shell",
];

#[test]
fn the_audio_server_is_held_to_its_clients() {
    assert_eq!(callers_of("audio.server"), Some(&CLIENTS[..]));
    for c in CLIENTS {
        let one = move |n: &str| n == c;
        assert!(endpoint_admits("audio.server", None, one), "{c}");
    }
}

#[test]
fn no_other_capsule_reaches_the_audio_server() {
    let others = owner(&["app.terminal", "app.browser", "net.core", "compositor", "app.hello"]);
    assert!(!endpoint_admits("audio.server", None, &others));
    let served = [("audio.server", IPC, None)];
    assert!(!inbox_admits(served, holding(u64::MAX), &others), "by pid");
}
