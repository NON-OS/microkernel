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

//! `run_periodic_checks`: runs a rootkit scan, lists trusted hashes, and
//! logs a completion event to the security monitor.

use crate::security::{crypto, monitoring};

pub fn run_periodic_checks() {
    let _ = monitoring::rootkit::scan_system();
    // Leak-detection scans `crate::network` flows; legacy.
    let _ = crypto::trusted_hashes::list_trusted_hashes();
    monitoring::monitor::log_event(
        monitoring::monitor::SecurityEventType::IntegrityBreach,
        1,
        "Periodic security check completed".into(),
        None,
        None,
        None,
    );
}
