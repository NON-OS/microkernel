// NONOS Operating System (AGPL-3.0-or-later)
//! An RNDIS device, the usb-net of QEMU by its descriptors and messages: each
//! command answered in turn on the control channel, a cable that came or
//! went said there too, and a packet message around each frame.

use std::collections::VecDeque;

use nonos_usbnet::mock::{descriptors, Call};
use nonos_usbnet::qemu_usb_net::{CONFIG_ECM, CONFIG_RNDIS, DEVICE, MAC_STRING};
use nonos_usbnet::xhci::XhciBus;

use super::{Adapter, Connection, Kind};
use crate::rndis;
use crate::rndis_messages::{indicate, init_cmplt, le, packet, qemu_takes, set_cmplt};

const STALL: i32 = -32;
const CONNECTED: u32 = 0x4001_000B;
const DISCONNECTED: u32 = 0x4001_000C;

const SERVICE: &str = "driver.rndis0";

pub const KIND: Kind = Kind {
    service: SERVICE,
    run: || nonos_usbnet::run::run(b"rndis", SERVICE, rndis::bind::<XhciBus>),
    plug: || Box::new(Rndis::default()),
};

#[derive(Default)]
struct Rndis {
    answers: VecDeque<Vec<u8>>,
    said: Connection,
    waits: bool,
}

impl Adapter for Rndis {
    fn control(&mut self, call: &Call) -> Result<Vec<u8>, i32> {
        let configs: [&[u8]; 2] = [&CONFIG_RNDIS, &CONFIG_ECM];
        if let Some(d) = descriptors(call, &DEVICE, &configs, &[(3, &MAC_STRING)]) {
            return Ok(d);
        }
        match call {
            Call::Out(s, m) if (s.request_type, s.request) == (0x21, 0x00) => {
                self.answers.push_back(match le(m, 0) {
                    2 => init_cmplt(le(m, 8)),
                    5 => set_cmplt(le(m, 8), 0),
                    _ => return Err(STALL),
                });
                Ok(vec![])
            }
            Call::In(s, _) if (s.request_type, s.request) == (0xA1, 0x01) => {
                Ok(self.answers.pop_front().unwrap_or(vec![0]))
            }
            _ => Ok(vec![]),
        }
    }

    fn carrier(&mut self, up: bool) {
        self.said.is(up);
        if self.said.notice().is_some() {
            self.answers.push_back(indicate(if up { CONNECTED } else { DISCONNECTED }));
            self.waits = true;
        }
    }

    /// RESPONSE_AVAILABLE, once for what the cable did.
    fn notice(&mut self) -> Option<Vec<u8>> {
        core::mem::take(&mut self.waits).then(|| vec![1, 0, 0, 0, 0, 0, 0, 0])
    }

    fn sent(&mut self, t: &[u8]) -> Vec<u8> {
        qemu_takes(t).0.expect("a whole packet message")
    }

    fn received(&mut self, frame: &[u8]) -> Vec<u8> {
        packet(frame)
    }
}
