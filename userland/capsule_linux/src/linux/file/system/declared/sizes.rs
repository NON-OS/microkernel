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

//! Declared sizes: one CPU, memory equal to RLIMIT_AS, pid_max 32768, HZ 100, 64 KiB pipes,
//! overcommit 1, 2 MiB huge pages, and a 16 MiB, 1536-name scratch quota.

/* The sizes a guest is told: CPUs, memory, pids, ticks, pipes and pages. */

/*
 * One CPU, as sched_getaffinity says: a family never learns how many the
 * machine has.
 */
pub const CPUS: u64 = 1;

/*
 * The memory a family may address, which is RLIMIT_AS: MemTotal and
 * the totalram of sysinfo are this, not the memory of the machine.
 */
pub const MEMORY: u64 = 0x0000_7FFF_F000;

/* The default of Linux for a machine of 32 CPUs or fewer. */
pub const PID_MAX: u64 = 32768;

/* Clock ticks a second, as AT_CLKTCK tells the C runtime. */
pub const HZ: u64 = 100;

/*
 * A pipe holds 64 KiB (call/pipe_io.rs), and F_SETPIPE_SZ is not served,
 * so that is also the most a pipe can be given.
 */
pub const PIPE_MAX: u64 = 64 << 10;

/*
 * Anonymous memory is reserved without frames and filled on first touch,
 * so any reservation below the limit succeeds: Linux "always" (1).
 */
pub const OVERCOMMIT: u64 = 1;

/*
 * x86_64 second-level page, which is what Go reads to size its heap
 * arenas. An architectural constant, the same on every x86_64 machine.
 */
pub const HPAGE_PMD: u64 = 2 << 20;

/*
 * The most the family may keep in its private directories, all of them
 * together, in bytes and in names (a file or a directory each): the
 * tmpfs mounts there are mounted with size=16m and nr_inodes=1536, and a
 * change past either is ENOSPC (space/quota.rs). The preparation of GTK builds
 * its mime database there before the program starts, 1068 names at once
 * before it keeps fifteen (gtk_prep/mime.rs): at 128 the build was refused
 * and left no room, and KeePassXC could not make /run/user/0.
 *
 * Linux sizes a tmpfs it is given no size at half its memory, which here
 * would be a gigabyte. These directories live in the store, which every
 * capsule on the machine shares: it holds 8192 names, 2048 an owner
 * (capsule_vfs MAX_FILES, NAMES_PER_OWNER), and the clients' bytes in no
 * less than 160 MiB (DATA_BYTES_MAX). A family allowed a gigabyte could
 * fill it, ending the store for everything else that runs.
 */
pub const PRIVATE: u64 = 16 << 20;
pub const PRIVATE_NAMES: u64 = 1536;
