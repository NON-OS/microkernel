// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Said on the console when the kept disk stops answering and when it
//! answers again (gone_rule.rs). Words only: every result is handed back
//! as it came.

use core::sync::atomic::{AtomicBool, Ordering};

use super::gone_rule::{line, Outcome};
use super::BlockDeviceError;

/// Whether the kept disk last answered a request as no disk.
static GONE: AtomicBool = AtomicBool::new(false);

/// `r`, the result of a request to the kept disk, unchanged; the line its
/// outcome calls for is said first.
pub(super) fn note<T>(r: Result<T, BlockDeviceError>) -> Result<T, BlockDeviceError> {
    let outcome = match &r {
        Ok(_) => Outcome::Answered,
        Err(BlockDeviceError::Dead) => Outcome::NoDisk,
        Err(_) => Outcome::Other,
    };
    let was = GONE.load(Ordering::Relaxed);
    if let (now, Some(text)) = line(was, outcome) {
        // Two requests ending at once say the change only once.
        if GONE.compare_exchange(was, now, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
            crate::sys::serial::println(text.as_bytes());
        }
    }
    r
}

/// Whether the kept disk last answered a request as no disk.
pub fn gone() -> bool {
    GONE.load(Ordering::Relaxed)
}
