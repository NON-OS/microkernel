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

//! The books of a staged spawn (ADR 0004), mounted by path: the rule of a
//! promise and of a claim that keeps the reserve beyond it
//! (memory/phys/allocator/promise_rule.rs), the bounds, the account, the
//! table and the steps on it. The hands of the kernel (the lock, the
//! directmap, the frame allocator, the console) are the host record of
//! host.rs, which checks every zero and every free it is asked.

// The wait of the stage reaper for the installer, on a clock of the tests.
#[path = "../../../capsule_stage_reaper/src/appear.rs"]
mod appear;
#[path = "../../../../src/syscall/microkernel/capsule_load/bounds.rs"]
mod bounds;
mod host;
mod host_promise;
mod model;
mod model_work;
#[path = "../../../../src/memory/phys/allocator/promise_rule.rs"]
pub mod promise_rule;
mod sequence_host;
mod stage;
#[path = "../../../../src/syscall/microkernel/capsule_load/stage_bounds.rs"]
mod stage_bounds;

mod account_tests;
mod adopt_tests;
mod bench_tests;
mod books_tests;
mod bounds_tests;
mod claim_tests;
mod drain_tests;
mod fits_tests;
mod gate_tests;
mod glue_tests;
mod hold_tests;
mod own_tests;
mod promise_tests;
mod quarantine_tests;
mod reaper_tests;
mod reaper_wait_tests;
mod records_tests;
mod reserve_tests;
mod reuse_tests;
mod route_off_tests;
mod sequence_tests;
mod share_tests;
mod staged_residue_tests;
mod stale_tests;
mod take_pause_tests;
mod take_tests;
mod wiring_tests;
mod zero_tests;
