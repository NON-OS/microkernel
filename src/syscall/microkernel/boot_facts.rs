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

//! `MkBootFacts`: the facts record (security/boot/facts_record.rs) to a
//! holder of AttestRead. The buffer must be exactly the record's length, so
//! a caller built against another layout is told so rather than given a
//! prefix.

use crate::security::attest_doc::reason;
use crate::security::attest_registry::registry_complete;
use crate::security::boot::facts_record::{encode, FACTS_LEN};
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL};

pub(in crate::syscall::microkernel) fn sys_boot_facts(out_ptr: u64, out_len: u64) -> i64 {
    if out_len != FACTS_LEN as u64 {
        return ERRNO_INVAL;
    }
    let rollback = crate::boot::handoff::api::rollback_facts().and_then(Result::ok);
    let record = encode(rollback, registry_complete(), reason::last());
    if crate::usercopy::write_user_bytes(out_ptr, &record).is_err() {
        return ERRNO_FAULT;
    }
    FACTS_LEN as i64
}
