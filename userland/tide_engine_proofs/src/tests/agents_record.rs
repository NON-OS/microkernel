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
//! The engine per-agent record, `engine_agent`: its body reads back as it
//! was written, and nothing that is not one record reads at all.

use tide_engine::engine::agents::{Agent, State, AGENT_KIND};

#[test]
fn a_record_reads_back_as_written() {
    let a = Agent {
        wave: 42,
        session: 3,
        request: 30,
        produced: 7,
        last_wave: 41,
        tokens_per_s_milli: 1500,
        priority: 2,
        state: State::Asleep,
    };
    let b = a.body();
    assert_eq!((AGENT_KIND, b.len()), (0x0404, 42));
    assert_eq!(&b[..8], &42u64.to_le_bytes());
    assert_eq!(&b[8..16], &3u64.to_le_bytes());
    assert_eq!(&b[40..], &[2, 2], "priority, then state");
    assert_eq!(Agent::parse(&b), Some(a));
    for s in [State::Idle, State::Running] {
        assert_eq!(Agent::parse(&Agent { state: s, ..a }.body()), Some(Agent { state: s, ..a }));
    }
}

#[test]
fn nothing_but_one_record_reads() {
    let b = Agent {
        wave: 1,
        session: 1,
        request: 0,
        produced: 0,
        last_wave: 0,
        tokens_per_s_milli: 0,
        priority: 1,
        state: State::Idle,
    }
    .body();
    assert_eq!(Agent::parse(&b[..41]), None, "cut");
    assert_eq!(Agent::parse(&[b.clone(), vec![0]].concat()), None, "a byte too many");
    let mut state = b.clone();
    state[41] = 3;
    assert_eq!(Agent::parse(&state), None, "no such state");
    let mut priority = b.clone();
    priority[40] = 3;
    assert_eq!(Agent::parse(&priority), None, "no such priority");
}
