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

//! The clock page of the kernel as the policy bump sees it: one test page, moved
//! by the `bump_appearance` of the layout.

use core::sync::atomic::AtomicU64;

use crate::clock_layout::{bump_appearance as bump_words, WORDS};

/// The page the bump of the kernel lands on here.
pub(crate) static PAGE: [AtomicU64; WORDS] = [const { AtomicU64::new(0) }; WORDS];

pub(crate) fn bump_appearance() {
    bump_words(&PAGE);
}
