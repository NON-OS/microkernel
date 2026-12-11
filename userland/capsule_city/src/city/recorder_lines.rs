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
//! What the flight recorder did, said on the serial line, so a booted
//! development image can be checked from outside (tools/nonos-city-gate
//! --recorder): where the playhead stands after a seek, the fork cut and its
//! parent kept, the recordings listed, and on opening a recording of the live
//! log whether its replay from disk is the very city the live tape holds at
//! the same record. Every call is empty without `city-recorder`.

#[cfg(feature = "city-recorder")]
mod on {
    use alloc::format;
    use alloc::string::String;

    use nonos_city::recorder::Bounds;
    use nonos_eventlog::{LogHeader, LogReader};
    use nonos_libc::debug::mk_debug;

    use crate::city::app::CityApp;
    use crate::city::recordings::Replay;

    fn say(what: &str) {
        let line = format!("[CITY-REC] {what}\n");
        mk_debug(line.as_ptr(), line.len());
    }

    fn id_of(log: &[u8]) -> Option<[u8; 16]> {
        LogHeader::decode(log).ok().map(|h| h.log_id)
    }

    fn hex(id: Option<[u8; 16]>) -> String {
        match id {
            Some(id) => id.iter().map(|b| format!("{b:02x}")).collect(),
            None => String::from("unreadable"),
        }
    }

    /// The playhead was moved: the moment it shows within `b`.
    pub fn moved(at: u64, b: Bounds, replaying: bool) {
        let on = if replaying { "replay" } else { "live" };
        say(&format!("{on} playhead at {at} ms of {}..{}", b.first, b.end));
    }

    /// A fork was cut: the log it goes on in, the one it was cut from, and
    /// whether that parent was kept on disk.
    pub fn forked(app: &CityApp, parent: &[u8], kept: Result<(), &'static str>) {
        let (fork, from) = (hex(id_of(app.log.bytes())), hex(id_of(parent)));
        let kept = kept.err().unwrap_or("kept");
        let records = app.tape.head().records;
        say(&format!("fork {fork} cut from {from} at record {records}, parent {kept}"));
    }

    /// The recordings listed, in the order the list shows them.
    pub fn listed(names: &[String]) {
        say(&format!("recordings {}", names.join(" ")));
    }

    /// A recording was opened. When its last log is the live log, the live
    /// tape at the record the file ends on must be the city replayed from it.
    pub fn opened(app: &CityApp, replay: &Replay) {
        let Some(last) = replay.logs.last() else { return };
        let (logs, records) = (replay.logs.len(), replay.tape.head().records);
        let head = format!("replay {}: {logs} logs, {records} records", replay.name);
        let saved = LogReader::new(last).map(|r| r.count() as u64).unwrap_or(0);
        if id_of(last) != id_of(app.log.bytes()) || saved == 0 {
            return say(&format!("{head}, not the live log"));
        }
        let live = app.tape.at_record(app.log.bytes(), saved - 1);
        let same = if &live == replay.tape.head() { "yes" } else { "no" };
        say(&format!("{head}, the live log's first {saved}: same city {same}"));
    }
}

#[cfg(not(feature = "city-recorder"))]
mod on {
    use alloc::string::String;

    use nonos_city::recorder::Bounds;

    use crate::city::app::CityApp;
    use crate::city::recordings::Replay;

    pub fn moved(_at: u64, _b: Bounds, _replaying: bool) {}

    pub fn forked(_app: &CityApp, _parent: &[u8], _kept: Result<(), &'static str>) {}

    pub fn listed(_names: &[String]) {}

    pub fn opened(_app: &CityApp, _replay: &Replay) {}
}

pub use on::{forked, listed, moved, opened};
