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

//! Operation and status numbers.

pub const OP_PLAY_TONE: u16 = 1;
pub const OP_PLAY_PCM: u16 = 2;
pub const OP_STOP: u16 = 3;
pub const OP_STREAM_OPEN: u16 = 4;
pub const OP_FEED_PCM: u16 = 5;
pub const OP_PAUSE: u16 = 6;
pub const OP_CLOSE: u16 = 7;
pub const OP_RESUME: u16 = 8;

pub const E_OK: i32 = 0;
pub const E_INVAL: i32 = -22;
pub const E_AGAIN: i32 = -11;
/// A stream open with every stream the server holds taken, or the caller's
/// share of them: a reason of its own, not a malformed request.
pub const E_BUSY: i32 = -16;
/// What a player says when its open was refused with E_BUSY.
pub const STREAMS_TAKEN: &str = "every audio stream is in use: close another player and try again";
