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

//! The audit lines of op 14 that restore nothing, and of an enrol asked
//! before it (restore.rs).

use core::sync::atomic::AtomicBool;

use super::early_rule::record_once;
use super::release::ReleaseError;
use crate::security::{log_security_event, AuditSeverity};

/// Set once the early refusal below was recorded this boot.
static EARLY_NOTED: AtomicBool = AtomicBool::new(false);

/// ASK_ENROL was refused for want of op 14: one record a boot.
pub fn refused_early() {
    record_once(&EARLY_NOTED, |line| {
        let line = alloc::string::String::from(line);
        log_security_event("dev_roots.release", AuditSeverity::Warning, line, None, None, None);
    });
}

pub(super) fn restored_none(why: &str) -> usize {
    let line = alloc::format!("kept release roots: none restored, {why}");
    log_security_event("dev_roots.release", AuditSeverity::Info, line, None, None, None);
    0
}

pub(super) fn refused(why: &str) -> Result<usize, ReleaseError> {
    let line = alloc::format!("kept release roots refused, none loaded: {why}");
    log_security_event("dev_roots.release", AuditSeverity::Warning, line, None, None, None);
    Err(ReleaseError::Refused)
}

/// A list was handed in and no TPM answered for its key: nothing is
/// restored and no list is sealed this boot, so the file stays as it is.
pub(super) fn unchecked() -> usize {
    let line = alloc::string::String::from(UNCHECKED);
    log_security_event("dev_roots.release", AuditSeverity::Warning, line, None, None, None);
    0
}

const UNCHECKED: &str = "kept release roots: none restored, no TPM answered for the seal key, \
so the saved list could not be checked; it is left as it is and no list is sealed this boot";

/// The TPM is there but the seal key could not be derived: nothing is
/// restored, enrolment stays shut and no list is sealed this boot, so the
/// kept list on the disk is neither lost nor written over.
pub(super) fn key_failed(why: &str) -> Result<usize, ReleaseError> {
    let line = alloc::format!(
        "kept release roots: the seal key could not be derived ({why}); none restored, \
enrolment shut and the kept list left as it is this boot"
    );
    log_security_event("dev_roots.release", AuditSeverity::Error, line, None, None, None);
    Err(ReleaseError::KeyFailed)
}
