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

pub struct CapDescriptor {
    pub bit: u64,
    pub name: &'static [u8],
    pub role: &'static [u8],
}

// The bit each capability occupies in the mask the kernel records for a process.
// Named once here so no reader anywhere has to count shifts to find out which
// bit is Debug, and so a check on one of them names the same bit the pill list
// draws.

pub const CORE_EXEC: u64 = 1 << 0;
pub const IO: u64 = 1 << 1;
pub const NETWORK: u64 = 1 << 2;
pub const IPC: u64 = 1 << 3;
pub const MEMORY: u64 = 1 << 4;
pub const CRYPTO: u64 = 1 << 5;
pub const FILESYSTEM: u64 = 1 << 6;
pub const HARDWARE: u64 = 1 << 7;
pub const DEBUG: u64 = 1 << 8;
pub const ADMIN: u64 = 1 << 9;
pub const REGISTER_SERVICE: u64 = 1 << 10;
pub const GFX_DISPLAY_QUERY: u64 = 1 << 11;
pub const GFX_SURFACE_CREATE: u64 = 1 << 12;
pub const GFX_SURFACE_MAP: u64 = 1 << 13;
pub const GFX_PRESENT: u64 = 1 << 14;
pub const DEVICE_ENUM: u64 = 1 << 15;
pub const DRIVER: u64 = 1 << 16;
pub const MMIO: u64 = 1 << 17;
pub const IRQ: u64 = 1 << 18;
pub const DMA: u64 = 1 << 19;
pub const PIO: u64 = 1 << 20;
pub const ATTEST_READ: u64 = 1 << 31;

pub const ALL_CAPS: &[CapDescriptor] = &[
    CapDescriptor { bit: CORE_EXEC, name: b"CoreExec", role: b"Run" },
    CapDescriptor { bit: IO, name: b"IO", role: b"Use the raw console" },
    CapDescriptor { bit: NETWORK, name: b"Network", role: b"Open network connections" },
    CapDescriptor { bit: IPC, name: b"IPC", role: b"Exchange messages with other programs" },
    CapDescriptor { bit: MEMORY, name: b"Memory", role: b"Get memory for itself" },
    CapDescriptor { bit: CRYPTO, name: b"Crypto", role: b"Use the cryptography of the kernel" },
    CapDescriptor { bit: FILESYSTEM, name: b"FileSystem", role: b"Read and write files" },
    CapDescriptor { bit: HARDWARE, name: b"Hardware", role: b"Reach hardware registers" },
    CapDescriptor { bit: DEBUG, name: b"Debug", role: b"Write marks to the kernel log" },
    CapDescriptor { bit: ADMIN, name: b"Admin", role: b"Restart and switch off" },
    CapDescriptor {
        bit: REGISTER_SERVICE,
        name: b"RegisterService",
        role: b"Offer a service to other programs",
    },
    CapDescriptor {
        bit: GFX_DISPLAY_QUERY,
        name: b"GraphicsDisplayQuery",
        role: b"Ask how large the display is",
    },
    CapDescriptor {
        bit: GFX_SURFACE_CREATE,
        name: b"GraphicsSurfaceCreate",
        role: b"Have a surface to draw in",
    },
    CapDescriptor {
        bit: GFX_SURFACE_MAP,
        name: b"GraphicsSurfaceMap",
        role: b"Map a registered surface",
    },
    CapDescriptor {
        bit: GFX_PRESENT,
        name: b"GraphicsPresent",
        role: b"Put a surface on the display",
    },
    CapDescriptor { bit: DEVICE_ENUM, name: b"DeviceEnum", role: b"List the devices" },
    CapDescriptor { bit: DRIVER, name: b"Driver", role: b"Take over a device" },
    CapDescriptor { bit: MMIO, name: b"Mmio", role: b"Map the registers of a device" },
    CapDescriptor { bit: IRQ, name: b"Irq", role: b"Receive the interrupts of a device" },
    CapDescriptor { bit: DMA, name: b"Dma", role: b"Let a device reach its memory" },
    CapDescriptor { bit: PIO, name: b"Pio", role: b"Use the ports of a device" },
    CapDescriptor {
        bit: ATTEST_READ,
        name: b"AttestRead",
        role: b"Read the record of what was admitted",
    },
];

pub use super::own_caps::MASK;

/// How many of the named capabilities `mask` holds.
pub fn granted(mask: u64) -> u64 {
    ALL_CAPS.iter().filter(|c| mask & c.bit != 0).count() as u64
}
