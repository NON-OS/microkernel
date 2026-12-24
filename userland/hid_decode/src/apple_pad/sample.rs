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

//! What a gesture engine reads from one report. The fields and their
//! meaning are those of `TouchSample` in capsule_driver_i2c_hid
//! (src/hid/report_desc/decode/types.rs), which its gesture engine takes;
//! a library cannot name a type of a capsule, so it is written here too.

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Sample {
    pub x: u32,
    pub y: u32,
    pub x_max: i32,
    pub y_max: i32,
    /// A contact is down, and x and y are where.
    pub tip: bool,
    /// Fingers down, palms left out unless there is nothing else.
    pub contacts: u32,
    pub contact_id: Option<u32>,
    pub button: bool,
    /// The contact is a finger, not a palm.
    pub confidence: bool,
}
