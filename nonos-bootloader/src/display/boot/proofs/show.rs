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

//! Every STARK proof and boot measurement this loader handles, written to
//! the boot log once the kernel is verified and the evidence for the kernel
//! check of the loader is gathered; then the verdict on the screen.

use super::boot_log::log_row;
use super::input::Proofs;
use super::rows::rows;
use crate::display::log_panel::log_security;

/// Log every line and take the verdict. Nothing here waits.
pub fn show_proofs(p: &Proofs<'_>) {
    log_security(b"PROOFS");
    for row in &rows(p) {
        log_row(row);
    }
    crate::display::boot::ledger::settle();
}
