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

//! The toolchain bundles of the tools partition (adr/0024): the records
//! the kernel bakes, the list the partition carries, who may read them,
//! `MkToolchainList` and `MkToolchainRead`.

mod book;
mod cache;
mod call;
mod checked;
mod claim;
mod fetch;
mod keep;
mod keep_asks;
mod keep_rule;
mod list;
mod list_rule;
mod marks;
mod read_call;
mod read_rule;
mod records;
pub(crate) mod rule;
mod say;
mod serve;
mod shelf;
mod starts;
mod told;

pub use call::sys_toolchain_list;
pub(crate) use claim::forget_claims;
pub(crate) use marks::{forget_reader, mark_vfs};
pub use read_call::sys_toolchain_read;
pub use starts::starts;
