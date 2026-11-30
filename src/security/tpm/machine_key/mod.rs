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

//! A key this machine can derive and no other machine can.
//!
//! Nothing is stored. The key is `TPM2_HMAC` over a caller's label under a
//! primary object the TPM derives from its owner seed and a template whose
//! authorisation policy is the current value of the boot PCRs. Two things
//! follow. The same part in the same boot state answers with the same key
//! every time, which is what lets an amnesic system reopen a volume it
//! encrypted last week. And a different boot state answers with a different
//! key twice over: the policy digest changes the template and so the
//! derivation, and the policy session that has to authorise the HMAC fails
//! before the TPM would use the key at all.
//!
//! Sealing a blob would do the same job and leave a file to lose. This leaves
//! nothing. Clearing the project hierarchy changes the seed and every key with
//! it, which is the documented way to make the data unrecoverable on purpose.

mod bound_label;
pub(in crate::security::tpm) mod consts;
pub(in crate::security::tpm) mod create;
pub(in crate::security::tpm) mod derive;
mod error;
pub(in crate::security::tpm) mod flush;
pub(in crate::security::tpm) mod hmac;
mod kernel_label;
mod pcrs;
pub(in crate::security::tpm) mod policy;
pub(in crate::security::tpm) mod primary;
pub(in crate::security::tpm) mod run;
pub(in crate::security::tpm) mod session;
pub(in crate::security::tpm) mod wire;

pub use bound_label::{bound_label, BOUND_PREFIX};
pub use consts::LABEL_MAX;
pub use derive::derive;
pub use error::KeyError;
pub use kernel_label::{derive_for_kernel, is_user_label};
pub use pcrs::BOUND_PCRS;
