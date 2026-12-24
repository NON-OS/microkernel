// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Rules of the kernel over what it is handed, compiled from its own files,
//! so the loader asks them before it hands a thing over. `dma` is the record
//! of the loader, the same struct (scripts/check_handoff_mirror.py).

pub(super) use super::types::dma;

#[allow(dead_code)]
#[path = "../../../../src/boot/handoff/types/dma_rule.rs"]
pub mod dma_rule;
#[allow(dead_code)]
#[path = "../../../../src/boot/handoff/types/dma_verdict.rs"]
pub mod dma_verdict;
