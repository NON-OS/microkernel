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
//! The engine wave, replay and agent records round-trip, and a replay record
//! whose verdict contradicts itself is refused: matched with an earlier
//! divergence, unmatched with none, or a divergence past the output.

use nonos_eventlog::*;

fn replay(matched: bool, first_diverging: u32) -> EngineReplay {
    EngineReplay {
        record: [9; 32],
        cpu_class: 2,
        kernel_set: 1,
        tokens: 24,
        matched,
        first_diverging,
    }
}

/// The event decoded back from its own body; the bodies here own no text,
/// so the decoded event is compared by its debug form.
fn round_trip(e: Event<'_>) -> Result<String, LogError> {
    let mut body = Vec::new();
    e.encode_body(&mut body)?;
    Event::decode(e.kind_number(), &body).map(|back| format!("{back:?}"))
}

#[test]
fn wave_and_replay_records() {
    let w = Event::EngineWave(EngineWave { wave: u64::MAX, sessions: 1, rows: 9, tokens: 1 });
    assert_eq!(round_trip(w), Ok(format!("{w:?}")));
    for (matched, at) in [(true, 24), (false, 0), (false, 23)] {
        let r = Event::EngineReplay(replay(matched, at));
        assert_eq!(round_trip(r), Ok(format!("{r:?}")), "{matched} {at}");
    }
    for (matched, at) in [(true, 3), (false, 24), (false, 25), (true, 25)] {
        assert_eq!(
            round_trip(Event::EngineReplay(replay(matched, at))),
            Err(LogError::BadValue),
            "{matched} {at}"
        );
    }
}

#[test]
fn agent_records_round_trip_and_refuse_what_is_out_of_range() {
    let a = EngineAgent {
        wave: 7,
        session: 3,
        request: 9,
        produced: 5,
        last_wave: 6,
        tokens_per_s_milli: 833,
        priority: 0,
        state: 2,
    };
    let e = Event::EngineAgent(a);
    assert_eq!(round_trip(e), Ok(format!("{e:?}")));
    for bad in [EngineAgent { priority: 3, ..a }, EngineAgent { state: 3, ..a }] {
        assert_eq!(round_trip(Event::EngineAgent(bad)), Err(LogError::BadValue));
    }
    // engine.tide writes the fields in this order (tide_engine::engine::agents).
    let mut body = Vec::new();
    for v in [7u64, 3, 9] {
        body.extend_from_slice(&v.to_le_bytes());
    }
    body.extend_from_slice(&5u32.to_le_bytes());
    body.extend_from_slice(&6u64.to_le_bytes());
    body.extend_from_slice(&833u32.to_le_bytes());
    body.extend_from_slice(&[0, 2]);
    assert_eq!(Event::decode(0x0404, &body), Ok(e));
}
