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
//! Two cities and the mixnet between them, for the tests of the Agora.

use city_agora::{Address, Agora, Note, Own, Send};
use nonos_eventlog::{Edit, Event, LogHeader, LogWriter};

pub fn address(n: u8) -> Address {
    Address { identity: [n; 32], encryption: [n + 1; 32], gateway: [n + 2; 32] }
}

pub fn city_log(id: u8, n: u32) -> LogWriter {
    let mut w = LogWriter::new(LogHeader { log_id: [id; 16], start_ms: 0 });
    for i in 0..n {
        let path = format!("src/f{i}.rs");
        w.append(
            i as u64,
            &Event::Edit(Edit { task: 1, agent: 1, added: 3, removed: 0, size: 1, path: &path }),
        )
        .unwrap();
    }
    w.seal().unwrap();
    w
}

/// Carries frames between `a` and `b` until neither has more to say,
/// scrambling each round; every note written, by city.
pub fn run(
    a: &mut Agora,
    la: &LogWriter,
    b: &mut Agora,
    lb: &LogWriter,
    first: Vec<Send>,
) -> (Vec<Note>, Vec<Note>) {
    let id = |l: &LogWriter| LogHeader::decode(l.bytes()).unwrap().log_id;
    let (ida, idb) = (id(la), id(lb));
    let mut queue = first;
    let (mut na, mut nb) = (Vec::new(), Vec::new());
    let mut rounds = 0;
    while !queue.is_empty() {
        rounds += 1;
        assert!(rounds < 500, "the cities never stopped talking");
        let n = queue.len();
        for i in 0..n {
            queue.swap(i, (i * 5 + rounds) % n);
        }
        let mut next = Vec::new();
        for (to, frame) in queue.drain(..) {
            let bytes = frame.encode().unwrap();
            let (agora, log, id, notes) = if Some(to) == b.me {
                (&mut *b, lb, idb, &mut nb)
            } else {
                (&mut *a, la, ida, &mut na)
            };
            let out = agora.on_message(
                &bytes,
                &Own { log_id: id, log: log.bytes(), records: log.len() },
                rounds as u64,
            );
            notes.extend(out.notes);
            next.extend(out.sends);
        }
        queue = next;
    }
    (na, nb)
}
