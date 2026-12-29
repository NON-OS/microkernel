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

//! Boot log display state: the on-screen enable flag and the current and
//! minimum log rows.

use core::sync::atomic::{AtomicBool, AtomicU32};

pub(super) static DISPLAY_ENABLED: AtomicBool = AtomicBool::new(false);
/// Set once the log has the panel: enabled and the kernel framebuffer mapped.
pub(super) static HAS_SCREEN: AtomicBool = AtomicBool::new(false);
/// Set once userspace has drawn its first frame over the log.
pub(super) static YIELDED: AtomicBool = AtomicBool::new(false);
pub(super) static LOG_Y: AtomicU32 = AtomicU32::new(160);
pub(super) static MIN_LOG_Y: AtomicU32 = AtomicU32::new(160);
/// The row pitch of the lines another console drew under the band, 0 for
/// none: a scroll moves by whole rows of both.
pub(super) static BAND_PITCH: AtomicU32 = AtomicU32::new(0);
