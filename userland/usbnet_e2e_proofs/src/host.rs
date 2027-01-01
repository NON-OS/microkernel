// NONOS Operating System (AGPL-3.0-or-later)
//! driver.xhci0 as this proof plays it, on its real wire: one root port,
//! the adapter in it while it is plugged, and the errors the controller
//! gives for one that is gone.

use nonos_usbnet::xhci::E_IO;

use crate::cable::{Cable, State};
use crate::driver::follow_clock;
use crate::kinds::{Adapter, Kind};

const E_NODEV: i32 = -19;
const PORT_STATUS: u16 = 0x03;
const ENABLE_SLOT: u16 = 0x04;
const DISABLE_SLOT: u16 = 0x05;
const ADDRESS_DEVICE: u16 = 0x06;
/// Connect status, and its change bit (xHCI 1.2, 5.4.8).
const CONNECTED: u32 = 1;
const CHANGED: u32 = 1 << 17;
pub const PORT: u8 = 1;

pub struct Host {
    pub kind: &'static Kind,
    pub cable: Cable,
    pub adapter: Box<dyn Adapter>,
    /// The plug `adapter` was made for; the slot addressed, and its plug.
    made_for: u32,
    slots: u8,
    addressed: Option<(u8, u32)>,
}

/// A reply to `req`: its header with the payload length, then the status
/// word and `data`.
fn reply(req: &[u8], status: i32, data: &[u8]) -> Vec<u8> {
    let mut r = req[..20].to_vec();
    r[16..20].copy_from_slice(&((4 + data.len()) as u32).to_le_bytes());
    r.extend_from_slice(&status.to_le_bytes());
    r.extend_from_slice(data);
    r
}

impl Host {
    pub fn new(kind: &'static Kind, cable: Cable) -> Self {
        let adapter = (kind.plug)();
        Self { kind, cable, adapter, made_for: 0, slots: 0, addressed: None }
    }

    pub fn answer(&mut self, req: &[u8]) -> Vec<u8> {
        follow_clock();
        let cable = self.cable.clone();
        let mut s = cable.look();
        if s.plugs != self.made_for {
            (self.made_for, self.adapter) = (s.plugs, (self.kind.plug)());
        }
        self.adapter.carrier(s.carrier);
        let op = u16::from_le_bytes([req[6], req[7]]);
        match self.serve(&mut s, op, &req[20..]) {
            Ok(data) => reply(req, 0, &data),
            Err(e) => reply(req, e, &[]),
        }
    }

    fn serve(&mut self, s: &mut State, op: u16, body: &[u8]) -> Result<Vec<u8>, i32> {
        match op {
            PORT_STATUS => {
                let change = if s.changed { CHANGED } else { 0 };
                let sc = if s.plugged { CONNECTED | change } else { change };
                Ok([&[1, 0, 0, 0, PORT, 0, 0, 0][..], &sc.to_le_bytes()].concat())
            }
            ENABLE_SLOT => {
                self.slots += 1;
                s.seen.enabled.push(self.slots);
                Ok(vec![self.slots, 0, 0, 0])
            }
            DISABLE_SLOT => {
                s.seen.disabled.push(body[0]);
                Ok(vec![])
            }
            ADDRESS_DEVICE if !s.plugged => Err(E_NODEV),
            ADDRESS_DEVICE => {
                s.changed = false;
                s.seen.addressed += 1;
                self.addressed = Some((body[0], s.plugs));
                Ok(vec![body[0], body[1], 0, 0, 0, 0, 0, 0])
            }
            _ if !s.plugged || self.addressed != Some((body[0], s.plugs)) => {
                s.seen.on_gone += 1;
                Err(E_IO)
            }
            _ => self.transfer(s, op, body),
        }
    }
}
