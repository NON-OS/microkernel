// NONOS Operating System (AGPL-3.0-or-later)
//! driver.xhci0 as this proof plays it, on its real wire: its root
//! ports, the adapter in each while it is plugged, and the errors the
//! controller gives for one that is gone or held by another driver.

use nonos_usbnet::xhci::{E_BUSY, E_IO};

use crate::cable::Cable;
use crate::host_ops::transfer;
use crate::inbox::follow_clock;
use crate::kinds::Kind;
use crate::port::Port;

const E_NODEV: i32 = -19;
const PORT_STATUS: u16 = 0x03;
const ENABLE_SLOT: u16 = 0x04;
const DISABLE_SLOT: u16 = 0x05;
const ADDRESS_DEVICE: u16 = 0x06;
/// Connect status, and its change bit (xHCI 1.2, 5.4.8).
const CONNECTED: u32 = 1;
const CHANGED: u32 = 1 << 17;
/// The state of a port (capsule_driver_xhci/src/slots/table/port_state.rs).
const ADDRESSED: u8 = 1;
pub const CLAIMED: u8 = 2;

/// The controller as one driver has it. Another driver has its own, over
/// the same cables: a port one of them holds is busy to the other.
pub struct Host {
    ports: Vec<Port>,
    slots: u8,
    /// The slot addressed, its port from 1, and the plug it was for.
    addressed: Option<(u8, u8, u32)>,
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
    pub fn new(ports: Vec<(&'static Kind, Cable)>) -> Self {
        let ports = ports.into_iter().map(Port::new).collect();
        Self { ports, slots: 0, addressed: None }
    }

    pub fn answer(&mut self, req: &[u8]) -> Vec<u8> {
        follow_clock();
        let op = u16::from_le_bytes([req[6], req[7]]);
        match self.serve(op, &req[20..]) {
            Ok(data) => reply(req, 0, &data),
            Err(e) => reply(req, e, &[]),
        }
    }

    fn serve(&mut self, op: u16, body: &[u8]) -> Result<Vec<u8>, i32> {
        match op {
            PORT_STATUS => Ok(self.status()),
            ENABLE_SLOT => {
                self.slots += 1;
                // No port is named yet: each keeps the slots of the controller.
                self.ports.iter().for_each(|p| p.cable.look().seen.enabled.push(self.slots));
                Ok(vec![self.slots, 0, 0, 0])
            }
            DISABLE_SLOT => {
                self.ports.iter().for_each(|p| p.cable.look().seen.disabled.push(body[0]));
                if let Some((_, port, _)) = self.addressed.take_if(|a| a.0 == body[0]) {
                    self.port(port)?.look().1.held = 0;
                }
                Ok(vec![])
            }
            ADDRESS_DEVICE => self.address(body[0], body[1]),
            _ => {
                let (_, port, plug) = self.addressed.filter(|a| a.0 == body[0]).ok_or(E_IO)?;
                let (adapter, mut s) = self.port(port)?.look();
                if !s.plugged || s.plugs != plug {
                    s.seen.on_gone += 1;
                    return Err(E_IO);
                }
                transfer(adapter.as_mut(), &mut s, op, body)
            }
        }
    }

    fn port(&mut self, id: u8) -> Result<&mut Port, i32> {
        self.ports.get_mut(usize::from(id) - 1).ok_or(E_NODEV)
    }

    /// Each port, its change taken by this read, and who holds it.
    fn status(&mut self) -> Vec<u8> {
        let mut out = vec![self.ports.len() as u8, 0, 0, 0];
        for (id, p) in (1..).zip(&mut self.ports) {
            let (_, mut s) = p.look();
            let change = if core::mem::take(&mut s.changed) { CHANGED } else { 0 };
            let sc = if s.plugged { CONNECTED | change } else { change };
            out.extend_from_slice(&[id, s.held, 0, 0]);
            out.extend_from_slice(&sc.to_le_bytes());
        }
        out
    }

    fn address(&mut self, slot: u8, port: u8) -> Result<Vec<u8>, i32> {
        let (_, mut s) = self.port(port)?.look();
        if s.held != 0 {
            return Err(E_BUSY);
        }
        if !s.plugged {
            return Err(E_NODEV);
        }
        s.held = ADDRESSED;
        s.seen.addressed += 1;
        let plug = s.plugs;
        drop(s);
        self.addressed = Some((slot, port, plug));
        Ok(vec![slot, port, 0, 0, 0, 0, 0, 0])
    }
}
