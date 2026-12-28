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

/*
 * When a device claim may go ahead unconfined. The real decision is included
 * by path, against the real IOMMU error type.
 */

#[path = "../../../../src/hardware/broker/confine/boot_disk_rule.rs"]
pub mod boot_disk_rule;
#[path = "../../../../src/hardware/broker/confine/decide.rs"]
pub mod decide;
#[path = "../../../../src/memory/iommu/no_iommu_refusal.rs"]
pub mod no_iommu_refusal;
#[path = "../../../../src/memory/iommu/no_iommu_rule.rs"]
pub mod no_iommu_rule;
#[path = "../../../../src/hardware/broker/confine/open.rs"]
pub mod open;
#[path = "../../../../src/hardware/broker/confine/posture.rs"]
pub mod posture;
#[path = "../../../../src/hardware/broker/confine/say_rule.rs"]
pub mod say_rule;
mod say_tests;
#[path = "../../../../src/hardware/broker/confine/slots.rs"]
pub mod slots;
#[path = "../../../../src/hardware/broker/confine/unconfined_rule.rs"]
pub mod unconfined_rule;
// The port-only rule is mounted once, in acs_group, and proven there.
use crate::proofs_2::acs_group::port_only;

#[cfg(test)]
mod attest_confined_tests;
#[cfg(test)]
mod boot_disk_tests;
#[cfg(test)]
mod consent_glue_tests;
#[cfg(test)]
mod decide_tests;
#[cfg(test)]
mod interrupt_tests;
#[cfg(test)]
mod no_iommu_grant_tests;
#[cfg(test)]
mod no_iommu_tests;
#[cfg(test)]
mod port_only_glue_tests;
#[cfg(test)]
mod port_only_nodma_tests;
#[cfg(test)]
mod port_only_verdict_glue_tests;
#[cfg(test)]
mod refusal_glue_tests;
#[cfg(test)]
mod refusal_tests;
#[cfg(test)]
mod storage_only_tests;
mod tests;
