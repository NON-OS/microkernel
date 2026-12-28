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
 * A timed wait in user_timeouts ran 77 ms past its 5 ms deadline under KVM,
 * and the boot could not say whether the kernel woke it late or the host
 * held its CPU. The rule that finds and reads the steal record KVM keeps for
 * each CPU, and the words a late wait is said in, are included by path.
 */

#[path = "../../../../src/arch/x86_64/hypervisor/leaves.rs"]
mod leaves;
#[path = "../../../../src/arch/x86_64/hypervisor/steal_rule.rs"]
mod steal_rule;
mod tests;
mod tests_wired;
#[path = "../../../../src/process/scheduler/dispatch/wait_said.rs"]
mod wait_said;
