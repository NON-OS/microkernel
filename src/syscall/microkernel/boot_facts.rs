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
//! prefix. Selectors 1 and 2 serve the kernel's and the loader's proof
//! trailers, whole, so the Proofs window can verify this boot's proofs
//! itself (security/boot/slots/served.rs); a third argument of zero, as
//! every caller of the record passes, is the record.

use crate::security::attest_doc::reason;
use crate::security::attest_registry::registry_complete;
use crate::security::boot::facts_record::{encode, FACTS_LEN};
use crate::security::boot::slots::served::{serve, Refused, Served, FACTS};
use crate::security::boot::slots::trailer;
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_NOENT, ERRNO_RANGE};

pub(in crate::syscall::microkernel) fn sys_boot_facts(
    out_ptr: u64,
    out_len: u64,
    selector: u64,
) -> i64 {
    if selector != FACTS {
        return boot_trailer(out_ptr, out_len, selector);
    }
    if out_len != FACTS_LEN as u64 {
        return ERRNO_INVAL;
    }
    let rollback = crate::boot::handoff::api::rollback_facts();
    let record = encode(rollback, registry_complete(), reason::last());
    if crate::usercopy::write_user_bytes(out_ptr, &record).is_err() {
        return ERRNO_FAULT;
    }
    FACTS_LEN as i64
}

fn boot_trailer(out_ptr: u64, out_len: u64, selector: u64) -> i64 {
    match serve(selector, out_len, trailer) {
        Ok(Served::Size(n)) => n as i64,
        Ok(Served::Copy(bytes)) => match crate::usercopy::write_user_bytes(out_ptr, bytes) {
            Ok(()) => bytes.len() as i64,
            Err(_) => ERRNO_FAULT,
        },
        Err(Refused::Selector) => ERRNO_INVAL,
        Err(Refused::Short) => ERRNO_RANGE,
        Err(Refused::Missing) => ERRNO_NOENT,
    }
}
