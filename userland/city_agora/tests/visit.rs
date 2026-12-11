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
//! Visits: the answers of a host, laid by a visitor in whatever order the mixnet
//! delivers them and asked for again from where it stands, rebuild the log
//! byte for byte, and what the visitor may draw is exactly what the log
//! seals prove. A closed log is refused; a changed byte fails the visit; a
//! part for another log or one behind is dropped.

use city_agora::*;
use nonos_eventlog::*;

fn host_log(n: u32) -> LogWriter {
    let mut w = LogWriter::new(LogHeader { log_id: [8; 16], start_ms: 0 });
    for i in 0..n {
        let path = format!("src/m{}/f{i}.rs", i % 5);
        w.append(
            i as u64,
            &Event::Edit(Edit { task: 1, agent: 2, added: 9, removed: 0, size: 1, path: &path }),
        )
        .unwrap();
    }
    w.seal().unwrap();
    w
}

/// Delivers `frames` in a scrambled order, as a mixnet may.
fn scrambled(mut frames: Vec<Frame>, seed: usize) -> Vec<Frame> {
    let n = frames.len();
    for i in 0..n {
        frames.swap(i, (i * 7 + seed) % n);
    }
    frames
}

fn visit_all(host: &LogWriter, seed: usize) -> Visit {
    let mut v = Visit::new([8; 16]);
    for round in 0..200 {
        if v.complete() {
            break;
        }
        for f in scrambled(answer([8; 16], host.bytes(), v.wanted(), true, round), seed) {
            if let Body::VisitPart { log_id, offset, total, data } = f.body {
                v.take(log_id, offset, total, &data).unwrap();
            }
        }
    }
    v
}

#[test]
fn a_visit_rebuilds_the_log_and_proves_it_by_its_seals() {
    let host = host_log(2000);
    for seed in [0, 3, 11] {
        let v = visit_all(&host, seed);
        assert_eq!(v.bytes, host.bytes(), "seed {seed}");
        assert_eq!(v.proven(), host.bytes());
        assert_eq!(v.proven_records(), host.len());
    }
}

#[test]
fn an_unsealed_tail_is_held_but_not_drawn() {
    let mut host = host_log(300);
    let sealed = host.bytes().len();
    host.append(
        999,
        &Event::Edit(Edit { task: 1, agent: 2, added: 1, removed: 0, size: 1, path: "late.rs" }),
    )
    .unwrap();
    let v = visit_all(&host, 1);
    assert_eq!(v.bytes.len(), host.bytes().len());
    assert_eq!(v.proven().len(), sealed);
}

#[test]
fn closed_logs_changed_bytes_and_strays() {
    let host = host_log(100);
    assert_eq!(
        answer([8; 16], host.bytes(), 0, false, 5),
        vec![Frame { request: 5, body: Body::VisitRefused { log_id: [8; 16] } }]
    );
    let mut bad = host.bytes().to_vec();
    bad[HEADER_LEN + 30] ^= 1;
    let mut v = Visit::new([8; 16]);
    let mut failed = false;
    for f in answer([8; 16], &bad, 0, true, 1) {
        if let Body::VisitPart { log_id, offset, total, data } = f.body {
            failed |= v.take(log_id, offset, total, &data).is_err();
        }
    }
    assert!(failed, "a changed byte fails the visit");
    let mut v = Visit::new([8; 16]);
    v.take([1; 16], 0, 10, b"elsewhere").unwrap();
    v.take([8; 16], 0, 10, &host.bytes()[..10]).unwrap();
    v.take([8; 16], 0, 10, b"again").unwrap();
    assert_eq!(v.bytes, &host.bytes()[..10], "a stray and a repeat are dropped");
}
