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

//! The publish ask pinned in the kernel source: only the keyring makes it,
//! only `apply_publish` collects it, and every way it ends is recorded
//! without the code.

use super::consent_sources::{code, ASK, HANDLER};

#[test]
fn the_publish_ops_belong_to_the_keyring_and_the_rest_to_the_shell() {
    let h = code(HANDLER);
    let at = h.find("pub const fn caller_for(op: u64) -> &'static str {").unwrap();
    let body: Vec<&str> =
        h[at..].lines().skip(1).take(9).map(str::trim).filter(|l| !l.is_empty()).collect();
    assert_eq!(
        body,
        [
            "match op {",
            "ASK_PUBLISH | APPLY_PUBLISH | WITHDRAW_PUBLISH => \"keyring\",",
            "RESTORE_ROOTS | READ_SEALED => \"keyring\",",
            "#[cfg(feature = \"nonos-dev-attest\")]",
            "QUOTE_PUBLISH => \"keyring\",",
            "ASK_ENROL | APPLY_ENROL | WITHDRAW_ENROL => \"app.store\",",
            "REMOVE_ROOT => \"app.settings\",",
            "_ => \"desktop_shell\",",
            "}"
        ]
    );
    for (op, n) in [("ASK_PUBLISH", 7), ("APPLY_PUBLISH", 8), ("WITHDRAW_PUBLISH", 9)] {
        assert!(h.contains(&format!("pub const {op}: u64 = {n};")), "{op} renumbered");
    }
    let reserved = include_str!("../../../../src/services/registry/reserved.rs");
    let names = reserved.split("const RESERVED_NAMES").nth(1).unwrap();
    assert!(names.split("];").next().unwrap().contains("\"keyring\""), "keyring claimable");
}

#[test]
fn a_publish_ask_is_collected_only_with_its_digest_and_nonce() {
    let a = code(ASK);
    let shell =
        "collect(asker, ticket, &|w| !matches!(w, Widening::Publish { .. } | Widening::Enrol { .. }))";
    assert!(a.contains(shell), "apply collects a publish ask");
    let keyring = "Widening::Publish { digest: d, nonce: n, .. } => binds(&d, &n, digest, nonce),";
    assert!(a.contains(keyring), "apply_publish no longer binds the pair");
    let fits = a.find("if !fits(p.what) {").unwrap();
    let verdict = a.find("match p.verdict {").unwrap();
    assert!(fits < verdict, "an approval is read before the pair is checked");
    assert!(a[fits..verdict].contains("void_as(&mut asks,"), "a wrong pair leaves the ask");
    assert!(code(HANDLER).contains("APPLY_PUBLISH => apply_publish(asker, a, b),"));
}

#[test]
fn every_end_of_a_publish_ask_is_recorded_and_the_code_is_not() {
    let a = code(ASK);
    let void = a.find("pub(super) fn void_as(").unwrap();
    let take = a[void..].find("asks.pending.take()").unwrap();
    assert!(a[void + take..].starts_with("asks.pending.take() {\n        record(&p, why);"));
    assert_eq!(a.matches("asks.pending = None;").count(), 2, "an ask ends unrecorded");
    for end in ["record(p, \"declined\");", "record(p, \"approved\")"] {
        assert!(a.contains(end), "{end} gone");
    }
    let record = include_str!("../../../../src/security/workbench/ask/record.rs");
    assert!(!code(record).contains("code"), "the record reads the code");
}

#[test]
fn the_strip_words_a_release_from_what_the_kernel_holds() {
    let a = code(ASK);
    assert!(a.contains(
        "l.text(b\"Publish \\\"\").text(&p.host[..p.host_len]).text(b\"\\\" release \");"
    ));
    assert!(a.contains(".text(b\" to the Agora, digest \").hex(digest_prefix(&digest));"));
    assert!(a.contains("l.text(if quoted { QUOTED } else { b\".\" });"));
    let quoted = ", with a TPM quote: its clock links its apps.";
    assert!(a.contains(&format!("const QUOTED: &[u8] = b\"{quoted}\";")));
    assert!(a.contains("assert!(9 + MAX_APP + 10 + 20 + 22 + 16 + QUOTED.len() <= LINE_MAX);"));
}

#[test]
fn the_quote_byte_of_a_publish_ask_is_zero_or_one() {
    let h = code(HANDLER);
    assert!(h.contains("pub const RELEASE_LEN: usize = 57;"));
    assert!(h.contains("word.copy_from_slice(&raw[48..56]);"));
    let byte = h.find("let quoted = match raw[56] {").unwrap();
    let arms: Vec<&str> = h[byte..].lines().skip(1).take(3).map(str::trim).collect();
    assert_eq!(arms, ["0 => false,", "1 => true,", "_ => return ERRNO_INVAL,"]);
    assert!(h.contains("Widening::Publish { release, digest, nonce, quoted }"));
    let keyring = include_str!("../../../capsule_keyring/src/devkey/consent.rs");
    assert!(keyring.contains("let mut rec = [0u8; 57];"));
    assert!(keyring.contains("rec[56] = u8::from(quoted);"));
}
