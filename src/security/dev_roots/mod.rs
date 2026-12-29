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

//! Signing authorities a user enrolled on this machine, so software written
//! here can run here.
//!
//! Without this, building software on NØNOS is impossible: the spawn gate
//! refuses anything it cannot prove, and a capsule compiled minutes ago was
//! never enrolled under the policy tree of the vendor. The answer is not to weaken
//! the gate. It is to let the machine hold more than one authority and to say
//! which one vouched for what.
//!
//! Two properties hold. The proof is identical either way, so locally built
//! code is verified exactly as rigorously as shipped code. And the authority
//! is carried through to attestation, so a remote party is never told that
//! something built on this laptop was signed by the project.
//!
//! A root enrolled at the console does not survive a reboot. On a system
//! that keeps nothing, a signing authority is not an exception. The local
//! root and the release roots a person enrolled on the consent strip are
//! kept only as their sealed record, which the kernel alone can check.

mod authority;
mod consent;
pub mod early_rule;
mod enrol;
mod error;
mod latest;
mod local;
mod misses;
mod pending;
mod pending_rule;
mod release;
mod release_record;
pub mod release_rule;
mod resolve;
mod restore;
mod restore_rule;
mod restore_say;
mod seal_order;
mod sealed;
pub mod sealed_rule;
mod table;

pub use authority::Authority;
pub use early_rule::restored;
pub use enrol::{confirm_dev_root, request_dev_root, request_local_build_root};
pub use error::EnrolError;
pub use latest::{latest_since, Latest};
pub use local::{grant_local_root, local_root_enrolled, restore_local_root, revoke_local_root};
pub use release::{check_release, enrol_release, fold, release_for, remove_release, ReleaseError};
pub use release_record::{record as record_release, root_prefix};
pub use release_rule::{Pin, Refusal as ReleaseRefusal};
pub use resolve::{authority_for, enrolled_roots};
pub use restore::{restore_list, Given};
pub use restore_say::refused_early;
pub use sealed::{sealed_list, SEALED_LEN};
pub use table::MAX_DEV_ROOTS;
