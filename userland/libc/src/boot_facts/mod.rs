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

//! What the loader handed over about the rollback check of this boot, as
//! `MkBootFacts` reports it: nothing, a record the kernel refused, or the
//! index of the kernel and the floor it was held to.

mod call;
mod record;

pub use call::{
    boot_facts, mk_boot_facts, mk_boot_trailer, mk_boot_trailer_len, BOOT_TRAILER_KERNEL,
    BOOT_TRAILER_LOADER,
};
pub use record::{parse_boot_facts, FloorKeeper, KeyClass, RollbackRecord, BOOT_FACTS_LEN};
