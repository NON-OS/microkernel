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

//! The pure call code of the capsule, mounted from its tree as it ships: the
//! signal frame built and read back, the arithmetic of the timers that end in
//! a signal, and the reading of the shebang line of the exec. None of it names the
//! the crate of capsule, so it runs here without a guest.

#[path = "../../capsule_linux/src/linux/call/sigframe.rs"]
pub mod sigframe;

#[path = "../../capsule_linux/src/linux/call/sigframe_build.rs"]
pub mod sigframe_build;

#[path = "../../capsule_linux/src/linux/call/sigframe_arm64.rs"]
pub mod sigframe_arm64;
#[path = "../../capsule_linux/src/linux/call/sigframe_read.rs"]
pub mod sigframe_read;

#[path = "../../capsule_linux/src/linux/guest/sigtimer.rs"]
pub mod sigtimer;

#[path = "../../capsule_linux/src/linux/guest/sigtimer_rearm.rs"]
pub mod sigtimer_rearm;

#[path = "../../capsule_linux/src/linux/call/spawn/exec_shebang.rs"]
pub mod exec_shebang;

#[path = "../../capsule_linux/src/linux/call/limits/same.rs"]
pub mod rlimit_same;

#[path = "../../capsule_linux/src/linux/call/sched/interval_value.rs"]
pub mod rr_interval;

#[path = "../../capsule_linux/src/linux/call/mem/remote_rule.rs"]
pub mod remote_rule;

#[path = "../../capsule_linux/src/linux/call/sched/attr_word.rs"]
pub mod sched_attr;

#[path = "../../capsule_linux/src/linux/call/process/ids/ioprio_word.rs"]
pub mod ioprio_word;

#[path = "../../capsule_linux/src/linux/file/meta/perms_target.rs"]
pub mod perms_target;

#[path = "../../capsule_linux/src/linux/file/sync_range.rs"]
pub mod sync_range;

#[path = "../../capsule_linux/src/linux/file/owner/timeval.rs"]
pub mod timeval;

/* The load average arithmetic: file code, not a call, but as pure. */
#[path = "load/mod.rs"]
pub mod loadavg;

#[path = "../../capsule_linux/src/linux/file/held/cache/room.rs"]
pub mod held_room;
#[path = "../../capsule_linux/src/linux/call/mem/map_exec_windows.rs"]
pub mod map_exec_windows;
