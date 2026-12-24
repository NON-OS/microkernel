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

//! Vouching for what this machine built, so it will run it.
//!
//! One key, one root. Each local build gets a keyed tag over its context, so
//! a trailer minted for a capsule holding nothing does not verify for the same
//! bytes installed with more. The key never leaves the kernel, so only this
//! machine can mint or check a tag, and the root names the key without giving
//! it away.
//!
//! Nothing here enrols. Minting a tag is not consent.

#[cfg(feature = "nonos-dev-attest")]
pub mod admitted;
pub mod child_root;
mod consent;
mod error;
pub mod holder_kind;
mod identity;
#[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-go-test"))]
mod named_go;
pub mod named_only;
pub mod named_pack;
pub mod named_rule;
pub mod named_word;
pub mod no_grant;
#[cfg(feature = "nonos-dev-attest")]
pub mod publish_rule;
pub mod rules;
mod sign;
pub mod sign_mask;
pub mod start_check;
pub mod start_rule;
pub mod tool_admit;
pub mod tool_again;
pub mod tool_ceiling;
pub mod tool_peers;
pub mod tool_trees;
pub mod tool_why;
mod trailer;

pub use consent::token as consent_token;
pub use error::LocalBuildError;
pub use identity::root;
#[cfg(feature = "nonos-dev-attest")]
pub(crate) use sign::developer_verdict;
pub(crate) use sign::tag_admits;
pub use sign::{sign, verify};
pub use trailer::MAGIC;
