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

//! `MkBatteryStatus` returns the battery charge as a percentage 0..=100,
//! or a negative errno saying why there is no number:
//!
//! - `ERRNO_NODEV`: the firmware declares no battery (no PNP0C0A device in
//!   the ACPI namespace). A desktop; the shell says "No battery".
//! - `ERRNO_NOTSUP`: a battery is declared, or the kernel cannot tell, but
//!   its charge cannot be read. The shell says "Battery status unavailable".
//!
//! A charge comes from evaluating the battery's `_BST` and `_BIX`/`_BIF`
//! methods, which read the embedded controller through an EmbeddedControl
//! OperationRegion. The kernel runs no AML; capsule_acpi does, and reports
//! what it read through MkAcpiPower. On an Apple machine the kernel reads the
//! SMC itself (arch/aarch64/apple/smc_service.rs) and keeps the same report,
//! with 0xFF for a charge not known. While that report is fresh it is the
//! answer; without one the kernel falls back to its own scan of the tables,
//! which can say a battery is absent but never what it holds. No number is
//! ever invented: a plausible fixed one is the one answer that cannot be
//! checked and cannot be corrected.
//!
//! `form` 0 asks for that percentage. `form` 1 asks for the fresh report's
//! whole word instead (`power_report`: charge, present, charging,
//! discharging, AC), so the bar can say "Charging"; without a fresh report
//! it answers as form 0 does. Any other form is EINVAL.

use super::errnos::{ERRNO_INVAL, ERRNO_NODEV, ERRNO_NOTSUP};

/// MkBatteryStatus's forms.
pub const FORM_PERCENT: u64 = 0;
pub const FORM_STATE: u64 = 1;

crate::arch::battery_only! {
    mod report;
}
crate::arch::battery_only! {
    else
    #[path = "battery/report_absent.rs"]
    mod report;
}

pub fn sys_battery_status(form: u64) -> i64 {
    let fresh = match form {
        FORM_PERCENT => report::answer(),
        FORM_STATE => report::state(),
        _ => return ERRNO_INVAL,
    };
    if let Some(answer) = fresh {
        return answer;
    }
    if crate::arch::acpi_tables_declare_battery() == Some(false) {
        return ERRNO_NODEV;
    }
    ERRNO_NOTSUP
}
