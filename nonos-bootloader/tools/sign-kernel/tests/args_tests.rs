// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The signer takes a local seed and nothing else (NKA-2026-144): the Vault
//! transit path signed a hash of the message of the loader, so its output could
//! not verify, and it took the public key from the server unpinned. These
//! parse arguments only; nothing is signed.

use clap::Parser;
use nonos_sign_kernel::Args;

const BASE: [&str; 5] = ["sign-kernel", "--input", "k.elf", "--output", "k.signed"];

fn parse(extra: &[&str]) -> Result<Args, clap::Error> {
    Args::try_parse_from(BASE.iter().chain(extra.iter()))
}

#[test]
fn a_vault_address_is_not_an_argument() {
    for extra in [
        &["--vault-addr", "http://vault.example:8200"][..],
        &["--vault-addr", "https://vault.example:8200", "--vault-key-name", "k"],
    ] {
        assert!(parse(extra).is_err(), "{extra:?} was accepted");
    }
}

#[test]
fn the_local_seed_is_required() {
    assert!(parse(&[]).is_err(), "no key was accepted");
    let args = parse(&["--key", "seed.bin"]).expect("a local seed parses");
    assert_eq!(args.key, std::path::PathBuf::from("seed.bin"));
    assert!(parse(&["--key", "seed.bin", "--verify"]).is_ok(), "the release chain's flags");
}
