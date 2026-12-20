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

//! A transmitter whose highest swing is 2, as every Skylake DisplayPort
//! buffer is, is never driven past it: the sink is told its maximum is
//! reached there, a request for more is held to it, and a sink that needs
//! more fails the attempt instead of driving the entry HDMI uses.

use super::dp_train_tests::go;
use crate::dp::lane::Drive;
use crate::dp::train::TrainError;
use crate::model::sink::sink;

#[test]
fn the_swing_is_held_to_the_transmitter_and_flagged_at_its_top() {
    assert_eq!(Drive { swing: 3, pre: 2 }.legal_to(2), Drive { swing: 2, pre: 1 });
    assert_eq!(Drive { swing: 1, pre: 3 }.legal_to(2), Drive { swing: 1, pre: 2 });
    assert_eq!(Drive { swing: 2, pre: 1 }.lane_set_to(2), 2 | (1 << 2) | (1 << 3) | (1 << 5));
    assert_eq!(Drive { swing: 2, pre: 0 }.lane_set_to(3), 2, "swing 2 is no top for a full buffer");
    assert_eq!(Drive { swing: 3, pre: 0 }.lane_set_to(3), Drive { swing: 3, pre: 0 }.lane_set());
}

#[test]
fn a_sink_content_with_swing_two_trains_and_hears_the_top_was_reached() {
    let s = sink(vec![]);
    {
        let mut st = s.borrow_mut();
        st.max_swing = 2;
        (st.cr_needs, st.eq_needs) = (Drive { swing: 2, pre: 0 }, Drive { swing: 2, pre: 1 });
    }
    let t = go(&s, (8100, 4)).expect("trained");
    assert_eq!(t.drive, Drive { swing: 2, pre: 1 });
    let st = s.borrow();
    assert_eq!(st.dpcd[0x103] & (1 << 2), 1 << 2, "max swing reached not said at 2");
    assert_eq!(st.driven_swing, 2);
}

#[test]
fn a_sink_needing_swing_three_for_lock_fails_without_it() {
    let s = sink(vec![]);
    {
        let mut st = s.borrow_mut();
        st.max_swing = 2;
        st.cr_needs = Drive { swing: 3, pre: 0 };
    }
    assert_eq!(go(&s, (8100, 4)), Err(TrainError::Failed));
    assert_eq!(s.borrow().driven_swing, 2, "a swing past the buffer's was driven");
}

#[test]
fn a_sink_asking_swing_three_to_equalise_is_held_to_two() {
    let s = sink(vec![]);
    {
        let mut st = s.borrow_mut();
        st.max_swing = 2;
        st.eq_needs = Drive { swing: 3, pre: 0 };
    }
    assert_eq!(go(&s, (8100, 4)), Err(TrainError::Failed));
    assert_eq!(s.borrow().driven_swing, 2);
}

#[test]
fn a_full_buffer_still_reaches_swing_three() {
    let s = sink(vec![]);
    s.borrow_mut().cr_needs = Drive { swing: 3, pre: 0 };
    s.borrow_mut().eq_needs = Drive { swing: 3, pre: 0 };
    assert_eq!(go(&s, (8100, 4)).map(|t| t.drive), Ok(Drive { swing: 3, pre: 0 }));
}
