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

//! What the Terminal says once the market has listed a publish or an
//! import: kept for the next boot, or, when the market could not write it
//! to the disk (EIO), listed for this boot only, so the developer knows to
//! hand it over again after a restart.
//!
//! No crate paths here, so the host proofs mount this file as it is.

use alloc::format;
use alloc::string::String;

/// The market's EIO: listed, but its write did not reach the disk.
pub const HELD_THIS_BOOT: i32 = -5;

/// `listed`, the line for a listing the market took, as said when it was
/// `kept` on the disk or not.
pub fn said(listed: &str, kept: bool) -> String {
    match kept {
        true => String::from(listed),
        false => format!(
            "{listed}; it could not be kept on the disk, so it is listed for this boot only"
        ),
    }
}
