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

extern crate alloc;

use crate::log::logger::{log_error, log_info};
use alloc::format;
use uefi::cstr16;
use uefi::prelude::*;

use super::pk_rule::{present, PkRead};

pub fn check_secure_boot(st: &mut SystemTable<Boot>) -> bool {
    let rt = st.runtime_services();
    let mut buf = [0u8; 1];
    match rt.get_variable(
        cstr16!("SecureBoot"),
        &uefi::table::runtime::VariableVendor::GLOBAL_VARIABLE,
        &mut buf,
    ) {
        Ok(_) => {
            let on = buf[0] == 1;
            log_info("security", if on { "SecureBoot ENABLED" } else { "SecureBoot DISABLED" });
            on
        }
        Err(e) => {
            log_error("security", &format!("Cannot read SecureBoot: {:?}", e.status()));
            false
        }
    }
}

/// Whether a Platform Key is present (pk_rule.rs). It is not verified:
/// the firmware enforces it, and this only says one is enrolled.
pub fn check_platform_key(st: &mut SystemTable<Boot>) -> bool {
    let rt = st.runtime_services();
    let mut buf = [0u8; 2048];
    let on = match rt.get_variable(
        cstr16!("PK"),
        &uefi::table::runtime::VariableVendor::GLOBAL_VARIABLE,
        &mut buf,
    ) {
        Ok((data, _)) => present(PkRead::Read(data)),
        Err(e) if e.status() == Status::BUFFER_TOO_SMALL => present(PkRead::TooLarge),
        Err(e) => {
            log_error("security", &format!("Platform Key missing: {:?}", e.status()));
            present(PkRead::Missing)
        }
    };
    if on {
        log_info("security", "Platform Key present");
    }
    on
}
