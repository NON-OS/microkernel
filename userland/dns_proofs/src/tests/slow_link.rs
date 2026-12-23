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

//! Lookups over a lossy link with 500 ms each way, timed on the host.

use crate::upstream::{answer, fresh, queries, resolve_a, script, set_round_trip};

const IP: [u8; 4] = [192, 0, 2, 80];
const LOOKUPS: usize = 400;

/// A seeded coin: whether one datagram is lost, `loss` in a hundred.
fn coin(state: &mut u64, loss: u64) -> bool {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state % 100 < loss
}

/// Answered lookups, queries sent and the slowest answer, in ms.
fn run(loss: u64) -> (usize, usize, i64) {
    let _g = fresh();
    set_round_trip(1_000);
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    script(move |q| {
        let query_lost = coin(&mut seed, loss);
        let reply_lost = coin(&mut seed, loss);
        if query_lost || reply_lost {
            Vec::new()
        } else {
            vec![crate::upstream::Datagram::from_server(answer(q, IP, 60))]
        }
    });
    let (mut answered, mut slowest) = (0, 0);
    for i in 0..LOOKUPS {
        let t0 = nonos_libc::mk_time_millis();
        if resolve_a(&format!("h{i}.example.com")) == (0, Some(IP)) {
            answered += 1;
            slowest = slowest.max(nonos_libc::mk_time_millis() - t0);
        }
        // What came back after the lookup ended is drained by the next one.
        nonos_libc::advance(2_000);
    }
    (answered, queries(), slowest)
}

#[test]
fn lookups_over_a_lossy_link_500_ms_each_way() {
    for loss in [0u64, 10, 30] {
        let (answered, sent, slowest) = run(loss);
        println!(
            "loss {loss:>2}%, 500 ms each way: {answered}/{LOOKUPS} answered, {:.1} queries each, slowest {slowest} ms",
            sent as f64 / LOOKUPS as f64
        );
    }
}
