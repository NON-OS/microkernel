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

//! The parent a load is attributed to, under the start rule
//! (security::local_build::start_rule). `on_behalf_of` in the request is
//! honored only when the calling process holds `Capability::SpawnBroker`
//! (the installer, and no ordinary capsule) and serves a call of that live
//! pid now; both checks live in `AttestedParent::attest`, the sole
//! constructor of the attested parent. Before the hold, a caller that fails
//! either check gets the caller as parent, as if the field were zero, since
//! a forged, stale or dead field must fail closed, not surface a capability
//! probe; the bound then refuses a broker with no parent. The rule is asked
//! of the attested pid, else of the process of the caller.
//!
//! After the copies the parent is attested again. An answer other than the
//! first, such as a parent that ended or whose call was answered meanwhile,
//! is a hard EPERM; the rule is then asked again of the parent passed.

use crate::kernel_core::process_spawn::capsule_spawn::AttestedParent;
use crate::security::local_build::start_check::check;
use crate::security::local_build::start_rule::Form;
use crate::syscall::microkernel::errnos::ERRNO_PERM;

/// The parent named by `raw`, attested and admitted, before any hold.
pub(super) fn before_copies(raw: u32) -> Result<Option<AttestedParent>, i64> {
    let parent = AttestedParent::attest(raw);
    admit(parent)?;
    Ok(parent)
}

/// The parent named by `raw`, attested again after the copies: the pid
/// admitted before, admitted again. This one is passed to the spawn.
pub(super) fn after_copies(
    raw: u32,
    before: Option<AttestedParent>,
) -> Result<Option<AttestedParent>, i64> {
    let parent = AttestedParent::attest(raw);
    let (was, now) = (before.map(AttestedParent::pid), parent.map(AttestedParent::pid));
    if was != now {
        let line = alloc::format!("[CAP-DENY] load: the parent was pid {was:?}, now {now:?}");
        crate::sys::serial::println(line.as_bytes());
        return Err(ERRNO_PERM);
    }
    admit(parent)?;
    Ok(parent)
}

/// The start rule, asked of the process the load is attributed to.
fn admit(parent: Option<AttestedParent>) -> Result<(), i64> {
    let pid = parent.map(AttestedParent::pid).or_else(crate::process::current_process_id);
    check(Form::Load, pid).map_err(|_| ERRNO_PERM)
}
