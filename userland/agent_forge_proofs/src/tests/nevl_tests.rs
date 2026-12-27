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

//! The NEVL log a run leaves, read by a reader written from the spec: its
//! chain and seals hold, its records say what the run did in the order it
//! did it, a seal closes every 256 records, and no byte before the last
//! seal can change without the read failing.

use std::fs;

use agent_forge::nevl::{read_feed, Body, Nevl};

use crate::nevl_read::{kinds, read, Read};
use crate::project::{config, run, script, BAD, GOOD};
use crate::scratch::Scratch;
use crate::sha256::sha256;

const TEST_SEALED: u16 = 0x0202;
const SEALED_APPROVAL: u16 = 0x0702;
const TASK_OPEN: u16 = 0x0101;
const EDIT: u16 = 0x0103;
const TEST_RUN: u16 = 0x0201;
const BOX_RUN: u16 = 0x0304;
const TASK_CLOSE: u16 = 0x0102;
const BUILD_DONE: u16 = 0x0501;
const SEAL: u16 = 0x0001;

/// The run records without those of the agent feed, which feed_loop_tests read.
fn kept(log: &[u8]) -> Vec<Read> {
    let records = read(log).unwrap_or_else(|why| panic!("{why}"));
    records.into_iter().filter(|r| read_feed(r.2, &r.3).is_none()).collect()
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_run_reads_back_as_what_it_did() {
    let mut engine = script(&[BAD, GOOD]);
    let (outcome, dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let log = fs::read(dir.path().join("run/log.nevl")).unwrap_or_default();
    let records = kept(&log);
    let want = [
        TEST_SEALED,
        SEALED_APPROVAL,
        TASK_OPEN,
        EDIT,
        TEST_RUN,
        BOX_RUN,
        EDIT,
        TEST_RUN,
        BOX_RUN,
        TASK_CLOSE,
        BUILD_DONE,
        SEAL,
    ];
    assert_eq!(kinds(&records), want);
    let first_run = &records[4].3;
    assert_eq!(
        &first_run[4..12],
        &[0, 0, 0, 0, 1, 0, 0, 0],
        "attempt 1 passed 0 and failed 1 sealed test"
    );
    assert_eq!(records[9].3[6], 0, "the task closed done");
    let manifest = fs::read(dir.path().join("run/package/MANIFEST.json")).unwrap_or_default();
    let ntge = fs::read(dir.path().join("run/log.ntge")).unwrap_or_default();
    let build = &records[10].3;
    assert_eq!(&build[9..41], &sha256(&manifest), "the artifact is the manifest's SHA-256");
    assert_eq!(&build[41..73], &sha256(&ntge), "the receipt is the NTGE log's SHA-256");
}

#[test]
fn no_byte_before_the_last_seal_changes_unseen() {
    let mut engine = script(&[GOOD]);
    let (_, dir) = run(&mut engine, &config(false));
    let log = fs::read(dir.path().join("run/log.nevl")).unwrap_or_default();
    let records = read(&log).unwrap_or_else(|why| panic!("{why}"));
    for i in 0..log.len() {
        let mut b = log.clone();
        b[i] ^= 0x01;
        assert!(read(&b).map_or(true, |r| r != records), "byte {i}");
    }
}

#[test]
fn a_seal_closes_every_256_records_and_the_chain_starts_as_the_spec_says() {
    let s = Scratch::new("nevl");
    let path = s.path().join("log.nevl");
    let mut log = Nevl::with_header(&path, [1; 16], 0).unwrap_or_else(|e| panic!("{e}"));
    let start = "318a46e13b7be4ce4489b7fbdf1b2f366e784e2700dde8714a9224e820031810";
    let hex: String = log.chain().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, start, "SHA-256(\"NONOS.eventlog.chain.v1\" | header), from Python's hashlib");
    for n in 0..600u32 {
        log.append(TASK_CLOSE, &Body::default().u32(n).u16(0).u8(0).0)
            .unwrap_or_else(|e| panic!("{e}"));
    }
    drop(log);
    let records = read(&fs::read(&path).unwrap_or_default()).unwrap_or_else(|why| panic!("{why}"));
    let seals: Vec<u64> = records.iter().filter(|r| r.2 == SEAL).map(|r| r.0).collect();
    assert_eq!(seals, [256, 513]);
}
