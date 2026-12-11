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

//! Bring-up: find out what this part is exposed to, turn on what it offers,
//! and log both.

use core::sync::atomic::Ordering;

use super::detect::detect_vulnerabilities;
use super::enable::enable_mitigations;
use super::report;
use super::state::INITIALIZED;

pub fn init() -> Result<(), &'static str> {
    if INITIALIZED.swap(true, Ordering::SeqCst) {
        return Ok(());
    }

    crate::log::info!("[SECURITY] Initializing side-channel mitigations...");

    report::vulnerabilities(detect_vulnerabilities());
    report::mitigations(enable_mitigations());
    Ok(())
}
