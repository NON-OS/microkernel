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

//! `nsh-enrol files-pin` run whole: it prints the pin of the files in the
//! order given, the digest every `nsh` client takes them under, and needs
//! an authority.

mod common;
use common::{fresh, run, said};

/// The pin as the client defines it, written out here apart from the tool.
fn pin(files: &[&[u8]]) -> String {
    let mut h = nonos_hash::Sha256::new();
    h.update(b"nsh-client-files/1\0");
    for f in files {
        h.update(&(f.len() as u64).to_le_bytes());
        h.update(f);
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn the_pin_of_the_files_is_printed_in_the_order_given() {
    let d = fresh("files-pin");
    let (a, b, r, v) = (&[1u8; 1984][..], &[2u8; 1984][..], &b"release\n"[..], &[3u8; 64][..]);
    for (name, bytes) in [("a", a), ("b", b), ("r", r), ("v", v)] {
        std::fs::write(d.join(name), bytes).expect(name);
    }
    let args =
        ["files-pin", "--authority", "a", "--authority", "b", "--releases", "r", "--revoked", "v"];
    let o = run(&d, &args);
    assert!(o.status.success(), "{}", said(&o));
    assert_eq!(
        String::from_utf8_lossy(&o.stdout),
        format!("files sha256 {}\n", pin(&[a, b, r, v]))
    );
    let o = run(&d, &["files-pin", "--authority", "b", "--authority", "a", "--releases", "r"]);
    assert!(said(&o).contains(&pin(&[b, a, r])));
    let o = run(&d, &["files-pin", "--releases", "r"]);
    assert!(!o.status.success() && said(&o).contains("--authority"), "{}", said(&o));
}
