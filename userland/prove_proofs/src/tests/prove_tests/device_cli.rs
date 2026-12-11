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

//! Check the capsule output through the independent verifier command.

use nonos_proof_verify::{cli, hex};

pub(super) fn verify(entry: &[u8]) {
    let roots = &entry[8..72];
    let nonce = hex(&entry[124..156]);
    let checks = ["--boot-root", "boot", "--kernel-root", "kernel", "--nonce", nonce.as_str()];
    let args = ["device", "--json"]
        .into_iter()
        .chain(checks)
        .chain(["entry"])
        .map(str::to_string)
        .collect::<Vec<_>>();
    let check = |file: &[u8], boot_root: &[u8], kernel_root: &[u8], args: &[String]| {
        cli(args, &|name| match name {
            "entry" => Ok(file.to_vec()),
            "boot" => Ok(boot_root.to_vec()),
            "kernel" => Ok(kernel_root.to_vec()),
            _ => Err("unexpected file".into()),
        })
    };
    let boot = &roots[..32];
    let kernel = &roots[32..];
    let accepted = check(entry, boot, kernel, &args);
    assert_eq!(accepted.code, 0, "{}", accepted.stdout);
    assert!(accepted.stdout.contains("\"release\":false"));

    let mut changed_proof = entry.to_vec();
    let last = changed_proof.len() - 1;
    changed_proof[last] ^= 1;
    assert_eq!(check(&changed_proof, boot, kernel, &args).code, 1);
    let mut changed_root = entry.to_vec();
    changed_root[72] ^= 1;
    assert_eq!(check(&changed_root, boot, kernel, &args).code, 1);
    assert_eq!(check(&entry[..entry.len() - 1], boot, kernel, &args).code, 2);
    assert_eq!(check(entry, &[0; 32], kernel, &args).code, 1);
    assert_eq!(check(entry, boot, &[0; 32], &args).code, 1);
    let mut replay = args.clone();
    replay[7] = "00".repeat(32);
    assert_eq!(check(entry, boot, kernel, &replay).code, 1);
    let mut too_large = entry.to_vec();
    too_large[188..192].copy_from_slice(&(nonos_proof_verify::MAX_ENTRY as u32).to_le_bytes());
    assert_eq!(check(&too_large, boot, kernel, &args).code, 2);

    if let Some(path) = std::env::var_os("NONOS_DEVICE_PROOF_TEST_OUT") {
        std::fs::write(path, entry).expect("write proof fixture");
    }
}
