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

//! `boot`: the file a machine exports of its own kernel or loader slot,
//! checked on another computer. A true file passes; a file with one byte of
//! its proof changed, a word that is not its statement, another image or
//! another root fails; a file that is not one could not be checked.

mod common;

use common::*;
use nonos_boot_check::export::{encode, Export};
use nonos_boot_check::{Slot, Statement};

fn loader_file() -> Export {
    let f = |n: &str| bytes(&top(&format!("nonos-boot-measure/src/tests/fixture/{n}")));
    let m = nonos_proof_verify::authenticode_of(&f("loader.efi")).unwrap();
    let root: [u8; 32] = f("root.bin").try_into().unwrap();
    let statement = Statement::new(Slot::Loader, root, m).unwrap();
    Export {
        statement,
        trailer: f("trailer.bin"),
        facts: "version: 0.9.4\nkeys: development\n".into(),
    }
}

fn kernel_file() -> Export {
    let m = nonos_proof_verify::blake3_of(&bytes(&fx("kernel.image")));
    let statement = Statement::new(Slot::Kernel, root(&fx("kernel_root.bin")), m).unwrap();
    Export { statement, trailer: bytes(&fx("kernel.trailer")), facts: String::new() }
}

fn exported(name: &str, e: &Export) -> String {
    write(&scratch(name), "boot.nbex", &encode(e))
}

fn loader_fx(n: &str) -> String {
    top(&format!("nonos-boot-measure/src/tests/fixture/{n}"))
}

#[test]
fn a_true_file_passes_with_its_image_and_its_root() {
    let file = exported("boot-true-loader", &loader_file());
    let (c, out) = cli(&["boot", &file]);
    assert_eq!(c, 0, "{out}");
    assert!(out.contains("held     statement and proof"), "{out}");
    assert!(out.contains("stated by the machine; give --image"), "{out}");
    assert!(out.contains("facts stated by the machine, not proven:\n  version: 0.9.4"), "{out}");
    assert!(out.contains("development root, not a release"), "{out}");
    let (c, out) = cli(&[
        "boot",
        &file,
        "--image",
        &loader_fx("loader.efi"),
        "--root",
        &loader_fx("root.bin"),
    ]);
    assert_eq!(c, 0, "{out}");
    assert!(out.contains("held     measurement of") && out.contains("held     root of"), "{out}");
    let (c, out) = cli(&[
        "boot",
        &exported("boot-true-kernel", &kernel_file()),
        "--image",
        &fx("kernel.image"),
    ]);
    assert_eq!(c, 0, "{out}");
    assert!(out.contains("slot kernel"), "{out}");
}

#[test]
fn a_changed_file_fails() {
    let mut bytes = encode(&loader_file());
    let facts = loader_file().facts.len();
    let at = bytes.len() - 4 - facts - 1000;
    bytes[at] ^= 1;
    let file = write(&scratch("boot-flipped"), "boot.nbex", &bytes);
    let (c, out) = cli(&["boot", &file]);
    assert_eq!(c, 1, "{out}");
    assert!(
        out.contains("REFUSED  statement and proof: the loader gate refused it: Proof"),
        "{out}"
    );
    assert!(!out.contains("\nverified"), "{out}");

    let mut e = loader_file();
    e.statement.words[0] ^= 1;
    let (c, out) = cli(&["boot", &exported("boot-word", &e)]);
    assert_eq!(c, 1, "{out}");
    assert!(out.contains("the words are not the statement"), "{out}");

    let mut e = kernel_file();
    e.statement = Statement::new(Slot::Kernel, e.statement.root, [7; 32]).unwrap();
    let (c, out) = cli(&["boot", &exported("boot-other-measurement", &e)]);
    assert_eq!(c, 1, "{out}");
    assert!(out.contains("Path"), "{out}");
}

