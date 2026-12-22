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

//! `nsh-enrol credential` and `activated` run whole: an EK under no pinned
//! vendor root gets no credential and nothing is written; an answer is
//! judged against the expect file and only the credential prints the AK.

mod common;
use common::{fresh, run, said};

const V: &str = "../../userland/nsh_ek_proofs/vectors";

#[test]
fn an_ek_under_no_vendor_root_gets_nothing() {
    let d = fresh("credential-refused");
    let at = |f: &str| format!("{}/{V}/{f}", env!("CARGO_MANIFEST_DIR"));
    let tpmt = [
        &[0, 0x23, 0, 0x0b, 0, 5, 0, 0x72, 0, 0, 0, 0x10, 0, 0x18, 0, 0x0b, 0, 3, 0, 0x10][..],
        &[0, 32],
        &[1; 32],
        &[0, 32],
        &[2; 32],
    ]
    .concat();
    std::fs::write(d.join("ak"), [&(tpmt.len() as u16).to_be_bytes()[..], &tpmt].concat())
        .expect("ak");
    let args = [
        "credential",
        "--ek-public",
        &at("swtpm-ek-rsa.public"),
        "--ek-cert",
        &at("swtpm-ek-rsa.der"),
        "--ak-public",
        "ak",
        "--out",
        "cred",
    ];
    let o = run(&d, &args);
    assert!(!o.status.success() && said(&o).contains("Chain"), "{}", said(&o));
    assert!(!d.join("cred").exists());
}

#[test]
fn only_the_credential_prints_the_ak() {
    let d = fresh("activated");
    let cred = [0x5a; 32];
    let expect = [&b"NSHX\x01\0\0\0"[..], &[3; 64], &nonos_hash::sha256(&cred)].concat();
    std::fs::write(d.join("expect"), expect).expect("expect");
    std::fs::write(d.join("good"), cred).expect("good");
    std::fs::write(d.join("bad"), [0x5b; 32]).expect("bad");
    let o = run(&d, &["activated", "--expect", "expect", "--answer", "good"]);
    assert!(o.status.success(), "{}", said(&o));
    assert_eq!(said(&o).trim(), "03".repeat(64));
    let o = run(&d, &["activated", "--expect", "expect", "--answer", "bad"]);
    assert!(!o.status.success() && said(&o).contains("not the credential"), "{}", said(&o));
}

#[test]
fn body_takes_the_ak_only_from_the_activation() {
    let d = fresh("body-activation");
    let cred = [0x5a; 32];
    let expect = [&b"NSHX\x01\0\0\0"[..], &[3; 64], &nonos_hash::sha256(&cred)].concat();
    std::fs::write(d.join("expect"), expect).expect("expect");
    std::fs::write(d.join("good"), cred).expect("good");
    std::fs::write(d.join("bad"), [0x5b; 32]).expect("bad");
    let body = |extra: &[&str]| {
        let mut args = vec!["body", "--doc", "missing.doc", "--out", "body"];
        args.extend_from_slice(extra);
        run(&d, &args)
    };
    let o = body(&["--ak", &"03".repeat(64)]);
    assert!(!o.status.success() && said(&o).contains("--ak is not taken"), "{}", said(&o));
    let o = body(&["--ak", &"03".repeat(64), "--expect", "expect", "--answer", "good"]);
    assert!(!o.status.success() && said(&o).contains("--ak is not taken"), "{}", said(&o));
    let o = body(&["--expect", "expect", "--answer", "bad"]);
    assert!(!o.status.success() && said(&o).contains("not the credential"), "{}", said(&o));
    let o = body(&["--expect", "expect", "--answer", "good"]);
    assert!(!o.status.success() && said(&o).contains("missing.doc"), "{}", said(&o));
    assert!(!d.join("body").exists());
}
