// NONOS Operating System (AGPL-3.0-or-later)
//! A CDC NCM device: the descriptors of its proofs, and one frame to each
//! NTB16 (NCM 1.0, 3.2.1 and 3.3.1) both ways.

use nonos_usbnet::mock::{Call, MockBus};
use nonos_usbnet::xhci::XhciBus;

use super::{Adapter, Connection, Kind};
use crate::ncm;
use crate::ncm_device::Dev;

const SERVICE: &str = "driver.cdc_ncm0";

pub const KIND: Kind = Kind {
    service: SERVICE,
    run: || nonos_usbnet::run::run(b"cdc-ncm", SERVICE, ncm::bind::<XhciBus>),
    plug: || Box::new(Ncm { bus: Dev::ncm(0).bus(), said: Connection::default(), blocks: 0 }),
};

struct Ncm {
    bus: MockBus,
    said: Connection,
    blocks: u16,
}

impl Adapter for Ncm {
    fn control(&mut self, call: &Call) -> Result<Vec<u8>, i32> {
        (self.bus.0.borrow_mut().respond)(call)
    }

    fn carrier(&mut self, up: bool) {
        self.said.is(up);
    }

    fn notice(&mut self) -> Option<Vec<u8>> {
        self.said.notice()
    }

    fn sent(&mut self, t: &[u8]) -> Vec<u8> {
        let half = |at: usize| u16::from_le_bytes([t[at], t[at + 1]]) as usize;
        assert_eq!((&t[..4], half(8)), (&b"NCMH"[..], t.len()));
        let ndp = half(10);
        assert_eq!(&t[ndp..ndp + 4], b"NCM0");
        let (at, len) = (half(ndp + 8), half(ndp + 10));
        t[at..at + len].to_vec()
    }

    fn received(&mut self, frame: &[u8]) -> Vec<u8> {
        let total = 28 + frame.len();
        let halves =
            |v: &[usize]| -> Vec<u8> { v.iter().flat_map(|&h| (h as u16).to_le_bytes()).collect() };
        let seq = self.blocks as usize;
        self.blocks = self.blocks.wrapping_add(1);
        let head = halves(&[12, seq, total, 12]);
        let table = halves(&[16, 0, 28, frame.len(), 0, 0]);
        [b"NCMH", &head[..], b"NCM0", &table, frame].concat()
    }
}
