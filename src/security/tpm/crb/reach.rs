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

//! The physical spans the kernel's CRB part answers on (reach_rule.rs),
//! found once, for the MMIO broker and the ACPI region rule to keep from
//! every capsule beside the register window.

extern crate alloc;

use alloc::vec::Vec;
use spin::Once;

use super::area;
use crate::security::tpm::transport::acpi::{control_area, start_method};
use crate::security::tpm::transport::tpm2_start::{START_CRB, START_CRB_ACPI};

static REACH: Once<Vec<(u64, u64)>> = Once::new();

/// Empty unless the TPM2 table names a CRB part this kernel drives (start
/// methods 7 and 8) and a control area. The registers are only read; the
/// part publishes the same buffers for its life.
pub fn reach() -> &'static [(u64, u64)] {
    REACH.call_once(|| {
        let crb = matches!(start_method(), Some(START_CRB | START_CRB_ACPI));
        match control_area().filter(|_| crb) {
            Some(at) => super::reach_rule::reach(at, |reg| area::read(reg).ok()),
            None => Vec::new(),
        }
    })
}
