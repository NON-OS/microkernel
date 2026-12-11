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

//! The rates the sending clocks run at, as chosen by the admin.

use core::sync::atomic::Ordering;

use super::shared::{CLOCKS, PROFILE};
use crate::mixnet::cover_clock::{code_of, profile_of, Profile, LOW_RATE};

pub(super) fn profile() -> Profile {
    profile_of(PROFILE.load(Ordering::Relaxed)).unwrap_or(LOW_RATE)
}

/// Choose the clock rates (0 those of low, 1 Nym). The clocks start again on it.
pub fn set_profile(code: u8) -> bool {
    if profile_of(code).is_none() {
        return false;
    }
    PROFILE.store(code, Ordering::Relaxed);
    *CLOCKS.lock() = None;
    true
}

pub fn profile_code() -> u8 {
    code_of(profile())
}
