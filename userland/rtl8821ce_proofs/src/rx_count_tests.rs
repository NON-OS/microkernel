// NONOS Operating System (AGPL-3.0-or-later)
//! What a receive poll counts and refuses: a frame dropped for its CRC or
//! ICV is counted, one dropped for any other reason is not, and a buffer
//! shorter than a descriptor holds no descriptor.

use core::cell::RefCell;

use crate::fw::dma::DmaMem;
use crate::regs::Mmio;
use crate::rx::desc::parse;
use crate::rx::poll_one;
use crate::rx::regs::REG_RXBD_IDX_MPDUQ;
use crate::rx::ring::{RxState, RX_BUF_STRIDE, RX_DESC_COUNT};
use crate::tx::regs::TRX_BD_HW_IDX_SHIFT;

struct Ring(RefCell<Vec<u8>>);

impl DmaMem for Ring {
    fn capacity(&self) -> usize {
        self.0.borrow().len()
    }
    fn device_addr(&self) -> u64 {
        0x9000_0000
    }
    fn write_bytes(&self, offset: usize, src: &[u8]) {
        self.0.borrow_mut()[offset..offset + src.len()].copy_from_slice(src);
    }
}

/// A card whose hardware write index says `0` frames are ready.
struct Card(u32);

impl Mmio for Card {
    fn read8(&self, _: usize) -> u8 {
        0
    }
    fn write8(&self, _: usize, _: u8) {}
    fn read16(&self, _: usize) -> u16 {
        0
    }
    fn write16(&self, _: usize, _: u16) {}
    fn read32(&self, off: usize) -> u32 {
        if off == REG_RXBD_IDX_MPDUQ {
            self.0 << TRX_BD_HW_IDX_SHIFT
        } else {
            0
        }
    }
    fn write32(&self, _: usize, _: u32) {}
}

/// Word 0 of a descriptor: the length, then the CRC (14) and ICV (15) bits.
fn desc(len: u32, bits: u32) -> [u8; 24] {
    let mut d = [0u8; 24];
    d[0..4].copy_from_slice(&(len | bits).to_le_bytes());
    d
}

#[test]
fn crc_and_icv_drops_are_counted_and_others_are_not() {
    let slots = [desc(50, 1 << 14), desc(50, 1 << 15), desc(0, 0)];
    let mut buffers = vec![0u8; RX_DESC_COUNT as usize * RX_BUF_STRIDE];
    for (slot, d) in slots.iter().enumerate() {
        let at = RxState::buffer_offset(slot as u32);
        buffers[at..at + 24].copy_from_slice(d);
    }
    let ring = Ring(RefCell::new(vec![0u8; RX_DESC_COUNT as usize * 8]));
    let mut state = RxState::new(RX_DESC_COUNT);
    let mut out = [0u8; 1600];
    assert_eq!(poll_one(&Card(3), &ring, &buffers, 0xA000_0000, &mut state, &mut out), None);
    assert_eq!((state.rp, state.err_drops), (3, 2), "an empty frame is no error");
}

#[test]
fn a_buffer_shorter_than_a_descriptor_holds_none() {
    assert!(parse(&[0u8; 23]).is_none());
    assert!(parse(&[0u8; 24]).is_some());
}
