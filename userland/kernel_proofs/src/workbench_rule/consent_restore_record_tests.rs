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

//! What restore.rs does once the rule loaded a list, and where the seal
//! key goes, read from the kernel source: restore.rs runs only in the
//! kernel, so its tail is held as text, line for line.

use super::consent_sources::code;

const RESTORE: &str = include_str!("../../../../src/security/dev_roots/restore.rs");
const SEALED: &str = include_str!("../../../../src/security/dev_roots/sealed.rs");
const HMAC: &str = include_str!("../../../../src/crypto/hash/unified/hmac.rs");

/// Every statement of restore_list from the rule to the summary line, at
/// the top level of the body: a record skipped, put under a condition or
/// given a closure that does nothing changes this text.
const RESTORE_TAIL: &str = "
    let mut table = TABLE.lock();
    let kept = match load(&mut table, list, want, LOCAL_CEILING, app_ok) {
        Ok(kept) => kept,
        Err(why) => return refused(why),
    };
    let _ = GENERATION.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |g| {
        Some(after_restore(g, kept.generation))
    });
    drop(table);
    crate::security::admission_cache::forget_all();
    each_restored(&kept, |app, release, root, caps| {
        record(app, release, root, caps, RESTORED, None)
    });
    let line = alloc::format!(";

#[test]
fn the_restore_takes_the_rule_tested_on_the_host_and_records_every_root() {
    let r = code(RESTORE);
    let from = r.find("\n    let mut table = TABLE.lock();").unwrap();
    let end = "\n    let line = alloc::format!(";
    let to = r.find(&format!("{end}\n        \"kept release roots restored")).unwrap();
    assert_eq!(&r[from..to + end.len()], RESTORE_TAIL, "a root restored without its record");
    assert_eq!(r.matches("each_restored(").count(), 1, "the record is called twice or never");
    assert_eq!(r.matches("record(").count(), 1, "a second record path beside the rule");
    assert!(!r.contains("insert_pinned"), "the restore places roots outside the rule");
}

#[test]
fn the_seal_key_is_held_only_in_a_type_that_wipes_it() {
    let s = code(SEALED);
    assert!(s.contains("struct SealKey([u8; 32]);"));
    assert!(s.contains("impl Drop for SealKey {\n    fn drop(&mut self) {\n        secure_zero_slice(&mut self.0);"));
    assert!(s.contains("let key = SealKey(derive_for_kernel(b\"dev_roots/release_list\")?);"));
    assert_eq!(s.matches("derive_for_kernel(").count(), 1, "a key derived outside SealKey");
    assert!(s.contains("Ok(hmac_sha256(&key.0, body))"));
    // The HMAC wipes the copies of the key it holds on the stack: the
    // padded key and both pads. The heap buffers the pads are copied into
    // are not wiped (hmac.rs is an extracted module, changed only with
    // its extraction).
    let h = code(HMAC);
    for wipe in ["key_block)", "ipad)", "opad)"] {
        let call = format!("constant_time::secure_zero(&mut {wipe};");
        assert_eq!(h.matches(&call).count(), 1, "{call} missing");
    }
}
