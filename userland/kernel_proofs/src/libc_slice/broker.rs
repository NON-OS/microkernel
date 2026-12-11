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
//! the slice forms of libc (libc/src/slice),
//! the broker types of libc, each file as libc holds it.

#[allow(dead_code)]
#[path = "../../../libc/src/broker/types/bar.rs"]
mod bar;
#[allow(dead_code)]
#[path = "../../../libc/src/broker/types/device.rs"]
mod device;
#[path = "../../../libc/src/broker/types/dma.rs"]
mod dma;
#[path = "../../../libc/src/broker/types/framebuffer.rs"]
mod framebuffer;
#[path = "../../../libc/src/broker/types/irq.rs"]
mod irq;
#[path = "../../../libc/src/broker/types/mmio.rs"]
mod mmio;
#[path = "../../../libc/src/broker/types/pio.rs"]
mod pio;

pub use device::DeviceRecord;
pub use dma::{DmaImportOut, DmaMapOut};
pub use framebuffer::BootFramebufferInfo;
pub use irq::{IrqBindOut, IrqPollOut};
pub use mmio::MmioMapOut;
pub use pio::PioGrantOut;

/// the message size of vmbus.rs; libc build checks the slice file against
/// the real constant.
pub const MK_HV_MESSAGE_BYTES: usize = 256;
