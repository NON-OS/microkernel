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

//! MkWorkbenchConsent(op, a, b, c): the desktop shell asks the person for a
//! workbench widening, and the keyring for a release to sign, each applied
//! once the person has typed back the code.
//!
//! - ASK_CREATE (1): make a workbench.
//! - ASK_GRANT (2, id, grants): grant capabilities.
//! - ASK_ALLOW (3, id, port): let the members reach a port.
//! - ASK_CRED (4, id, host, host_len): a forge credential for a host.
//!
//! Each returns a ticket. The code goes to the screen alone (security
//! workbench ask/).
//!
//! - APPLY (5, ticket): EINPROGRESS until the person answers, EACCES once
//!   they decline or the answer is wrong, ENOENT once the ask has lapsed,
//!   ESTALE if the workbench was paused or revoked since, and once approved
//!   the result of the widening: the new id for ASK_CREATE, 0 for the rest. An
//!   approval lapses ten seconds after the person gives it.
//! - WITHDRAW (6, ticket): takes the ask back.
//! - ASK_PUBLISH (7, release, app, app_len): a release record of 56 bytes
//!   (digest, nonce, release id little-endian) for a printable app name.
//! - APPLY_PUBLISH (8, ticket, binding): as APPLY, with the 48 bytes of
//!   digest and nonce about to be signed; 0 once, for exactly the pair asked
//!   with. Any other pair ends the ask with EACCES.
//! - WITHDRAW_PUBLISH (9, ticket): as WITHDRAW.
//!
//! Only the process owning the `keyring` endpoint may make 7 to 9, only the
//! process owning `desktop_shell` the rest, and a ticket answers only the
//! process that asked for it. Nothing the caller passes at APPLY reaches the
//! registry: the kernel applies what it showed.

mod errno;
mod host;
mod ops;
mod publish;

pub use ops::{
    caller_for, sys_workbench_consent, APPLY, APPLY_PUBLISH, ASK_ALLOW, ASK_CREATE, ASK_CRED,
    ASK_GRANT, ASK_PUBLISH, WITHDRAW, WITHDRAW_PUBLISH,
};
pub use publish::{BINDING_LEN, RELEASE_LEN};
