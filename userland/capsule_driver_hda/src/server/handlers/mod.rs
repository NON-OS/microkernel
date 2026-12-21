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

//! One handler for each NHDA operation, and the stream restart they
//! share.

pub mod codec_list;
pub mod codec_mask;
pub mod controller_info;
pub mod health;
pub mod output_status;
pub mod play_tone;
mod restart;
pub mod stream;
pub mod stream_layout;
pub mod write_pcm;
