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

//! HDA wire opcodes: healthcheck, controller info, codec mask, stream
//! layout and codec list.

pub(in super::super) const OP_HEALTHCHECK: u16 = 1;
pub(in super::super) const OP_CONTROLLER_INFO: u16 = 2;
pub(in super::super) const OP_CODEC_MASK: u16 = 3;
pub(in super::super) const OP_STREAM_LAYOUT: u16 = 4;
pub(in super::super) const OP_CODEC_LIST: u16 = 5;
