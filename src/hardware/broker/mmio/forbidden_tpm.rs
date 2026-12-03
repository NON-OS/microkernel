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

//! The TPM's register window, and a CRB part's control area and buffers
//! wherever the firmware put them, for forbidden_ranges.rs. The kernel alone
//! sends the TPM commands (security::tpm): a capsule with those pages could
//! send its own, past every authorisation the kernel keeps, and race the
//! kernel's own commands through the same locality (NKA-2026-006).

extern crate alloc;

use alloc::vec::Vec;

pub(super) fn push(out: &mut Vec<(u64, u64)>) {
    if let Some((base, len)) = crate::arch::tpm_window() {
        out.push((base, base.saturating_add(len)));
    }
    out.extend_from_slice(crate::security::tpm::crb::reach());
}
