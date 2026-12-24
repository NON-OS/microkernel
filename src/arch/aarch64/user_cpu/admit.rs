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

//! The record of the boot CPU, and the answer of every other CPU to it.

use spin::Once;

use super::read::this_cpu;
use super::record::{refusal, Record, Refusal};

pub(super) static BOOT: Once<Record> = Once::new();

/// By the boot CPU once its registers are final, and before any process runs.
pub(crate) fn publish() {
    BOOT.call_once(this_cpu);
}

/// Whether this CPU may run user code, `None` until the boot CPU has said what
/// that takes. Asked before this CPU has run any.
pub(crate) fn admits_here() -> Option<Result<(), Refusal>> {
    BOOT.get().map(|boot| refusal(boot, &this_cpu()).map_or(Ok(()), Err))
}
