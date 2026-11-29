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

//! Whether the person has granted the asking process's workbench a host's
//! credential this boot.
//!
//! The answer is the kernel's (MkWorkbenchOf): the grant is given in the
//! kernel's own strip (a challenge userland can neither read nor cover,
//! typed back by the person) and kept in the kernel's record of the
//! workbench, which a revoke or a pause clears. The kernel answers the
//! keyring only. This asks for exactly the `host` the table then matches,
//! never a different string from the same request. The grant belongs to the
//! live workbench record, so a workbench made later under a reused id holds
//! none of an earlier one's grants.

use nonos_libc::mk_workbench_of;

use super::grant_rule::allowed;

pub fn granted(pid: u32, host: &[u8]) -> bool {
    allowed(mk_workbench_of(pid, host).map(|w| (w.id, w.granted)))
}
