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

//! The spawn gate: what a capsule must prove before it is allowed to run.
//!
//! A capsule proves its measurement is enrolled under a policy tree the kernel
//! trusts. The tree ships of the vendor in the image; a user may enrol their own so
//! software written on this machine can run on it. Both take the same proof at
//! the same strength, and the result records which of them vouched, because a
//! measurement without its authority does not say who verified it.

mod admitted;
mod against_root;
mod bound;
mod error;
pub(crate) mod format;
mod image;
pub(crate) mod layout;
mod path;
mod policy_root;
mod proved;
mod published;
mod verify;

pub use admitted::Admitted;
pub(crate) use bound::mapped;
pub use error::AttestError;
pub use image::MeasuredImage;
#[cfg(feature = "nonos-staged-load")]
pub use image::Staging;
pub(crate) use policy_root::root as vendor_root;
pub use proved::Proved;
pub(crate) use published::published;
pub use verify::{answer_digest, verify_measured};
