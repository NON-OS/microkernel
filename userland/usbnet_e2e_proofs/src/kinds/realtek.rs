// NONOS Operating System (AGPL-3.0-or-later)
//! An RTL8153: the register model of its proofs, an 8-byte descriptor
//! before each frame out, a 24-byte one before each frame in, and the FCS
//! after it.

use nonos_usbnet::mock::Call;
use nonos_usbnet::xhci::XhciBus;

use super::{Adapter, Kind};
use crate::chip::{plug, Plugged};
use crate::rtl;

/// Gigabit, full duplex, link up.
const GIGA_UP: u32 = 0x10 | 0x02 | 0x01;

const SERVICE: &str = "driver.rtl8153_0";

pub const KIND: Kind = Kind {
    service: SERVICE,
    run: || nonos_usbnet::run::run(b"rtl8153", SERVICE, rtl::bind::<XhciBus>),
    plug: || Box::new(Realtek(plug(0x6010))),
};

struct Realtek(Plugged);

impl Adapter for Realtek {
    fn control(&mut self, call: &Call) -> Result<Vec<u8>, i32> {
        (self.0.bus.0.borrow_mut().respond)(call)
    }

    fn carrier(&mut self, up: bool) {
        self.0.chip.borrow_mut().link = if up { GIGA_UP } else { 0 };
    }

    fn notice(&mut self) -> Option<Vec<u8>> {
        None
    }

    fn sent(&mut self, t: &[u8]) -> Vec<u8> {
        let first = u32::from_le_bytes(t[..4].try_into().unwrap());
        assert_eq!(first >> 30, 3, "first and last segment");
        let frame = &t[8..];
        assert_eq!((first & 0x3ffff) as usize, frame.len());
        frame.to_vec()
    }

    fn received(&mut self, frame: &[u8]) -> Vec<u8> {
        let len = frame.len() + 4;
        let mut t = vec![0u8; 24 + len];
        t[..4].copy_from_slice(&(len as u32).to_le_bytes());
        t[24..24 + frame.len()].copy_from_slice(frame);
        t
    }
}
