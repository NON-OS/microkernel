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

//! What the log says when the driver lets a device go, in plain words.

/// Taken out of its port while nothing played.
pub const UNPLUGGED: &[u8] = b"the audio device was unplugged; its port is free for the next one";
/// Taken out while it played: what it had not played yet is dropped.
pub const UNPLUGGED_PLAYING: &[u8] =
    b"the audio device was unplugged while it played; the sound it had not played yet is dropped";
/// Isoch batches failing while it played, and the port still holds it.
pub const STOPPED: &[u8] =
    b"the audio device stopped answering while it played; it is let go and its port is free";

/// The line for a device found gone from its port.
pub fn unplugged(playing: bool) -> &'static [u8] {
    if playing {
        UNPLUGGED_PLAYING
    } else {
        UNPLUGGED
    }
}
