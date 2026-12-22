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

//! The pin of Files mode against the operator's tool: the files are taken
//! in the order `nsh-enrol files-pin` hashes them, a changed byte in any one
//! of them refuses them all, and the refusal names the digest the files
//! have.

use super::cli_kit::{dir, file, hex};
use nsh_client::connect::files::{files_digest, pinned};
use nsh_enrol::files_pin;

fn trust(d: &std::path::Path) -> Vec<(String, Vec<u8>)> {
    let named = [
        ("authority", vec![0xA1; 1984]),
        ("authority2", vec![0xA2; 1984]),
        ("releases", b"release 0.9.4 - - - - -\n".to_vec()),
        ("revoked", vec![0x5E; 128]),
    ];
    named.into_iter().map(|(n, b)| (file(d, n, &b), b)).collect()
}

#[test]
fn the_client_and_the_tool_hash_the_files_in_one_order() {
    let d = dir("files_order");
    let t = trust(&d);
    let bytes: Vec<Vec<u8>> = t.iter().map(|(_, b)| b.clone()).collect();
    let refs: Vec<&[u8]> = bytes.iter().map(Vec::as_slice).collect();
    let pin = files_pin(&refs);
    assert_eq!(files_digest(&bytes), pin);
    let paths: Vec<&str> = t.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(pinned(&paths, &pin), Ok(bytes.clone()));
    let swapped = [paths[1], paths[0], paths[2], paths[3]];
    assert!(pinned(&swapped, &pin).is_err());
    let last = [paths[0], paths[1], paths[3], paths[2]];
    assert!(pinned(&last, &pin).is_err());
}

#[test]
fn a_changed_byte_in_any_file_refuses_them_and_names_their_digest() {
    let d = dir("files_each");
    let t = trust(&d);
    let paths: Vec<&str> = t.iter().map(|(p, _)| p.as_str()).collect();
    let bytes: Vec<Vec<u8>> = t.iter().map(|(_, b)| b.clone()).collect();
    let pin = files_digest(&bytes);
    for (i, (path, b)) in t.iter().enumerate() {
        let mut bent = bytes.clone();
        bent[i][b.len() / 2] ^= 0x01;
        std::fs::write(path, &bent[i]).expect("written");
        let want = format!(
            "the trust files hash to {}, not the --files-sha256 given",
            hex(&files_digest(&bent))
        );
        assert_eq!(pinned(&paths, &pin), Err(want), "file {i}");
        std::fs::write(path, b).expect("put back");
    }
    assert!(pinned(&paths, &pin).is_ok());
}
