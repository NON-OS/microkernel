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
//! The checker reads a log arriving in pieces as a reader reads it whole:
//! fed any cut of a log, it proves exactly the prefix through the last seal
//! within the cut. A changed byte is never inside what is proven: the log
//! fails and stays failed, or, where the change unmade a seal, less of it
//! is proven.

mod common;

use nonos_eventlog::*;

fn sealed_log(n: u64) -> LogWriter {
    let events = common::every_kind();
    let mut w = LogWriter::new(common::HEADER);
    for i in 0..n {
        w.append(i, &events[i as usize % events.len()]).unwrap();
    }
    w.seal().unwrap();
    w
}

/// Where the last seal within `cut` ends, by a whole read of it.
fn last_seal_end(cut: &[u8]) -> (usize, u64) {
    let mut at = HEADER_LEN;
    let mut proven = (0, 0);
    let Ok(reader) = LogReader::new(cut) else { return proven };
    for r in reader.take_while(Result::is_ok).map(Result::unwrap) {
        at += RECORD_HEAD_LEN + r.head.len as usize;
        if matches!(r.event().unwrap(), Event::Seal(_)) {
            proven = (at, r.head.seq + 1);
        }
    }
    proven
}

#[test]
fn pieces_prove_what_a_whole_read_proves() {
    let w = sealed_log(SEAL_EVERY * 2 + 40);
    let bytes = w.bytes();
    for step in [1usize, 7, 333, 980, 4096] {
        let mut c = Checker::new();
        let mut cut = 0;
        while cut < bytes.len() {
            cut = (cut + step).min(bytes.len());
            let got = c.feed(&bytes[..cut]).unwrap();
            // The whole read is the slow side: check every cut near the
            // start, then one in fifty, and the end.
            if cut < 4096 || (cut / step) % 50 == 0 || cut == bytes.len() {
                assert_eq!(got, last_seal_end(&bytes[..cut]), "step {step}, cut {cut}");
            }
        }
        assert_eq!(c.proven().0, bytes.len());
    }
}

#[test]
fn a_changed_byte_fails_and_stays_failed() {
    let w = sealed_log(60);
    let good = w.bytes();
    for i in (0..good.len()).step_by(3) {
        let mut bad = good.to_vec();
        bad[i] ^= 0x10;
        let mut c = Checker::new();
        let first = c.feed(&bad[..bad.len() / 2]);
        let whole = c.feed(&bad);
        match (first, whole) {
            (Ok(_), Ok((proven, _))) => assert!(proven <= i, "byte {i} changed was proven"),
            _ => assert!(c.feed(&bad).is_err(), "byte {i}: a failed log stays failed"),
        }
    }
}
