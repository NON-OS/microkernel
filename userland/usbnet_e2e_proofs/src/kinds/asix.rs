// NONOS Operating System (AGPL-3.0-or-later)
//! An AX88179: the register model of its proofs, an 8-byte header before
//! each frame out, and frames in with a table of lengths behind them.

use nonos_usbnet::mock::{descriptors, Call};
use nonos_usbnet::xhci::XhciBus;

use super::{Adapter, Connection, Kind};
use crate::ax;
use crate::ax_chip::{answer, healthy, Chip, CONFIG, DEVICE};

/// The PHY status of a gigabit link at full duplex.
const GIGA_UP: u16 = 0xA400;

const SERVICE: &str = "driver.ax88179_0";

pub const KIND: Kind = Kind {
    service: SERVICE,
    run: || nonos_usbnet::run::run(b"ax88179", SERVICE, ax::bind::<XhciBus>),
    plug: || Box::new(Asix { chip: healthy(), said: Connection::default() }),
};

struct Asix {
    chip: Chip,
    said: Connection,
}

impl Adapter for Asix {
    fn control(&mut self, call: &Call) -> Result<Vec<u8>, i32> {
        descriptors(call, &DEVICE, &[&CONFIG], &[]).map_or_else(|| answer(&mut self.chip, call), Ok)
    }

    fn carrier(&mut self, up: bool) {
        self.chip.phy = if up { GIGA_UP } else { 0 };
        self.said.is(up);
    }

    /// The own report of the chip: 8 bytes, bit 16 of the first word the link.
    fn notice(&mut self) -> Option<Vec<u8>> {
        let up = self.said.notice()?[2];
        Some(vec![0, 0, up, 0, 0, 0, 0, 0])
    }

    fn sent(&mut self, t: &[u8]) -> Vec<u8> {
        let word = |at: usize| u32::from_le_bytes(t[at..at + 4].try_into().unwrap());
        let (len, padded) = (word(0) as usize, word(4) == 0x8000_8000);
        assert_eq!(t.len(), 8 + len + padded as usize);
        t[8..8 + len].to_vec()
    }

    fn received(&mut self, frame: &[u8]) -> Vec<u8> {
        let mut t = vec![0, 0];
        t.extend_from_slice(frame);
        let entry = (t.len() as u32) << 16;
        t.resize(t.len().next_multiple_of(8), 0);
        let table = t.len() as u32;
        t.extend_from_slice(&entry.to_le_bytes());
        t.extend_from_slice(&(table << 16 | 1).to_le_bytes());
        t
    }
}
