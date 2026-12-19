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
//! workbench widening, the keyring for a release to sign, and the store for
//! a release root from another machine, each applied once the person has
//! typed back the code.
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
//! - ASK_PUBLISH (7, release, app, app_len): a release record of 57 bytes
//!   (digest, nonce, release id little-endian, and 1 when the release
//!   carries a receipt quoted at publish, else 0) for a printable app name.
//! - APPLY_PUBLISH (8, ticket, binding): as APPLY, with the 48 bytes of
//!   digest and nonce about to be signed; 0 once, for exactly the pair asked
//!   with. Any other pair ends the ask with EACCES.
//! - WITHDRAW_PUBLISH (9, ticket): as WITHDRAW.
//! - ASK_ENROL (10, release, app, app_len): EAGAIN until RESTORE_ROOTS was
//!   called this boot; then a release root from another machine, from a record of ENROL_LEN bytes (measurement, caps and
//!   release little-endian, the v5 trailer at slot 0) for a printable app
//!   name. EPERM, nothing shown, for caps past the local ceiling; EBUSY when
//!   twelve release roots are held, the four other slots being kept for the
//!   console, or the table is full; EEXIST when the root is already held.
//! - APPLY_ENROL (11, ticket, out): as APPLY; once enrolled the sealed list
//!   of release roots (SEALED_LEN bytes), under the next generation, is
//!   written to `out` and 1 returned, or 0 when this machine cannot seal it.
//! - WITHDRAW_ENROL (12, ticket): as WITHDRAW.
//! - REMOVE_ROOT (13, root, out): the release root of 32 bytes at `root`
//!   removed; the new sealed list as APPLY_ENROL. ENOENT when no release
//!   holds it.
//! - RESTORE_ROOTS (14, list, len): the kept list enrolled again, all or
//!   none, once a boot, or none when `list` and `len` are 0, there being
//!   no file; how many, recorded with the generation of the list. EACCES,
//!   recorded, for bytes that are not a list that checks. Any first call
//!   opens ASK_ENROL for the boot, except one whose TPM fails to derive the
//!   key: EIO, and enrolment and every seal stay shut for the boot.
//! - READ_SEALED (15, written, out): 0 when no list was sealed since
//!   generation `written`; otherwise the newer sealed list and its
//!   generation (KEPT_LEN bytes) at `out`, and 1.
//! - QUOTE_PUBLISH (16, record, out, out_len), with nonos-dev-attest alone:
//!   the record of QUOTE_LEN bytes names the developer key, the caps, the
//!   receipt of a build and its trailer; the publish document (ADR 0003)
//!   is written to `out` and its length returned. EPERM for a holder of
//!   Network or caps past the local ceiling, EINVAL for sizes or a receipt
//!   that is not the build shape with link 7 empty, EACCES when the trailer
//!   does not fold or this boot admitted no such program, EAGAIN when the
//!   pace of quotes is spent, ENODEV with no TPM, EIO when the TPM failed,
//!   ENOMEM when `out_len` is short. Without the feature 16 is unknown.
//!
//! Only the process owning the `keyring` endpoint may make 7 to 9, 14, 15
//! and 16, the one owning `app.store` 10 to 12, the one owning `app.settings`
//! 13, and the one owning `desktop_shell` the rest; a ticket answers only the
//! process that asked for it. Nothing the caller passes at APPLY reaches the
//! registry: the kernel applies what it showed.

pub mod band;
mod enrol;
mod errno;
mod host;
mod ops;
mod publish;
#[cfg(feature = "nonos-dev-attest")]
mod quote;
mod roots;

pub use enrol::ENROL_LEN;
pub use ops::{
    caller_for, sys_workbench_consent, APPLY, APPLY_ENROL, APPLY_PUBLISH, ASK_ALLOW, ASK_CREATE,
    ASK_CRED, ASK_ENROL, ASK_GRANT, ASK_PUBLISH, QUOTE_PUBLISH, READ_SEALED, REMOVE_ROOT,
    RESTORE_ROOTS, WITHDRAW, WITHDRAW_ENROL, WITHDRAW_PUBLISH,
};
pub use publish::{BINDING_LEN, RELEASE_LEN};
#[cfg(feature = "nonos-dev-attest")]
pub use quote::QUOTE_LEN;
pub use roots::KEPT_LEN;
