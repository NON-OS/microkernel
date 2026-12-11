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

//! The Intel TCO watchdog I/O ports: `TCO_RLD`, `TCO1_CNT`, `TCO1_STS`
//! and `TCO2_STS`.

pub const TCO_RLD: u16 = 0x460;
pub const TCO1_CNT: u16 = 0x468;
pub const TCO1_STS: u16 = 0x464;
pub const TCO2_STS: u16 = 0x466;
