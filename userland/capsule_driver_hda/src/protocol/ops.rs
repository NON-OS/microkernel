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

//! The NHDA protocol's operations.

pub const OP_HEALTHCHECK: u16 = 1;
pub const OP_CONTROLLER_INFO: u16 = 2;
pub const OP_CODEC_MASK: u16 = 3;
pub const OP_STREAM_LAYOUT: u16 = 4;
pub const OP_CODEC_LIST: u16 = 5;
pub const OP_PLAY_TONE: u16 = 6;
pub const OP_WRITE_PCM: u16 = 7;
pub const OP_STREAM_START: u16 = 8;
pub const OP_STREAM_STOP: u16 = 9;
/// What the machine's audio is: playing, or why not (`OutputStatus`).
pub const OP_OUTPUT_STATUS: u16 = 10;
