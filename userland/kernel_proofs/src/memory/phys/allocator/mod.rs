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

// The steps of the physical allocator the proofs run as the kernel builds them:
// the free that reports, the claim that keeps a reserve, the lock as a trait.
// The zeroing is the shim beside them, which records each frame it is asked
// to zero.

#[path = "../../../../../../src/memory/phys/allocator/free_run.rs"]
mod free_run;
#[path = "../../../../../../src/memory/phys/allocator/hold.rs"]
mod hold;
#[path = "../../../../../../src/memory/phys/allocator/keeping.rs"]
mod keeping;
#[path = "../../../../../../src/memory/phys/allocator/keeping_claim.rs"]
mod keeping_claim;
#[path = "../../../../../../src/memory/phys/allocator/promise_rule.rs"]
mod promise_rule;
#[path = "../../../../../../src/memory/phys/allocator/promised.rs"]
mod promised;
#[path = "../../../../../../src/memory/phys/allocator/reported.rs"]
mod reported;
#[path = "../../../../../../src/memory/phys/allocator/staged_hold.rs"]
mod staged_hold;
mod zeroing;

pub(crate) use free_run::{free_run, FreeReport};
pub(crate) use hold::Hold;
pub(super) use keeping::{claim_keeping, RETRIES, RUN_MAX, SCAN_WORDS};
pub(super) use promise_rule::admits;
pub(super) use promised::Promise;
pub(crate) use reported::{free_reported, ZERO_UNIT};
pub(super) use staged_hold::claim_promised;
pub(crate) use staged_hold::free_zeroed_reported;
pub(super) use zeroing::take_zeroed;
