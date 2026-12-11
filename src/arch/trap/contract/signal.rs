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

//! `fault_to_signal`: the signal number for each `FaultKind` (SIGSEGV,
//! SIGILL, SIGBUS or SIGFPE).

use super::class::FaultKind;
use crate::process::signal::{SIGBUS, SIGFPE, SIGILL, SIGSEGV};

pub(super) fn fault_to_signal(kind: FaultKind) -> u8 {
    match kind {
        FaultKind::Page => SIGSEGV,
        FaultKind::Protection => SIGSEGV,
        FaultKind::InvalidOpcode => SIGILL,
        FaultKind::Alignment => SIGBUS,
        FaultKind::Arithmetic => SIGFPE,
        FaultKind::Other => SIGSEGV,
    }
}
