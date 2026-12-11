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
//! The claim of a listed skill pack is the SCORE Statement of the machine: its subject
//! the listing, its body the hash of the claim, signed by the keyring with the
//! the operator key of the machine.

use std::fs;

use agent_forge::cli::{pack as cli_pack, Args};
use agent_forge::purse::address;
use nonos_secp256k1::public_key_from_secret;

use super::pack_tests::{hx, packed, read, setup};
use crate::project::{BAD, GOOD};
use crate::scratch::Scratch;

#[test]
fn a_listed_pack_has_its_claim_signed_as_the_machines_score() {
    let s = Scratch::new("pack-score");
    setup(&s, &[GOOD], "scored");
    setup(&s, &[BAD, BAD, BAD], "baseline");
    packed(&s);
    fs::write(s.path().join("operator"), "42".repeat(32)).unwrap_or_else(|e| panic!("{e}"));
    let at = |f: &str| s.path().join(f).display().to_string();
    let flags = [
        ("adapter", at("a.gguf")),
        ("base", at("b.gguf")),
        ("examples", at("ex.jsonl")),
        ("suite", at("suite")),
        ("scored", at("scored")),
        ("baseline", at("baseline")),
        ("machine", "07".repeat(32)),
        ("release", "08".repeat(32)),
        ("attestation", "0".into()),
        ("chain", "11155111".into()),
        ("bond", "bb".repeat(20)),
        ("listing", "0c".repeat(32)),
        ("operator", at("operator")),
    ];
    let argv = flags.iter().flat_map(|(k, v)| [format!("--{k}"), v.clone()]);
    let args = Args::parse(argv).unwrap_or_else(|e| panic!("{e}"));
    let out = cli_pack(&args, &s.path().join("pack")).unwrap_or_else(|e| panic!("{e}"));
    let score: serde_json::Value = serde_json::from_str(&read(&s.path().join("pack/SCORE.json")))
        .unwrap_or_else(|e| panic!("{e}"));
    let st = &score["statement"];
    assert_eq!(st["kind"].as_u64(), Some(3));
    assert_eq!(st["subject"].as_str(), Some("0c".repeat(32).as_str()));
    assert_eq!(
        st["body"].as_str(),
        Some(hx(read(&s.path().join("pack/CLAIM")).as_bytes()).as_str())
    );
    let operator = public_key_from_secret(&[0x42; 32]).unwrap_or_else(|| panic!("no key"));
    let signer: String = address(&operator).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(score["signer"].as_str(), Some(signer.as_str()));
    assert!(out.ends_with(&format!("score   signed by {signer}\n")), "{out}");
}
