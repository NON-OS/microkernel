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

//! The argument rules of the calls of the capsule, each a pure file of its own.

#[path = "../../../../capsule_linux/src/linux/call/spawn/clone_flags/mod.rs"]
pub mod clone_flags;
#[path = "../../../../capsule_linux/src/linux/call/spawn/exec_args.rs"]
pub mod exec_args;
/* The futex call as it ships: its decode, waits, wakes and WAKE_OP. */
#[path = "../../../../capsule_linux/src/linux/call/futex/mod.rs"]
pub mod futex;
#[path = "../../../../capsule_linux/src/linux/call/futex_op/mod.rs"]
pub mod futex_op;
/* Linux answer to a futex call, and its queue, for the futex_calls target. */
pub mod futex_drive;
/* Linux reading of a futex call, to hold the decoders to. */
pub mod futex_linux;
pub mod futex_queue;
pub mod futex_step;
/* FUTEX_REQUEUE and the deadline of a wait, over the host guest and clock. */
#[path = "../../../../capsule_linux/src/linux/call/futex_requeue.rs"]
pub mod futex_requeue;
#[path = "../../../../capsule_linux/src/linux/call/futex_time.rs"]
pub mod futex_time;
mod host_clock;
pub use host_clock::{family_ms, now_ms, set_now};
/* The nice values and resource limits /proc/<pid>/stat and limits read. */
mod host_proc_held;
pub use host_proc_held::{limit_for, nice_of, set_limits, set_nice};
#[path = "../../../../capsule_linux/src/linux/call/ioctl_req/mod.rs"]
pub mod ioctl_req;
#[path = "../../../../capsule_linux/src/linux/call/iovec.rs"]
pub mod iovec;
pub mod mem;
pub mod pidfd;
#[path = "../../../../capsule_linux/src/linux/call/random_flags.rs"]
pub mod random_flags;
#[path = "../../../../capsule_linux/src/linux/call/signal_act/mod.rs"]
pub mod signal_act;
/* adjtimex and clock_adjtime, over the host clock. */
#[path = "../../../../capsule_linux/src/linux/call/spawn/tasks.rs"]
pub mod tasks;
#[path = "../../../../capsule_linux/src/linux/call/timex.rs"]
pub mod timex;
#[path = "../../../../capsule_linux/src/linux/call/spawn/vfork_flags.rs"]
pub mod vfork_flags;
#[path = "../../../../capsule_linux/src/linux/call/spawn/vfork_plan.rs"]
pub mod vfork_plan;
#[path = "../../../../capsule_linux/src/linux/call/spawn/wait_opts.rs"]
pub mod wait_opts;
#[path = "../../../../capsule_linux/src/linux/call/spawn/wait_take.rs"]
pub mod wait_take;
