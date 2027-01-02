// NONOS Operating System (AGPL-3.0-or-later)
//! The transfers of an addressed adapter on driver.xhci0's wire
//! (nonos_usbnet/src/xhci/wire.rs), each handed to the model it is for.

use nonos_usbnet::mock::Call;
use nonos_usbnet::xhci::{E_INVAL, E_IO, E_PIPE};
use nonos_usbnet::Setup;

use crate::cable::State;
use crate::host::Host;

const E_AGAIN: i32 = -11;
const ALLOC_TRANSFER_RING: u16 = 0x09;
const CONTROL_TRANSFER: u16 = 0x0B;
const INTERRUPT_IN: u16 = 0x0E;
const CONFIGURE_BULK: u16 = 0x10;
const BULK_OUT: u16 = 0x11;
const RESET_BULK: u16 = 0x13;
const BULK_IN_POLL: u16 = 0x14;
const CLAIM_INTERFACE: u16 = 0x26;

fn half(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn counted(data: &[u8], zeros: usize) -> Vec<u8> {
    let mut v = (data.len() as u16).to_le_bytes().to_vec();
    v.resize(2 + zeros, 0);
    v.extend_from_slice(data);
    v
}

/// Torn out under the transfer the controller had for it.
fn gone(s: &mut State) -> i32 {
    s.tear();
    s.seen.on_gone += 1;
    E_IO
}

impl Host {
    pub(crate) fn transfer(&mut self, s: &mut State, op: u16, body: &[u8]) -> Result<Vec<u8>, i32> {
        if State::last(&mut s.torn_on) {
            return Err(gone(s));
        }
        match op {
            // The DCI of an endpoint as the host numbers an IN endpoint: 2n + 1.
            ALLOC_TRANSFER_RING => Ok(vec![2 * (body[1] & 0x0F) + 1, 0, 0, 0]),
            CONTROL_TRANSFER => self.control(s, body),
            INTERRUPT_IN if s.dumb => Err(E_IO),
            INTERRUPT_IN => {
                let n = self.adapter.notice().ok_or(E_AGAIN)?;
                Ok(counted(&n[..n.len().min(half(body, 2) as usize)], 0))
            }
            CONFIGURE_BULK | RESET_BULK | CLAIM_INTERFACE => Ok(vec![0; 4]),
            BULK_OUT => self.sent(s, &body[4..4 + half(body, 2) as usize]),
            BULK_IN_POLL => {
                let frame = s.router.waiting.pop_front().ok_or(E_AGAIN)?;
                if State::last(&mut s.torn_in) {
                    return Err(gone(s));
                }
                let t = self.adapter.received(&frame);
                assert!(t.len() < half(body, 2) as usize, "the driver armed too little");
                Ok(counted(&t, 2))
            }
            _ => Err(E_INVAL),
        }
    }

    fn control(&mut self, s: &mut State, body: &[u8]) -> Result<Vec<u8>, i32> {
        if s.deaf > 0 {
            s.deaf -= 1;
            return Err(E_IO);
        }
        if s.dumb && (body[2], body[3]) == (0x80, 0x00) {
            return Err(E_PIPE);
        }
        let (value, index, length) = (half(body, 4), half(body, 6), half(body, 8));
        let setup = Setup { request_type: body[2], request: body[3], value, index };
        let into_host = body[2] & 0x80 != 0;
        let call = if into_host {
            Call::In(setup, length as usize)
        } else {
            Call::Out(setup, body[10..].to_vec())
        };
        let mut got = self.adapter.control(&call)?;
        got.truncate(if into_host { length as usize } else { 0 });
        Ok(counted(&got, 0))
    }

    /// A bulk OUT taken whole, or cut by the adapter being torn out.
    fn sent(&mut self, s: &mut State, t: &[u8]) -> Result<Vec<u8>, i32> {
        if State::last(&mut s.torn_at) {
            return Err(gone(s));
        }
        let frame = self.adapter.sent(t);
        if s.carrier {
            s.router.take(&frame);
        }
        let [low, high] = (t.len() as u16).to_le_bytes();
        Ok(vec![low, high, 0, 0])
    }
}
