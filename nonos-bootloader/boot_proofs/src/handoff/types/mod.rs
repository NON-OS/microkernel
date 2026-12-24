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

#[path = "../../../../src/handoff/types/constants.rs"]
pub mod constants;
#[path = "../../../../src/handoff/types/dma.rs"]
pub mod dma;
#[path = "../../../../src/handoff/types/rollback.rs"]
pub mod rollback;
#[path = "../../../../src/handoff/types/setup.rs"]
pub mod setup;
#[path = "../../../../src/handoff/types/system.rs"]
pub mod system;

pub use constants::flags;
pub use dma::{
    DmaHandoff, DmaMaster, DMA_FLAG_OVERFLOW, DMA_HANDOFF_MAGIC, DMA_REASON_BOOT_DISK,
    DMA_REASON_SCANOUT, DMA_REASON_UNSTOPPED,
};
pub use rollback::{HeldTo, ROLLBACK_STATE_DISK, ROLLBACK_STATE_TPM};
