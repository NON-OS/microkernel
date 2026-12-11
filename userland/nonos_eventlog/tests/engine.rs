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
//! The engine wave and replay records round-trip, and a replay record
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
