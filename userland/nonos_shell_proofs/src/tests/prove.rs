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
//! `prove` in a session: each step written as it ends with its time,
//! before the verdict; the bundle checked here before it is written; and
//! the exit codes of nonos-proof-verify, 0 verified, 1 failed, 2 could not
//! check.

use super::prove_host::{digest, machine, run, sound, st, Prover, BUNDLE};
use nonos_shell::host::{Proved, Standing, Verified};

#[test]
fn prove_streams_each_step_then_checks_writes_and_says_one_verdict() {
    let mut host = machine(sound());
    let got = run(&mut host, "prove; echo $?");
    let d = digest();
    let file = format!("machine-proof-{}.nprf", &d[..16]);
    assert_eq!(
        got,
        [
            "  registry               12 ms",
            "  slots                   3 ms",
            "  secret                  1 ms",
            "  prove               41250 ms",
            "  verify                880 ms",
            "proven    device  enrolled bootloader, kernel and device",
            "proven    isolation  the isolation container",
            "reported  capsules  12 membership trailers",
            &format!("proven in 42146 ms: {file} sha256 {d}"),
            "0",
        ]
    );
    assert_eq!(host.written, [(file.into_bytes(), BUNDLE.to_vec())]);
    assert_eq!(host.nonces, [None]);
}

#[test]
fn the_nonce_and_the_file_are_the_ones_asked() {
    let mut host = machine(sound());
    let hex = "a5".repeat(32);
    let got = run(&mut host, &format!("prove --nonce {hex} -o /home/m.nprf"));
    assert!(got.last().unwrap().starts_with("proven in 42146 ms: /home/m.nprf sha256 "), "{got:?}");
    assert_eq!(host.nonces, [Some([0xa5; 32])]);
    assert_eq!(host.written[0].0, b"/home/m.nprf");
}

#[test]
fn a_bad_nonce_or_a_stray_word_asks_nothing_and_could_not_check() {
    for line in [
        "prove --nonce abc; echo $?",
        "prove extra; echo $?",
        &format!("prove --nonce {}; echo $?", "zz".repeat(32)),
    ] {
        let mut host = machine(sound());
        let got = run(&mut host, line);
        assert_eq!(got.last().unwrap(), "2", "{line}: {got:?}");
        assert!(host.nonces.is_empty() && host.written.is_empty(), "{line}");
    }
}

#[test]
fn a_machine_not_proven_fails_and_writes_nothing() {
    let mut host = Prover {
        proved: Some(Proved::Failed(b"this device is not enrolled".to_vec())),
        ..machine(sound())
    };
    let got = run(&mut host, "prove; echo $?");
    assert_eq!(got[got.len() - 2..], ["not proven: this device is not enrolled", "1"]);
    assert!(host.written.is_empty());
}

#[test]
fn a_bundle_that_does_not_check_here_is_never_written() {
    let failed = Verified::Checked(vec![
        st("device", Standing::Failed, "the STARK did not verify"),
        st("isolation", Standing::Proven, "the isolation container"),
    ]);
    let mut host = machine(failed);
    let got = run(&mut host, "prove; echo $?");
    assert_eq!(got[got.len() - 2..], ["not proven: the bundle did not check on this machine", "1"]);
    assert!(host.written.is_empty());
    let mut host =
        machine(Verified::Checked(vec![st("capsules", Standing::Reported, "3 trailers")]));
    assert_eq!(
        run(&mut host, "prove; echo $?").last().unwrap(),
        "2",
        "nothing proven is never verified"
    );
    assert!(host.written.is_empty());
}

#[test]
fn a_refused_prover_or_a_refused_write_could_not_check() {
    let mut host = Prover {
        proved: Some(Proved::Refused(b"a machine proof is already running".to_vec())),
        ..machine(sound())
    };
    let got = run(&mut host, "prove; echo $?");
    assert_eq!(got[got.len() - 2..], ["could not prove: a machine proof is already running", "2"]);
    let mut host = Prover { refuse_write: true, ..machine(sound()) };
    let got = run(&mut host, "prove -o /ro/x; echo $?");
    assert_eq!(got[got.len() - 2..], ["proven, but could not write /ro/x", "2"]);
}
