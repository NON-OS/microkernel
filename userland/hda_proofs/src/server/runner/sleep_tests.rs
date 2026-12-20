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

//! The driver's half of a sleep against the simulated controller: `suspend`
//! leaves it stopped, in reset and off the bus with every grant kept, and
//! `resume` brings it back from a Command word a sleep cleared, a hundred
//! times over, each time mastering only once the controller is out of reset
//! with its verb rings stopped, after which a stream starts. A codec that
//! stopped answering is put right the same way, under a playing stream.

use std::sync::Arc;

use nonos_libc::MK_PCI_CMD_MEMORY_SPACE as MEMORY;
use nonos_libc::{calls, command, logged, mk_pci_config_write, watch};
use nonos_libc::{MK_PCI_CFG_COMMAND, MK_PCI_CMD_BUS_MASTER as MASTER};

use super::codec_reset::codec_reset;
use super::refill::Refill;
use super::serving::playing;
use super::stream::Stream;
use crate::audio::PcmQueue;
use crate::constants::{CORBCTL, CORBCTL_RUN, CORBLBASE, GCTL, GCTL_CRST, RIRBLBASE};
use crate::server::handlers::stream::start;
use crate::setup::{resume, suspend};

/// GCTL and CORBCTL as the driver last wrote them, read at every broker call.
fn watching(bar: &Arc<nonos_devmodel::FakeBar>) {
    let bar = Arc::clone(bar);
    watch(move || vec![bar.wrote32(GCTL as usize), bar.wrote8(CORBCTL as usize) as u32]);
}

/// Every broker call from `from` on that turned Bus Master on, held to find
/// the controller out of reset with its command ring stopped.
fn mastered_out_of_reset(from: usize) -> usize {
    let on = calls()[from..]
        .iter()
        .filter(|c| c.name == "pci_config_update" && c.arg as u16 & MASTER != 0)
        .inspect(|c| {
            assert_ne!(c.regs[0] & GCTL_CRST, 0, "Bus Master on in reset: {c:?}");
            assert_eq!(c.regs[1] & CORBCTL_RUN as u32, 0, "Bus Master on under a ring: {c:?}");
        })
        .count();
    on
}

#[test]
fn a_suspended_controller_is_stopped_in_reset_and_off_the_bus_with_its_grants_kept() {
    let p = playing();
    let from = calls().len();
    assert!(suspend(&p.d).is_ok());
    let bar = &p.b.sim.bar;
    assert_eq!(bar.wrote32(GCTL as usize) & GCTL_CRST, 0, "held in reset");
    assert_eq!(bar.wrote8(CORBCTL as usize) & CORBCTL_RUN, 0, "the command ring stopped");
    assert_eq!(command() & (MEMORY | MASTER), MEMORY, "off the bus, registers still decoded");
    let gives_back =
        |c: &&nonos_libc::Call| c.name.ends_with("unmap") || c.name.ends_with("release");
    let gone = calls()[from..].iter().filter(gives_back).count();
    assert_eq!(gone, 0, "nothing went back: {:?}", &calls()[from..]);
}

#[test]
fn a_hundred_sleeps_each_come_back_with_their_rings_and_a_stream_starts() {
    let mut p = playing();
    watching(&p.b.sim.bar);
    for n in 0..100 {
        assert!(suspend(&p.d).is_ok(), "sleep {n}");
        // The sleep: the controller lost its Command word.
        let _ = mk_pci_config_write(0, 0, MK_PCI_CFG_COMMAND, 0);
        let (from, asked) = (calls().len(), p.b.sim.sent().len());
        assert!(resume(&mut p.d).is_ok(), "wake {n}");
        assert_eq!(mastered_out_of_reset(from), 1, "wake {n} turned Bus Master on once");
        let bar = &p.b.sim.bar;
        assert_ne!(bar.wrote32(GCTL as usize) & GCTL_CRST, 0, "wake {n} out of reset");
        assert_eq!(bar.wrote32(CORBLBASE as usize), p.d.corb.device_addr as u32, "wake {n}");
        assert_eq!(bar.wrote32(RIRBLBASE as usize), p.d.rirb.device_addr as u32, "wake {n}");
        assert_eq!(command() & (MEMORY | MASTER), MEMORY | MASTER, "wake {n} on the bus");
        assert!(p.b.sim.sent().len() > asked, "wake {n} programmed the codec again");
    }
    let mut running = false;
    assert!(start(&mut p.d, &mut running) && running, "a stream starts after the last wake");
}

#[test]
fn a_codec_lost_under_a_playing_stream_is_reset_and_the_stream_plays_on() {
    let mut p = playing();
    let rf = Refill::new(p.d.posbuf_va.is_some());
    let mut st = Stream { played: false, running: false, q: PcmQueue::new(), rf };
    assert!(start(&mut p.d, &mut st.running));
    let from = logged().len();
    codec_reset(&mut p.d, &mut st);
    assert!(st.running && !st.played, "the stream plays again, its tone not yet heard");
    let said = &logged()[from..];
    let line = "[HDA] codec stopped answering; controller reset: done";
    assert!(said.iter().any(|l| l.starts_with(line)), "{said:?}");
}
