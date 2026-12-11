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

//! net.dns op codes: health check, resolve A, resolve AAAA, flush, set upstream.

pub const OP_HEALTHCHECK: u16 = 1;
pub const OP_RESOLVE_A: u16 = 2;
pub const OP_RESOLVE_AAAA: u16 = 3;
pub const OP_FLUSH_CACHE: u16 = 4;
pub const OP_SET_UPSTREAM: u16 = 5;
