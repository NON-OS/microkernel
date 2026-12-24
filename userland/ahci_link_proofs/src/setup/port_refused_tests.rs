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

//! A port coming up on a machine with too little memory free: the kernel
//! refuses one of its four grants, first to last. The port is not brought
//! up, nothing panics, its engines are not left running, and the port's
//! line is preceded by one plain line saying the memory was refused and
//! the disk on it is not used. A grant shorter than asked is given back
//! at once and taken as refused, the same way. A port that comes up says
//! no such line.

use nonos_libc::{grant_short, live_dma, refuse_after, said, Call};

use super::open::open;
use super::open_tests::AHCI;
use super::port_refused::{say_refused, REFUSED};
use crate::engine::init::init_port;
use crate::engine::region::E_GRANT_SHORT;
use crate::error::AhciError;
use crate::model::HbaRig;

fn refused_lines() -> usize {
    let words = core::str::from_utf8(REFUSED).unwrap();
    said().iter().filter(|l| l.contains(words)).count()
}

#[test]
fn a_refusal_at_each_of_a_ports_grants_leaves_it_down_with_one_plain_line() {
    for granted in 0..4u32 {
        std::thread::spawn(move || {
            let rig = HbaRig::left_armed();
            let opened = open(AHCI).expect("the controller opens");
            refuse_after(Call::DmaMap, granted);
            let up = init_port(AHCI.device_id, opened.epoch, opened.regs, opened.info.cap, 0);
            assert!(matches!(up, Err(AhciError::BrokerCallFailed(_))), "after {granted}");
            assert_eq!(rig.hba().engines().running, 0, "after {granted}: an engine runs");
            say_refused(0, &up);
            assert_eq!(refused_lines(), 1, "after {granted}: {:?}", said());
            let line = said().into_iter().find(|l| l.contains("refused the memory")).unwrap();
            assert!(line.starts_with("[ahci] port 0: the kernel refused"), "{line}");
            assert!(line.len() < 160, "a line is cut at 160 bytes");
        })
        .join()
        .expect("no panic");
    }
}

#[test]
fn a_grant_shorter_than_asked_goes_back_and_the_port_stays_down() {
    std::thread::spawn(|| {
        let rig = HbaRig::left_armed();
        let opened = open(AHCI).expect("the controller opens");
        let kept = live_dma().len();
        grant_short(512);
        let up = init_port(AHCI.device_id, opened.epoch, opened.regs, opened.info.cap, 0);
        grant_short(0);
        assert!(matches!(up, Err(AhciError::BrokerCallFailed(E_GRANT_SHORT))), "{:?}", up.is_ok());
        assert_eq!(live_dma().len(), kept, "the short grant was kept");
        assert_eq!(rig.hba().engines().running, 0, "an engine runs");
        say_refused(0, &up);
        assert_eq!(refused_lines(), 1, "{:?}", said());
    })
    .join()
    .expect("no panic");
}

#[test]
fn a_port_that_comes_up_says_no_such_line() {
    let _rig = HbaRig::left_armed();
    let opened = open(AHCI).expect("the controller opens");
    let up = init_port(AHCI.device_id, opened.epoch, opened.regs, opened.info.cap, 0);
    assert!(up.is_ok());
    say_refused(0, &up);
    assert_eq!(refused_lines(), 0, "{:?}", said());
}

#[test]
fn the_port_line_says_it_first() {
    let say_port = include_str!("../../../capsule_driver_ahci/src/setup/say_port.rs");
    let first = say_port.find("super::port_refused::say_refused(index, up);").expect("called");
    assert!(first < say_port.find("line.text(b\"port \")").expect("the port's line"));
}
