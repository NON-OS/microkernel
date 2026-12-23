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

//! The power-off run on the host: the kernel's own order of the way out
//! (end_order.rs) and of the wipe (wipe_order.rs), on a machine whose parts
//! can each fail; the locks it takes once CPUs have halted (stop_phase.rs);
//! and what a machine that stays on says (last_words.rs).

#[path = "../../../../src/security/zerostate/end_order.rs"]
mod end_order;
#[path = "../../../../src/arch/power/last_words.rs"]
mod last_words;
#[path = "../../../../src/smp/stop_phase.rs"]
mod stop_phase;
#[path = "../../../../src/security/hardening/memory_sanitization/wipe_order.rs"]
mod wipe_order;
#[path = "../../../../src/kernel_core/init/framebuffer/wipe_rule.rs"]
mod wipe_rule;

pub mod cpu;

mod end_tests;
mod frame_tests;
mod glue_locks_tests;
mod glue_tables_tests;
mod glue_tests;
mod lock_tests;
mod machine;
mod machine_parts;
mod shell_tests;
mod skipped_tests;
mod source;
mod words_tests;
