// NONOS Operating System (AGPL-3.0-or-later)
//! The five adapters: each shipped driver in its shipped loop, and the
//! model of the device it drives, with the framing the device uses.

mod asix;
mod ecm;
mod ncm;
mod realtek;
mod rndis;

use nonos_usbnet::mock::Call;

/// A modelled adapter in the port.
pub trait Adapter {
    /// A control request on endpoint 0, descriptors included.
    fn control(&mut self, call: &Call) -> Result<Vec<u8>, i32>;
    /// The cable as it is now; called before every request.
    fn carrier(&mut self, up: bool);
    /// What the interrupt endpoint has to say.
    fn notice(&mut self) -> Option<Vec<u8>>;
    /// The frame in a bulk OUT transfer.
    fn sent(&mut self, transfer: &[u8]) -> Vec<u8>;
    /// The bulk IN transfer for a frame from the wire.
    fn received(&mut self, frame: &[u8]) -> Vec<u8>;
}

pub struct Kind {
    /// The name net.core looks the driver up by.
    pub service: &'static str,
    pub run: fn(),
    pub plug: fn() -> Box<dyn Adapter>,
}

pub static KINDS: [(&str, Kind); 5] = [
    ("rtl8153", realtek::KIND),
    ("ax88179", asix::KIND),
    ("ncm", ncm::KIND),
    ("ecm", ecm::KIND),
    ("rndis", rndis::KIND),
];

pub fn kind(name: &str) -> &'static Kind {
    &KINDS.iter().find(|(n, _)| *n == name).expect("a modelled adapter").1
}

/// CDC NETWORK_CONNECTION for interface 0, said once per change.
#[derive(Default)]
pub struct Connection {
    up: Option<bool>,
    unsaid: bool,
}

impl Connection {
    pub fn is(&mut self, up: bool) {
        self.unsaid |= self.up != Some(up);
        self.up = Some(up);
    }

    pub fn notice(&mut self) -> Option<Vec<u8>> {
        let up = self.up.filter(|_| core::mem::take(&mut self.unsaid))?;
        Some(vec![0xA1, 0x00, up as u8, 0, 0, 0, 0, 0])
    }
}
