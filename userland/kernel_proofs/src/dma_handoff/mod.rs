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

//! The DMA hand-off record and the rule the kernel checks it by: the kernel
//! types/dma.rs, dma_rule.rs, dma_verdict.rs, dma_plan.rs, dma_root.rs,
//! dma_scanout.rs, dma_owner.rs, dma_steps.rs and dma_pass.rs, mounted side
//! by side as there.

#[path = "../../../../src/boot/handoff/types/dma.rs"]
pub mod dma;
#[path = "../../../../src/boot/handoff/types/dma_owner.rs"]
pub mod dma_owner;
#[path = "../../../../src/boot/handoff/types/dma_pass.rs"]
pub mod dma_pass;
#[path = "../../../../src/boot/handoff/types/dma_plan.rs"]
pub mod dma_plan;
#[path = "../../../../src/boot/handoff/types/dma_root.rs"]
pub mod dma_root;
#[path = "../../../../src/boot/handoff/types/dma_rule.rs"]
pub mod dma_rule;
#[path = "../../../../src/boot/handoff/types/dma_scanout.rs"]
pub mod dma_scanout;
#[path = "../../../../src/boot/handoff/types/dma_steps.rs"]
pub mod dma_steps;
#[path = "../../../../src/boot/handoff/types/dma_verdict.rs"]
pub mod dma_verdict;

#[cfg(test)]
mod gpu_tests;
#[cfg(test)]
mod hardened_tests;
#[cfg(test)]
pub(crate) mod machine_parts;
#[cfg(test)]
pub(crate) mod machines;
#[cfg(test)]
mod pass_more_tests;
#[cfg(test)]
mod pass_review_tests;
#[cfg(test)]
pub(crate) mod pass_tests;
#[cfg(test)]
mod plan_tests;
#[cfg(test)]
mod root_tests;
#[cfg(test)]
mod scanout_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod vmd_tests;
