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
//! `verify` in a session, and both commands on a host with no prover: a
//! statement shown proven only when its proof was checked here, and the
//! exit codes of nonos-proof-verify, 0 verified, 1 failed, 2 could not check.

use super::prove_host::{digest, machine, run, sound, st, BUNDLE};
use crate::kit::Script;
use nonos_shell::host::{Standing, Verified, NEEDS_TERMINAL};

#[test]
fn a_host_without_a_prover_says_it_needs_the_terminal() {
    let mut nsh = Script::default();
    let got = run(&mut nsh, "prove; echo $?");
    let needs = format!("could not prove: {}", String::from_utf8_lossy(NEEDS_TERMINAL));
    assert_eq!(got, [needs.as_str(), "2"]);
    nsh.files.insert(b"b".to_vec(), BUNDLE.to_vec());
    let got = run(&mut nsh, "verify b; echo $?");
    assert_eq!(got[0], format!("could not check: {}", String::from_utf8_lossy(NEEDS_TERMINAL)));
    assert_eq!(got.last().unwrap(), "2");
}

#[test]
fn verify_says_each_statement_and_exits_as_nonos_proof_verify() {
    let d = digest();
    let mut host = machine(sound());
    host.base.files.insert(b"m.nprf".to_vec(), BUNDLE.to_vec());
    let got = run(&mut host, "verify m.nprf; echo $?");
    assert_eq!(
        got[..3],
        [
            "proven    device  enrolled bootloader, kernel and device",
            "proven    isolation  the isolation container",
            "reported  capsules  12 membership trailers"
        ]
    );
    assert_eq!(got[3..], [format!("verified: m.nprf sha256 {d}"), "0".into()]);
    let failed = Verified::Checked(vec![st("device", Standing::Failed, "bad root")]);
    let mut host = machine(failed);
    host.base.files.insert(b"m.nprf".to_vec(), BUNDLE.to_vec());
    let got = run(&mut host, "verify m.nprf; echo $?");
    assert_eq!(got[got.len() - 2..], [format!("not verified: m.nprf sha256 {d}"), "1".into()]);
    let mut host = machine(sound());
    let got = run(&mut host, "verify absent; echo $?");
    assert_eq!(got, ["could not check: cannot read absent", "2"]);
    assert_eq!(run(&mut host, "verify; echo $?"), ["usage: verify FILE", "2"]);
    assert_eq!(run(&mut host, "verify a b; echo $?"), ["usage: verify FILE", "2"]);
}
