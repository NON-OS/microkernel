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

//! The wiped power-off asked of capsule_power's `power` service, op 3: for
//! the installer window, which runs full screen with no desktop to ask (the
//! service admits it for this and nothing more).

/// Magic 0x504F_5752, version 1, op 3 (shutdown), no payload.
const REQUEST: [u8; 20] = [b'R', b'W', b'O', b'P', 1, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// Ask for the wiped power-off. One that runs never returns; anything that
/// comes back is a refusal or a failed call, as `power_restart` says.
pub fn power_off() -> i64 {
    super::restart::power_op(&REQUEST)
}
