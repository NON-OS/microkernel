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

//! The market feed readers against the contracts' own logs: the fixture
//! is a market run through all eighteen events and written as emitted, with
//! FeeTaken and Slashed in the Vyper set layout
//! (nox/package/contracts/test/unit/MarketFeedFixture.t.sol). Each log is
//! read, written back by the encoder of this file and must come out byte for
//! byte; every kind is seen; and the strict rules each refuse a log.

mod market_encode;

use market_encode::encode;
use nonos_settle_proto::market::{From, Record, SIGNATURES};
use sha3::{Digest, Keccak256};

type Log = (From, Vec<[u8; 32]>, Vec<u8>);

fn hex(s: &str) -> Vec<u8> {
    let s = s.trim_start_matches("0x");
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn fixture() -> Vec<Log> {
    include_str!("fixtures/market_logs.txt")
        .lines()
        .map(|line| {
            let [from, topics, data] = line.split(' ').collect::<Vec<_>>()[..] else {
                panic!("a fixture line is from, topics and data: {line}")
            };
            let from = match from {
                "settlement" => From::Settlement,
                "jury" => From::Jury,
                "bond" => From::Bond,
                "proof" => From::ProofBounty,
                other => panic!("no such contract {other}"),
            };
            let topics = topics.split(',').map(|t| hex(t).try_into().unwrap()).collect();
            (from, topics, hex(data))
        })
        .collect()
}

#[test]
fn every_topic_is_its_signatures_keccak() {
    for (sig, topic, indexed) in SIGNATURES {
        assert_eq!(<[u8; 32]>::from(Keccak256::digest(sig.as_bytes())), topic, "{sig}");
        let params = sig[sig.find('(').unwrap() + 1..sig.len() - 1].split(',').count();
        assert!(indexed.windows(2).all(|w| w[0] < w[1]), "{sig}");
        assert!(indexed.iter().all(|i| usize::from(*i) < params) && indexed.len() <= 3, "{sig}");
    }
}

#[test]
fn every_emitted_log_has_one_topic_per_indexed_parameter() {
    for (_, topics, _) in fixture() {
        let (sig, _, indexed) = SIGNATURES.iter().find(|(_, t, _)| *t == topics[0]).unwrap();
        assert_eq!(topics.len(), 1 + indexed.len(), "{sig}");
    }
}

#[test]
fn every_log_the_contracts_emit_reads_and_writes_back_whole() {
    let mut seen = std::collections::HashSet::new();
    for (from, topics, data) in fixture() {
        let record = Record::from_log(from, &topics, &data)
            .unwrap_or_else(|| panic!("an emitted log did not read: {topics:02x?}"));
        assert_eq!(encode(&record), (topics, data), "{record:?}");
        seen.insert(core::mem::discriminant(&record));
    }
    assert_eq!(seen.len(), SIGNATURES.len(), "every one of the feed's kinds");
}

#[test]
fn a_log_one_word_or_topic_off_or_with_a_high_byte_is_no_record() {
    for (from, topics, data) in fixture() {
        let mut longer = data.clone();
        longer.extend([0; 32]);
        assert_eq!(Record::from_log(from, &topics, &longer), None, "a word more");
        assert_eq!(
            Record::from_log(from, &topics[..topics.len() - 1], &data),
            None,
            "a topic fewer"
        );
        let other = match from {
            From::Settlement => From::Jury,
            _ => From::Settlement,
        };
        assert_eq!(Record::from_log(other, &topics, &data), None, "another contract's log");
    }
    let (from, topics, mut data) =
        fixture().into_iter().find(|(f, t, _)| *f == From::Settlement && t.len() == 3).unwrap();
    data[0] = 1;
    assert_eq!(Record::from_log(from, &topics, &data), None, "a uint8 word with a high byte");
}
