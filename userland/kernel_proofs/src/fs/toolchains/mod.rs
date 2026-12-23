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

//! The toolchain bundles of the kernel (src/fs/toolchains): the answer of
//! `MkToolchainList`, who may read the bundles, what the list read comes
//! to, where the kernel sets and clears the vfs mark, what
//! `MkToolchainRead` serves, and the writes refused into the partition.

#[cfg(test)]
#[path = "../../../../../src/fs/toolchains/rule.rs"]
mod rule;

#[cfg(test)]
#[path = "../../../../../src/fs/toolchains/list_rule.rs"]
mod list_rule;

#[cfg(test)]
#[path = "../../../../../src/fs/toolchains/keep_asks.rs"]
mod keep_asks;

#[cfg(test)]
#[path = "../../../../../src/fs/toolchains/keep_rule.rs"]
mod keep_rule;

#[cfg(test)]
#[path = "../../../../../src/fs/toolchains/read_rule.rs"]
mod read_rule;

#[cfg(test)]
#[path = "../../../../../src/fs/toolchains/book.rs"]
mod book;

#[cfg(test)]
#[path = "../../../../../src/fs/toolchains/cache.rs"]
mod cache;

#[cfg(test)]
#[path = "../../../../../src/fs/toolchains/checked.rs"]
mod checked;

#[cfg(test)]
#[path = "../../../../../src/fs/toolchains/shelf.rs"]
mod shelf;

#[cfg(test)]
#[path = "../../../../../src/fs/toolchains/told.rs"]
mod told;

#[cfg(test)]
#[path = "../../../../../src/hardware/block_device/tools_write.rs"]
mod tools_write;

#[cfg(test)]
mod book_tests;
#[cfg(test)]
mod claim_sites_tests;
#[cfg(test)]
mod extent_tests;
#[cfg(test)]
mod flow_tests;
#[cfg(test)]
mod flow_world;
#[cfg(test)]
mod keep_asks_tests;
#[cfg(test)]
mod keep_rule_tests;
#[cfg(test)]
mod keep_tests;
#[cfg(test)]
mod list_rule_tests;
#[cfg(test)]
mod read_rule_tests;
#[cfg(test)]
mod read_sites_tests;
#[cfg(test)]
mod rule_tests;
#[cfg(test)]
mod shelf_tests;
#[cfg(test)]
mod sites_tests;
#[cfg(test)]
mod told_sites_tests;
#[cfg(test)]
mod told_tests;
#[cfg(test)]
mod write_op_tests;
#[cfg(test)]
mod write_tests;
