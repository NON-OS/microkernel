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

//! The tool signing the header of an image from seed files in nonos-sign
//! format: the header then verifies against the anchor keys as the kernel
//! checks it; one key alone, or a seed file of another algorithm, is refused.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use nonos_pkg_drive::layout::HEADER_BYTES;
use nonos_pkg_drive::sig::verify;
use nonos_pkg_drive::testing::Anchor;

fn seed_file(path: &Path, alg: u8, key: &[u8]) {
    let mut raw = b"NONOSSK1".to_vec();
    raw.push(alg);
    raw.extend_from_slice(&(key.len() as u16).to_be_bytes());
    raw.extend_from_slice(key);
    fs::write(path, raw).unwrap();
}

fn setup(name: &str) -> (PathBuf, Anchor) {
    let d = std::env::temp_dir().join(format!("nonos-drive-pack-sign-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("src/bin")).unwrap();
    fs::write(d.join("src/bin/rustc"), b"\x7fELF rustc").unwrap();
    let a = Anchor::new(4);
    seed_file(&d.join("ed.seed"), 0x01, &[4; 32]);
    seed_file(&d.join("ml.seed"), 0x03, a.ml.as_bytes());
    (d, a)
}

fn pack(d: &Path, extra: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_nonos-drive-pack"))
        .args([d.join("src").to_str().unwrap(), d.join("out.img").to_str().unwrap(), "--serial", "2"])
        .args(extra)
        .output()
        .unwrap()
}

#[test]
fn a_signed_header_verifies_against_the_anchors_keys() {
    let (d, a) = setup("ok");
    let (ed, ml) = (d.join("ed.seed"), d.join("ml.seed"));
    let run = pack(&d, &["--sign-ed25519", ed.to_str().unwrap(), "--sign-mldsa65", ml.to_str().unwrap()]);
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let img = fs::read(d.join("out.img")).unwrap();
    assert_eq!(verify(&img[..HEADER_BYTES], &a.keys()), Ok(()));
    let other = Anchor::new(5);
    assert!(verify(&img[..HEADER_BYTES], &other.keys()).is_err(), "only its own anchor's");
    let _ = fs::remove_dir_all(d);
}

#[test]
fn one_key_alone_or_a_seed_of_another_algorithm_is_refused() {
    let (d, _) = setup("bad");
    let ed = d.join("ed.seed");
    let alone = pack(&d, &["--sign-ed25519", ed.to_str().unwrap()]);
    assert!(!alone.status.success());
    assert!(String::from_utf8_lossy(&alone.stderr).contains("go together"));
    let swapped = pack(&d, &["--sign-ed25519", ed.to_str().unwrap(), "--sign-mldsa65", ed.to_str().unwrap()]);
    assert!(!swapped.status.success());
    assert!(String::from_utf8_lossy(&swapped.stderr).contains("not a seed file of algorithm 0x03"));
    let _ = fs::remove_dir_all(d);
}
