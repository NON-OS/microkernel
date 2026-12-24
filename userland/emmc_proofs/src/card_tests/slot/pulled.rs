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

//! A card pulled out of a removable slot in the middle of a write, and a
//! card in its slot that stops answering. The pulled write is answered no
//! medium at once, with a line saying the card was taken out and the
//! write did not land beside the one naming the removal, and every request
//! after it is refused as no medium. A card that does not answer in time
//! is said in plain words for each request given up, and stays served.

use super::removable::empty;
use crate::emmc::error::EmmcError;
use crate::model::sd::SdCfg;

const PULLED: &str = "the card was taken out; the write did not land";
const SLOW: &str = "the card did not answer in time; the write was given up";

#[test]
fn a_card_pulled_mid_write_is_answered_no_medium_and_said() {
    let mut cut = 0;
    for k in 1..=3 {
        let (rig, mut slot) = empty();
        rig.sim.borrow_mut().put_sd(SdCfg::default());
        slot.describe();
        rig.sim.borrow_mut().cfg.take_at_cmd = Some(rig.cmds().len() + k);
        let block = vec![0x5a; 512];
        let r = slot.data_disk().expect("served").write(0, 1, &block);
        let Err(e) = r else { continue };
        cut += 1;
        assert_eq!(slot.failed(e, b"write"), EmmcError::NoMedium, "pulled at command {k}");
        assert!(rig.logged(PULLED), "pulled at command {k}: {:?}", rig.logs());
        assert!(rig.logged("card removed"), "pulled at command {k}");
        assert_eq!(slot.data_disk().err(), Some(EmmcError::NoMedium), "pulled at command {k}");
        assert!(!slot.describe().present, "pulled at command {k}");
    }
    assert!(cut > 0, "no pull landed inside the write");
}

#[test]
fn a_card_in_its_slot_that_did_not_answer_is_said_and_stays_served() {
    let (rig, mut slot) = empty();
    rig.sim.borrow_mut().put_sd(SdCfg::default());
    slot.describe();
    let e = slot.failed(EmmcError::CmdTimeout(25), b"write");
    assert_eq!(e, EmmcError::CmdTimeout(25), "still in its slot: a timeout");
    assert!(rig.logged(SLOW), "{:?}", rig.logs());
    assert!(slot.data_disk().is_ok(), "the card stays served");
}

#[test]
fn a_failure_with_the_card_in_says_nothing_of_a_removal() {
    let (rig, mut slot) = empty();
    rig.sim.borrow_mut().put_sd(SdCfg::default());
    slot.describe();
    let e = slot.failed(EmmcError::OutOfRange, b"write");
    assert_eq!(e, EmmcError::OutOfRange);
    assert!(!rig.logged(PULLED) && !rig.logged(SLOW), "{:?}", rig.logs());
}
