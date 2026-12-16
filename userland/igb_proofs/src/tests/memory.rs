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

//! The rings in host memory and a driver built over them, as the setup
//! sequence would leave it before bring-up.

use nonos_devmodel::FakeBar;

use crate::queue::layout::{RxDesc, TxDesc};
use crate::queue::{RxRing, TxRing};
use crate::regs::Regs;
use crate::setup::Driver;
use crate::sizes::ring::{RX_BUFFER_POOL_BYTES, RX_DESC_COUNT, TX_DESC_COUNT};
use crate::sizes::MAC_LEN;

pub const RX_RING_PHYS: u64 = 0x1_0000_1000;
pub const TX_RING_PHYS: u64 = 0x1_0000_2000;
pub const RX_BUF_PHYS: u64 = 0x1_0010_0000;
pub const TX_BUF_PHYS: u64 = 0x1_0020_0000;
pub const PCI_DEVICE: u16 = 0x10C9; // the 82576, as QEMU models it

pub struct Memory {
    pub rx: Box<[RxDesc; RX_DESC_COUNT]>,
    pub tx: Box<[TxDesc; TX_DESC_COUNT]>,
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}

impl Memory {
    pub fn new() -> Self {
        Self {
            rx: Box::new([RxDesc::default(); RX_DESC_COUNT]),
            tx: Box::new([TxDesc::default(); TX_DESC_COUNT]),
        }
    }

    pub fn rx_ring(&mut self) -> RxRing {
        RxRing::new(self.rx.as_mut_ptr() as u64, 0, RX_BUF_PHYS)
    }

    /// The RX ring over these descriptors with `buf` as the slots' buffers.
    pub fn rx_ring_over(&mut self, buf: &mut [u8]) -> RxRing {
        assert!(buf.len() >= RX_BUFFER_POOL_BYTES, "a buffer for every slot");
        RxRing::new(self.rx.as_mut_ptr() as u64, buf.as_mut_ptr() as u64, RX_BUF_PHYS)
    }

    pub fn tx_ring(&mut self) -> TxRing {
        TxRing::new(self.tx.as_mut_ptr() as u64, 0, TX_BUF_PHYS)
    }

    pub fn driver(&mut self, bar: &FakeBar) -> Driver {
        Driver {
            device_id: 9,
            pci_device: PCI_DEVICE,
            part: crate::facts::parts::Part::I82576,
            mmio_grant: 20,
            rx_ring_grant: 21,
            rx_buffer_grant: 22,
            tx_ring_grant: 23,
            tx_buffer_grant: 24,
            rx_ring_device_addr: RX_RING_PHYS,
            tx_ring_device_addr: TX_RING_PHYS,
            regs: Regs::new(bar.base()),
            mac: [0u8; MAC_LEN],
            rx: self.rx_ring(),
            tx: self.tx_ring(),
            link: None,
        }
    }
}
