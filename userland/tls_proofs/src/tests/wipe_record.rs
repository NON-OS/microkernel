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

//! The plaintext of every record sealed is wiped, read from the source: a
//! request can carry a credential, so no copy of it may outlive the seal.

use super::wipe_glue::before;

const RECORD: &str = include_str!("../../../nonos_tls/src/record_seal.rs");
const CHACHA: &str = include_str!("../../../nonos_tls/src/chacha_record.rs");

#[test]
fn a_sealed_record_leaves_no_copy_of_its_plaintext() {
    // Every suite wipes the copy whether or not sealing succeeded; the AES
    // arms seal from the stored key itself, and copy no key to wipe.
    let gcm = &RECORD[RECORD.find("aes_gcm::seal(").expect("the AES-GCM arm")..];
    assert!(before(
        gcm,
        "aes_gcm::seal(",
        "wipe(&mut plain);\n        head.extend_from_slice(&ct?);"
    ));
    assert!(before(gcm, "wipe(&mut plain);", "return Some(head);"));
    assert!(!RECORD.contains("let mut k = ["), "no copy of a key");
    // A suite no arm names returns with its copy wiped.
    assert!(RECORD.contains("_ => {\n            wipe(&mut plain);\n            return None;"));
    let chacha = &RECORD[RECORD.find("chacha_record::seal(").expect("the ChaCha arm")..];
    assert!(before(
        chacha,
        "chacha_record::seal(",
        "wipe(&mut plain);\n    head.extend_from_slice(&ct?);"
    ));
    // A ChaCha refusal wipes what it had copied in.
    let seal = &CHACHA[CHACHA.find("pub fn seal(").expect("seal moved")..];
    assert!(before(seal, "Err(_) => {", "wipe(&mut out);\n            None"));
    assert!(!seal.contains(".ok()?"));
}
