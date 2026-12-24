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

//! The buttons and lids found, and the lid state the kernel was last told.

use alloc::vec::Vec;
use nonos_aml::namespace::Id;

#[derive(Default)]
pub struct Buttons {
    pub power: Vec<Id>,
    pub sleep: Vec<Id>,
    pub lids: Vec<Id>,
    /// What the kernel was last told: open when any lid is.
    pub lid_open: Option<bool>,
    pub presses: crate::power::off::Presses,
    /// When _LID is next read without a Notify.
    pub next_lid_ms: u64,
    /// `lid_rule::UNREAD` was said, and no lid has been read since.
    pub lid_unread_said: bool,
}
