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

//! System control port B bits used by the PIT: timer 2 gate, speaker
//! enable and timer 2 output.

pub(super) const TIMER2_GATE: u8 = 0x01;
pub(super) const SPEAKER_ENABLE: u8 = 0x02;
pub(super) const TIMER2_OUTPUT: u8 = 0x20;
