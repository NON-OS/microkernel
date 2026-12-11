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

//! The records of Tide fold into the turbines of the power plant.

use nonos_city::world::SESSIONS_KEPT;
use nonos_city::City;
use nonos_eventlog::*;

fn agent(session: u64, state: u8) -> Event<'static> {
    let e = EngineAgent {
        wave: 9,
        session,
        request: 1,
        produced: 40,
        last_wave: 9,
        tokens_per_s_milli: 12_500,
        priority: 1,
        state,
    };
    Event::EngineAgent(e)
}

#[test]
fn waves_count_and_add_their_tokens() {
    let mut c = City::new();
    c.apply_event(5, &Event::EngineWave(EngineWave { wave: 3, sessions: 2, rows: 2, tokens: 64 }));
    c.apply_event(6, &Event::EngineWave(EngineWave { wave: 4, sessions: 2, rows: 2, tokens: 61 }));
    let tide = &c.power.tide;
    assert_eq!((tide.waves, tide.tokens, tide.last_wave, tide.t_ms), (2, 125, 4, 6));
}

#[test]
fn the_jury_rate_is_matched_over_replayed() {
    let mut c = City::new();
    for matched in [true, true, false] {
        let r = EngineReplay {
            record: [7; 32],
            cpu_class: 1,
            kernel_set: 2,
            tokens: 30,
            matched,
            first_diverging: if matched { 0 } else { 12 },
        };
        c.apply_event(1, &Event::EngineReplay(r));
    }
    assert_eq!((c.power.tide.replayed, c.power.tide.matched), (3, 2));
}

#[test]
fn a_session_is_kept_as_last_seen_and_the_oldest_gives_way() {
    let mut c = City::new();
    c.apply_event(1, &agent(42, 1));
    c.apply_event(2, &agent(42, 2));
    assert_eq!(c.power.tide.sessions[&42].state, 2);
    for s in 0..SESSIONS_KEPT as u64 {
        c.apply_event(10 + s, &agent(1_000 + s, 1));
    }
    assert_eq!(c.power.tide.sessions.len(), SESSIONS_KEPT);
    assert!(!c.power.tide.sessions.contains_key(&42), "the oldest session gave way");
}
