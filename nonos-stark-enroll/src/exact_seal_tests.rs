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

//! The exact-set check on the real data: the capsule catalogue a release
//! seal ships (tools/nix/capsules.json without its development entries), its
//! committed trailers, and the committed capsule transcript and root. A
//! trailer names the slot it opens and is verified there, so the shipped set
//! is what the committed trailers prove; every transcript slot none of them
//! opens is stale, and the check must name exactly those.

use nonos_attest_path::Kind;
use nonos_proof_verify::{opens, read_transcript, Slot};

use super::check;
use crate::context::capsule_context;
use crate::stark::check_v4;

const CATALOGUE: &str = include_str!("../../tools/nix/capsules.json");
const TEXT: &str =
    include_str!("../../nonos-data/trust/policy/zk_capsule_policy_root.bin.transcript");
const ROOT: &[u8; 32] = include_bytes!("../../nonos-data/trust/policy/zk_capsule_policy_root.bin");

#[test]
fn the_shipped_catalogue_against_the_committed_tree_names_every_stale_slot() {
    let slots = read_transcript(TEXT).expect("the transcript reproduces its root").slots;
    let entries: Vec<serde_json::Value> = serde_json::from_str(CATALOGUE).expect("the catalogue");
    let base = concat!(env!("CARGO_MANIFEST_DIR"), "/../");
    let (mut shipped, mut opened, mut unenrolled) = (Vec::new(), Vec::new(), Vec::new());
    for e in entries.iter().filter(|e| e["dev_only"] != true) {
        let slug = e["slug"].as_str().expect("a slug");
        let trailer = format!("{base}{}", e["trailer"].as_str().expect("a trailer path"));
        let manifest = format!("{base}{}", e["manifest"].as_str().expect("a manifest path"));
        let Ok(t) = std::fs::read(&trailer) else {
            unenrolled.push(slug.to_string());
            continue;
        };
        assert!(
            std::path::Path::new(&manifest).is_file(),
            "{slug}: a trailer without its manifest"
        );
        let at = opens(&t).expect("a trailer names its slot").index;
        let Slot::Capsule(h, c) = slots[at] else { panic!("{slug}: slot {at} is no capsule") };
        check_v4(ROOT, Kind::Capsule, &capsule_context(&h, c), &t)
            .expect("the trailer proves its slot");
        shipped.push((h, c));
        opened.push(at);
    }
    let stale: Vec<usize> = (0..slots.len()).filter(|i| !opened.contains(i)).collect();
    eprintln!("stale slots {stale:?}; catalogue capsules with no committed trailer {unenrolled:?}");
    match check(TEXT, ROOT, &shipped) {
        Ok(n) => assert!(stale.is_empty() && n == slots.len()),
        Err(why) => {
            assert!(!stale.is_empty(), "{why}");
            assert_eq!(why.matches("holds no shipped capsule").count(), stale.len(), "{why}");
            for i in &stale {
                assert!(why.contains(&format!("slot {i} holds no shipped capsule")), "{why}");
            }
        }
    }
}
