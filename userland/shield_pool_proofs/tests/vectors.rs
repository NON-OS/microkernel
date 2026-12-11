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

//! The shielded pool core at the pinned commit gives the vectors of that
//! commit: the fixtures are its spec/vectors files, each held to the SHA-256
//! the pool lists for it, and the core derives every key, tag, commitment
//! and nullifier, round-trips every record to the public words the pool
//! computes, and builds its tree at depth 26 from the pinned empty root.

#[path = "support/fixture.rs"]
mod fixture;

use fixture::{address, bytes, json, num, nums};
use shielded_pool_core::field::{from_word, to_word};
use shielded_pool_core::note::hash::{commit, dummy_nullifier, nk, nullifier, pk, tag};
use shielded_pool_core::pool::Pool;
use shielded_pool_core::record::Record;
use shielded_pool_core::tree::{empty_root, DEPTH, INSERT_DEPTH, SUBTREES, SUB_HEIGHT};
use shielded_pool_core::words::{words, Context};

const KEYS: &str = include_str!("../fixtures/keys.json");
const RECORD: &str = include_str!("../fixtures/record.json");
const POSEIDON2: &str = include_str!("../fixtures/poseidon2.json");

#[test]
fn keys_tags_commitments_and_nullifiers_are_the_statement_vectors() {
    let v = json(KEYS, "707506e8b0a0102dc4d206ac2a268a97fd68d869496ae6d2158b7562a3350c49");
    for c in v["notes"].as_array().expect("notes") {
        let k = nk(&nums(&c["sk"]));
        assert_eq!(k, nums::<4>(&c["nk"]));
        assert_eq!(pk(&k), nums::<4>(&c["pk"]));
        let t = tag(&pk(&k), &nums(&c["r"]));
        assert_eq!(t, nums::<4>(&c["t"]));
        let cm = commit(&t, num(&c["v"]), &address(&c["asset"]));
        assert_eq!(cm, to_word(&nums(&c["cm"])));
        assert_eq!(from_word(&nullifier(&k, &cm, num(&c["pos"]))), nums::<4>(&c["nf"]));
    }
    for c in v["dummies"].as_array().expect("dummies") {
        assert_eq!(from_word(&dummy_nullifier(&nums(&c["seed"]))), nums::<4>(&c["nf"]));
    }
}

#[test]
fn each_record_round_trips_to_the_public_words_of_the_pool() {
    let v = json(RECORD, "e14e7f90e8412b690ba0a197adc2beab222de175d6c166b9c25a876e5ab014a1");
    let pool = bytes::<20>(v["pool"].as_str().expect("pool"));
    let cases = v["cases"].as_object().expect("cases");
    assert_eq!(cases.len(), 4);
    for (name, c) in cases {
        let raw: Vec<u8> = {
            let s = c["record"].as_str().expect("record").trim_start_matches("0x");
            (0..s.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("hex"))
                .collect()
        };
        let rec = Record::decode(&raw).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(rec.encode().expect("encode"), raw, "{name}");
        let queue: Vec<[u8; 32]> = c["queued"]
            .as_array()
            .expect("queued")
            .iter()
            .map(|w| bytes(w.as_str().expect("w")))
            .collect();
        let ctx = Context {
            pool: Pool { chain_id: num(&c["chain_id"]), address: pool },
            payee: bytes(c["payee"].as_str().expect("payee")),
            r_old: bytes(c["r_old"].as_str().expect("r_old")),
            r_mem: bytes(c["r_mem"].as_str().expect("r_mem")),
            queue: queue.try_into().expect("queue"),
        };
        let want: Vec<u64> = c["public_words"].as_array().expect("words").iter().map(num).collect();
        assert_eq!(words(&rec, &ctx), want, "{name}");
    }
}

#[test]
fn the_tree_is_depth_26_with_the_pinned_empty_root() {
    let v = json(POSEIDON2, "58b80e9e491def264d9de1005b1ed77ecd133da81408ab61002f41d8dec03bd6");
    assert_eq!(DEPTH, 26);
    assert_eq!(SUBTREES, 1 << INSERT_DEPTH);
    assert_eq!(INSERT_DEPTH, DEPTH - SUB_HEIGHT);
    let zeros = v["zeros"].as_array().expect("zeros");
    assert_eq!(to_word(&nums(&zeros[DEPTH])), empty_root());
}
