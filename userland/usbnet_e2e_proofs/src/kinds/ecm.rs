// NONOS Operating System (AGPL-3.0-or-later)
//! A CDC ECM device, the usb-net of QEMU by its descriptors: a frame is a
//! transfer, both ways.

use nonos_usbnet::mock::{descriptors, Call};
use nonos_usbnet::qemu_usb_net::{CONFIG_ECM, CONFIG_RNDIS, DEVICE, MAC_STRING};
use nonos_usbnet::xhci::XhciBus;

use super::{Adapter, Connection, Kind};
use crate::ecm;

const SERVICE: &str = "driver.cdc_ecm0";

pub const KIND: Kind = Kind {
    service: SERVICE,
    run: || nonos_usbnet::run::run(b"cdc-ecm", SERVICE, ecm::bind::<XhciBus>),
    plug: || Box::new(Ecm(Connection::default())),
};

struct Ecm(Connection);

impl Adapter for Ecm {
    fn control(&mut self, call: &Call) -> Result<Vec<u8>, i32> {
        let configs: [&[u8]; 2] = [&CONFIG_RNDIS, &CONFIG_ECM];
        Ok(descriptors(call, &DEVICE, &configs, &[(3, &MAC_STRING)]).unwrap_or_default())
    }

    fn carrier(&mut self, up: bool) {
        self.0.is(up);
    }

    fn notice(&mut self) -> Option<Vec<u8>> {
        self.0.notice()
    }

    fn sent(&mut self, t: &[u8]) -> Vec<u8> {
        t.to_vec()
    }

    fn received(&mut self, frame: &[u8]) -> Vec<u8> {
        frame.to_vec()
    }
}