#[test]
fn another_image_or_root_fails_even_when_the_proof_holds() {
    let kernel = exported("boot-other-kernel", &kernel_file());
    let (c, out) = cli(&["boot", &kernel, "--image", &fx("a.elf")]);
    assert_eq!(c, 1, "{out}");
    assert!(out.contains("REFUSED  measurement of"), "{out}");
    let file = exported("boot-other", &loader_file());
    let (c, out) = cli(&["boot", &file, "--image", &fx("kernel.image")]);
    assert_eq!(c, 2, "a loader that is not a PE cannot be measured: {out}");
    let (c, out) = cli(&["boot", &file, "--root", &fx("kernel_root.bin")]);
    assert_eq!(c, 1, "{out}");
    assert!(out.contains("REFUSED  root of"), "{out}");
    assert!(out.contains("held     statement and proof"), "{out}");
}

#[test]
fn what_is_not_a_boot_file_could_not_be_checked() {
    let (c, _) = cli(&["boot", &fx("kernel.trailer")]);
    assert_eq!(c, 2);
    let (c, _) = cli(&["boot"]);
    assert_eq!(c, 2);
    let (c, _) = cli(&["boot", &fx("kernel.image"), "--bogus"]);
    assert_eq!(c, 2);
}

#[test]
fn the_json_report_names_the_statement_and_the_verdict() {
    let file = exported("boot-json", &loader_file());
    let (c, v) = json(&["boot", &file]);
    assert_eq!((c, v["verdict"].as_str()), (0, Some("verified")), "{v}");
    assert_eq!(v["slot"], "loader");
    assert_eq!(v["words"].as_array().unwrap().len(), 9);
    assert_eq!(v["proof_format"], "7");
    assert!(v["facts_stated_not_proven"].as_str().unwrap().contains("keys: development"));
}

/// A `kernel.bin` as the build lays one out: the kernel bytes, the trailer,
/// then the footer naming both.
fn kernel_bin(kernel: &[u8], trailer: &[u8]) -> Vec<u8> {
    let mut d = [kernel, trailer].concat();
    let mut f = [0u8; 64];
    f[..8].copy_from_slice(b"NONOSIMG");
    f[8..10].copy_from_slice(&1u16.to_le_bytes());
    f[10..12].copy_from_slice(&1u16.to_le_bytes());
    f[16..24].copy_from_slice(&((d.len() + 64) as u64).to_le_bytes());
    f[28..32].copy_from_slice(&(kernel.len() as u32).to_le_bytes());
    f[40..44].copy_from_slice(&(kernel.len() as u32).to_le_bytes());
    f[44..48].copy_from_slice(&(trailer.len() as u32).to_le_bytes());
    d.extend_from_slice(&f);
    d
}

#[test]
fn a_whole_kernel_bin_off_the_boot_medium_is_checked_as_the_loader_checks_it() {
    let (kernel, trailer) = (bytes(&fx("kernel.image")), bytes(&fx("kernel.trailer")));
    let dir = scratch("boot-kernel-bin");
    let good = write(&dir, "kernel.bin", &kernel_bin(&kernel, &trailer));
    let r = fx("kernel_root.bin");
    let (c, out) = cli(&["kernel", "--root", &r, "--image", &good, &good]);
    assert_eq!(c, 0, "{out}");
    let mut bad = kernel_bin(&kernel, &trailer);
    let at = kernel.len() + trailer.len() / 2;
    bad[at] ^= 1;
    let bad = write(&dir, "changed.bin", &bad);
    let (c, out) = cli(&["kernel", "--root", &r, "--image", &bad, &bad]);
    assert_eq!(c, 1, "{out}");
    let mut other = kernel.clone();
    other[0] ^= 1;
    let other = write(&dir, "other.bin", &kernel_bin(&other, &trailer));
    let (c, out) = cli(&["kernel", "--root", &r, "--image", &other, &other]);
    assert_eq!(c, 1, "another kernel under the same trailer: {out}");
}
