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

// The whole vfs block layer (crate::vfs_blk, from capsule source) over the
// disk in memory the libc shim keeps. The loader, the appender, the remover
// and the status word run as they do in vfs_pool; only the two kernel calls
// under them are those of the shim. So a proof can put any bytes at the store
// sectors, take the disk away, or cut the power after any sector, and read
// what the load of the next boot would find.

pub use crate::vfs_blk as blk;

#[cfg(test)]
mod fixture;
#[cfg(test)]
mod landing;
#[cfg(test)]
mod run;
#[cfg(test)]
mod shell_roots;
#[cfg(test)]
mod tests_append;
#[cfg(test)]
mod tests_cache;
#[cfg(test)]
mod tests_corrupt;
#[cfg(test)]
mod tests_cpus;
#[cfg(test)]
mod tests_damage;
#[cfg(test)]
mod tests_early;
#[cfg(test)]
mod tests_erase;
#[cfg(test)]
mod tests_errno;
#[cfg(test)]
mod tests_forget;
#[cfg(test)]
mod tests_full;
#[cfg(test)]
mod tests_full_said;
#[cfg(test)]
mod tests_gone;
#[cfg(test)]
mod tests_kept;
#[cfg(test)]
mod tests_left_out;
#[cfg(test)]
mod tests_load;
#[cfg(test)]
mod tests_names;
#[cfg(test)]
mod tests_patience;
#[cfg(test)]
mod tests_random;
#[cfg(test)]
mod tests_rate;
#[cfg(test)]
mod tests_read_only_persist;
#[cfg(test)]
mod tests_remove;
#[cfg(test)]
mod tests_restart;
#[cfg(test)]
mod tests_runs;
#[cfg(test)]
mod tests_spent;
#[cfg(test)]
mod tests_streamed;
#[cfg(test)]
mod tests_streamed_hold;
#[cfg(test)]
mod tests_streamed_read;
#[cfg(test)]
mod tests_tool_persist;
#[cfg(test)]
mod tests_withdraw;
#[cfg(test)]
mod tests_withdraw_erase;
#[cfg(test)]
mod tests_withdraw_kept;
#[cfg(test)]
#[path = "../vfs_persist_rule_tests.rs"]
mod vfs_persist_rule_tests;
