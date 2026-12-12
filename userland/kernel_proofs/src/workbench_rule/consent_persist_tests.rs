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

//! The kept list of release roots pinned in the kernel source: only the
//! keyring restores and reads it, the store waits for that restore
//! before it may ask, the restore runs once a boot and is recorded every
//! time, and what is read back is the sealed bytes and nothing of the key.

use super::consent_sources::{code, HANDLER};

const RESTORE: &str = include_str!("../../../../src/security/dev_roots/restore.rs");
const SEALED: &str = include_str!("../../../../src/security/dev_roots/sealed.rs");
const LATEST: &str = include_str!("../../../../src/security/dev_roots/latest.rs");
const SAY: &str = include_str!("../../../../src/security/dev_roots/restore_say.rs");
const SHIM: &str = include_str!("../security/release_roots/sealed.rs");

#[test]
fn only_the_keyring_restores_and_reads_the_kept_list() {
    let h = code(HANDLER);
    assert!(h.contains("RESTORE_ROOTS | READ_SEALED => \"keyring\","));
    assert!(h.contains("ASK_ENROL | APPLY_ENROL | WITHDRAW_ENROL => \"app.store\","));
    assert!(!h.contains("app.setup_wizard"), "the setup wizard may still make an op");
    let reserved = include_str!("../../../../src/services/registry/reserved.rs");
    assert!(reserved.contains("[\"keyring\", \"entropy_pool\""), "keyring is not reserved");
    let wizard = include_str!("../../../capsule_setup_wizard/src/consent/mod.rs");
    assert!(!wizard.contains("restore_roots"), "the setup wizard still restores roots");
}

#[test]
fn the_store_may_not_ask_until_the_kept_list_was_restored() {
    let h = code(HANDLER);
    let head = "pub(super) fn ask_enrol(asker: u32, rec: u64, name: u64, name_len: u64) -> i64 {";
    let body = &h[h.find(head).unwrap() + head.len()..];
    let first = body.lines().map(str::trim).find(|l| !l.is_empty()).unwrap();
    assert_eq!(first, "if !restored() {", "the enrol ask reads before the restore gate");
    let gate = "if !restored() {\n        refused_early();\n        return ERRNO_AGAIN;";
    assert!(body.trim_start().starts_with(gate), "the gate does more than record and refuse");
}

#[test]
fn the_restore_runs_once_and_every_first_call_settles_enrolment() {
    let r = code(RESTORE);
    let head = "pub fn restore_list(given: Given) -> Result<usize, ReleaseError> {";
    let body = &r[r.find(head).unwrap() + head.len()..];
    let whole = "
    if !GATE.first() {
        return Err(ReleaseError::Again);
    }
    let (got, key) = restore(given);
    GATE.settle(key);
    got
}";
    assert!(body.starts_with(whole), "the boot is marked after work, or settled on no key");
    assert_eq!(r.matches("GATE.").count(), 2, "a second way to open or shut enrolment");
    // No file: nothing restored, and recorded; bytes of the wrong length
    // refused; a list no TPM answered for, which may be a TPM that fails,
    // seals nothing this boot; a TPM that failed to derive the key shuts
    // the boot.
    assert!(body
        .contains("Given::None => return (Ok(restored_none(\"no saved list\")), Key::Unasked),"));
    assert!(
        body.contains("return (refused(\"its length is not that of a kept list\"), Key::Unasked)")
    );
    let absent =
        "Err(KeyError::Tpm(TpmError::NotPresent)) => return (Ok(unchecked()), Key::Unchecked),
        Err(e) => return (key_failed(e.as_str()), Key::Failed),";
    assert!(body.contains(absent), "a list no TPM answered for may be sealed over");
    assert_eq!(r.matches("Key::Unchecked").count(), 1);
    assert!(body.contains("(restore_checked(&list, &want), Key::Held)"));
    let say = code(SAY);
    assert!(say.contains("\"kept release roots: none restored, {why}\""));
    assert!(say.contains("Err(ReleaseError::KeyFailed)"));
    assert!(say.contains("AuditSeverity::Warning, line, None, None, None);\n    0\n}"));
    assert!(say.contains("no TPM answered for the seal key"));
    assert!(r.contains("\"kept release roots restored: generation {}, {} roots\","));
    assert!(r.contains("Some(after_restore(g, kept.generation))"));
    let h = code(HANDLER);
    assert!(h.contains("ReleaseError::RegistryIncomplete | ReleaseError::KeyFailed => ERRNO_IO,"));
    assert!(h.contains("(0, 0) => Given::None,"));
    assert!(h.contains("(_, n) if n == SEALED_LEN as u64 => match read::<SEALED_LEN>(list) {"));
    assert!(h.contains("Ok(_) if list != 0 => Given::Misshapen,"));
}

#[test]
fn what_is_read_back_is_the_sealed_bytes_and_their_generation_alone() {
    let l = code(LATEST);
    assert!(l.contains("static LATEST: Mutex<Option<([u8; SEALED_LEN], u64)>>"));
    for key in ["derive_for_kernel", "hmac", "machine_key"] {
        assert!(!l.contains(key), "latest.rs reaches the key through {key}");
    }
    let h = code(HANDLER);
    assert!(h.contains("pub const KEPT_LEN: usize = SEALED_LEN + 8;"));
    assert!(h.contains("validate_user_write(out, KEPT_LEN)"));
    assert!(h.contains(
        "let Latest::Newer(list, generation) = latest_since(written) else {\n        return 0;"
    ));
    assert!(code(SHIM).contains("pub const SEALED_LEN: usize = super::sealed_rule::BODY_LEN + 32;"));
    assert!(code(SEALED).contains("pub const SEALED_LEN: usize = BODY_LEN + 32;"));
}
