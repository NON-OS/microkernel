// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! What an AX88179 sends on its status endpoint, of any length, read by the
//! driver ax/status.rs `link_hint` and by ax/watch.rs on the frame
//! the clock of the service, on a scripted chip bound with any interrupt
//! wMaxPacketSize and a PHY saying anything, or failing. Never a panic; a
//! report shorter than 8 bytes refused and counted; nothing polled or read
//! between looks; at most one packet of the endpoint taken a look; the PHY
//! read only when the watch documents it, so a report that says up, or one
//! refused, never moves the link; the link only from what the PHY says.

#![no_main]

use ax88179_proofs::ax::status::link_hint;
use ax88179_proofs::chip::{healthy, CONFIG, DEVICE};
use ax88179_proofs::harness::device_of;
use libfuzzer_sys::fuzz_target;
use nonos_usbnet::mock::{drawn, Call, MockBus};
use nonos_usbnet::{Bind, Nic};

/// Where the configuration of the chip holds the status endpoint
/// wMaxPacketSize.
const STATUS_MPS: usize = 22;
/// The longest report a step sends.
const BODY_MAX: usize = 12;

#[path = "ax88179_status_model.rs"]
mod ax88179_status_model;
use ax88179_status_model::*;

/// The PHY status reads (vendor request 2, PHY 3, register 11h) made since
/// the calls were last cleared, and every call made.
fn calls(bus: &MockBus) -> (usize, usize) {
    let calls = std::mem::take(&mut bus.0.borrow_mut().calls);
    let phy =
        |c: &&Call| matches!(c, Call::In(s, _) if (s.request, s.value, s.index) == (2, 3, 0x11));
    (calls.iter().filter(phy).count(), calls.len())
}

fuzz_target!(|data: &[u8]| {
    let Some((&[lo, hi], mut steps)) = data.split_first_chunk::<2>() else { return };
    let mut config = CONFIG.to_vec();
    config[STATUS_MPS..STATUS_MPS + 2].copy_from_slice(&[lo, hi]);
    let (bus, found, chip) = device_of(DEVICE, vec![config], healthy());
    let Bind::Ours(mut ax) = ax88179_proofs::ax::bind(bus.clone(), &found, drawn()) else {
        panic!("the chip is bound whatever its status endpoint says")
    };
    calls(&bus);
    let armed = armed_for(u16::from_le_bytes([lo, hi]));
    let mut model = Watch { looks: 0, link: ax.link_up(), bad: 0 };
    assert!(!model.link, "down until the PHY reports a link");

    for _ in 0..24 {
        let Some((&[ctl, p0, p1, blen], rest)) = steps.split_first_chunk::<4>() else { break };
        let (body, rest) = rest.split_at((usize::from(blen) % (BODY_MAX + 1)).min(rest.len()));
        steps = rest;
        assert_eq!(link_hint(body), hint(body), "{body:02x?}");

        for _ in 1..model.to_look() {
            model.looks += 1;
            assert_eq!(ax.tick(), Ok(()));
            assert_eq!(calls(&bus), (0, 0), "nothing asked of the chip between looks");
        }
        let sent = ctl & 1 == 0;
        if sent {
            bus.0.borrow_mut().notices.push_back(body.to_vec());
        }
        let phy = u16::from_le_bytes([p0, p1]);
        let fails = ctl & 2 != 0;
        (chip.borrow_mut().phy, chip.borrow_mut().phy_fails) = (phy, fails);
        model.looks += 1;
        let got = ax.tick();

        let waiting = bus.0.borrow_mut().notices.drain(..).count();
        assert_eq!(waiting, usize::from(sent && armed.is_none()), "one report a look, if polled");
        let report = armed.filter(|_| sent).map(|a| &body[..body.len().min(a)]);
        let reads = model.look(report, armed.is_some());
        assert_eq!(calls(&bus).0, usize::from(reads), "the PHY read only as documented");
        assert_eq!(got.is_err(), reads && fails, "only a PHY that fails fails the look");
        model.phy(Some(phy).filter(|_| reads && !fails));
        assert_eq!(ax.link_up(), model.link, "the link only from the PHY");
        assert_eq!(ax.counts.notices, model.bad, "every refused report counted");
    }
});
