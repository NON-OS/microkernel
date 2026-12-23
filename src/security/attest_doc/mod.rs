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

//! The answer to "what is this machine running", in a form a stranger can
//! check.
//!
//! A TPM quote proves what booted. The registry knows what is running now.
//! Neither alone is the claim anyone wants; the document is the join, and the
//! join is only sound because the registry root is folded into the value the
//! TPM signs rather than carried beside it.

mod attest;
mod binding;
mod document;
mod error;
mod log;
pub(crate) mod pace;
mod posture;
mod produce;
mod produce_judge;
mod produce_quote;
#[cfg(feature = "nonos-dev-attest")]
pub mod publish_binding;
#[cfg(feature = "nonos-dev-attest")]
pub mod publish_document;
#[cfg(feature = "nonos-dev-attest")]
mod publish_produce;
mod quote_shape;
pub mod reason;

pub use attest::attest;
pub use binding::{qualifying_data, DmaPosture};
pub use document::{
    AttestationDoc, DOC_MAGIC, DOC_VERSION, IOMMU_AMD_VI, IOMMU_APPLE_DART, IOMMU_ARM_SMMU_V3,
    IOMMU_INTEL_VTD, IOMMU_NONE, MAX_LOG, QUOTED_PCRS,
};
pub use error::AttestDocError;
#[cfg(feature = "nonos-dev-attest")]
pub(crate) use publish_produce::produce_publish;
