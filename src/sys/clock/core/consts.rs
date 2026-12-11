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

//! Wall clock globals: the TSC frequency, the Unix time and TSC count at
//! boot, and the NTP offset in milliseconds.

use core::sync::atomic::{AtomicI64, AtomicU64};

pub static TSC_HZ: AtomicU64 = AtomicU64::new(0);
pub static BOOT_UNIX_MS: AtomicU64 = AtomicU64::new(0);
pub static BOOT_TSC: AtomicU64 = AtomicU64::new(0);
pub static NTP_OFFSET_MS: AtomicI64 = AtomicI64::new(0);
