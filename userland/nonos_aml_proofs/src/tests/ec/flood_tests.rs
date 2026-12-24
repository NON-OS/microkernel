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

//! F-103: an EC whose queries never end is drained at most 32 a call and
//! called a flood once past the storm bound; one a calm second never is.

use crate::ec::{drain, MAX_QUERIES};
use crate::ec_model::{EcModel, PORTS};
use crate::events::{Storms, RUNS, WINDOW_MS};

#[test]
fn a_query_flood_is_drained_in_bounded_steps_and_called_a_flood() {
    let (mut ec, mut storms) = (EcModel::new(0), Storms::default());
    ec.tricks.endless = true;
    let mut total = 0;
    let flooded = loop {
        let d = drain(&PORTS, &mut ec, &mut storms).unwrap();
        assert!(d.queries.len() <= MAX_QUERIES, "{}", d.queries.len());
        total += d.queries.len();
        if d.flooded {
            break true;
        }
        assert!(total <= RUNS as usize, "the bound holds");
    };
    assert!(flooded && total == RUNS as usize);
    let (mut calm, mut storms) = (EcModel::new(0), Storms::default());
    calm.tricks.endless = true;
    for second in 0..20 {
        calm.tricks.now = second * WINDOW_MS;
        assert!(!drain(&PORTS, &mut calm, &mut storms).unwrap().flooded, "32 a second is calm");
    }
}

/// A burst past one call's 32 is not left in the EC: the call says more
/// is pending, the next takes the rest in order, and a burst of exactly 32
/// or fewer asks for nothing more.
#[test]
fn a_burst_past_one_call_is_said_and_taken_by_the_next() {
    for n in [0usize, 1, 31, 32, 33, 40, 64, 65] {
        let (mut ec, mut storms) = (EcModel::new(0), Storms::default());
        ec.events.extend((0..n).map(|i| (i % 250 + 1) as u8));
        let mut got = Vec::new();
        let mut calls = 0;
        loop {
            let d = drain(&PORTS, &mut ec, &mut storms).unwrap();
            assert!(!d.flooded, "{n}: a burst under the bound is no flood");
            got.extend(d.queries);
            calls += 1;
            if !d.more {
                break;
            }
            assert!(calls < 10, "{n}: more never ends");
        }
        let want: Vec<u8> = (0..n).map(|i| (i % 250 + 1) as u8).collect();
        assert_eq!(got, want, "{n}: every event, in order, none dropped");
        assert_eq!(calls, n.div_ceil(MAX_QUERIES).max(1), "{n}: one call per 32");
    }
}
