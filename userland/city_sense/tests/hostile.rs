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

//! What the kernel returns, as a hostile or broken kernel might: the process
//! table, the attestation registry and the log tail cut, run long, flipped
//! and spliced. Nothing panics; a table read holds no more entries than its
//! bytes or its count allow; a look counts no more refusals, box reports and
//! unread lines than the tail has lines; and the log it appends stays a log.

mod common;

use city_sense::procstat::{self, ENTRY_LEN, HEADER_LEN};
use city_sense::{attest, Sense};
use common::table;
use nonos_eventlog::{LogHeader, LogReader, LogWriter};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// `good` broken one way or several: cut, run long, bytes flipped, a run of
/// it repeated, or noise.
fn broken(r: &mut Rng, good: &[u8]) -> Vec<u8> {
    let mut b = good.to_vec();
    for _ in 0..1 + r.below(3) {
        match r.below(5) {
            0 => b.truncate(r.below(b.len() + 1)),
            1 => b.extend((0..r.below(64)).map(|_| r.next() as u8)),
            2 if !b.is_empty() => {
                let i = r.below(b.len());
                b[i] ^= 1 << r.below(8);
            }
            3 if !b.is_empty() => {
                let (i, n) = (r.below(b.len()), r.below(32));
                let run: Vec<u8> = b[i..(i + n).min(b.len())].to_vec();
                b.splice(i..i, run);
            }
            _ => b = (0..r.below(512)).map(|_| r.next() as u8).collect(),
        }
    }
    b
}

const TAIL: &str = "[CAP-DENY] pid=7 syscall=MkLogTail(1196379981)\n\
[CAP-KILL] pid=9 capsule=app.x syscall=MkSpawn(0x11) allowlist=manifest:0x3\n\
[BOX] v=1 preset=learn enforced=no policy=0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f refused=8 \
write=1 network=0 exec=2 jit=0 display=0 models=0 call=4 barred=0 unserved=1 started=no exit=127 source=capsule_linux\n\
[CAP-DENY] pid=46 ipc to pid 12 fails a gate it serves, holds 0x8\n";

#[test]
fn a_table_read_holds_no_more_than_its_bytes_and_its_count() {
    let mut r = Rng(0x5345_4E53_4500_0001);
    let good =
        table(1000, 400, &[(5, 1, "app.files", 3), (7, 2, "app.city", 9), (9, 1, "shell", 1)]);
    let mut read = 0;
    for _ in 0..20_000 {
        let b = broken(&mut r, &good);
        if let Some(snap) = procstat::parse(&b) {
            read += 1;
            let whole = b.len().saturating_sub(HEADER_LEN) / ENTRY_LEN;
            let count = u32::from_ne_bytes(b[8..12].try_into().unwrap()) as usize;
            assert!(
                snap.procs.len() <= whole.min(count),
                "{} of {whole}, {count}",
                snap.procs.len()
            );
        }
        let _ = attest::parse(&b);
    }
    assert!(read >= 2_000, "only {read} tables read: the bytes are too broken to test");
}

#[test]
fn a_look_at_broken_bytes_counts_no_more_than_it_read_and_keeps_a_log() {
    let mut r = Rng(0x5345_4E53_4500_0002);
    let good = table(1000, 400, &[(5, 1, "app.files", 3), (7, 2, "app.city", 9)]);
    let mut w = LogWriter::new(LogHeader { log_id: [2; 16], start_ms: 0 });
    let mut s = Sense::new();
    let mut tail = Vec::new();
    let mut seen = [0u32; 3];
    for look in 0..4_000u64 {
        let t = broken(&mut r, &good);
        let reg = broken(&mut r, &[7u8; 45]);
        tail.extend(broken(&mut r, TAIL.as_bytes()));
        let lines = tail.split(|b| *b == b'\n').count() as u32;
        let Ok(f) = s.look(&mut w, look * 16, &t, &reg, Some(&tail)) else { continue };
        assert!(f.refusals + f.boxes + f.unread <= lines, "{f:?} of {lines} lines");
        seen = [seen[0] + f.refusals, seen[1] + f.boxes, seen[2] + f.unread];
        if tail.len() > 4096 {
            tail.drain(..2048);
        }
    }
    assert!(seen.iter().all(|&n| n >= 100), "refusals, boxes, unread: {seen:?}");
    assert!(LogReader::new(w.bytes()).unwrap().all(|rec| rec.is_ok()), "the log reads back");
}
