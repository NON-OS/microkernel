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

//! Operation 16, QUOTE_PUBLISH (ADR 0003), pinned in the kernel source: a
//! development kernel alone has it, the keyring alone makes it, and its
//! checks run in the order of the record: Network before any read, the
//! sizes and the ceiling before the receipt is copied, the rule before the
//! pace, the pace before the TPM. A start records its required caps.

use super::consent_sources::code;

const OPS: &str = include_str!("../../../../src/syscall/microkernel/workbench_consent/ops.rs");
const QUOTE: &str = include_str!("../../../../src/syscall/microkernel/workbench_consent/quote.rs");
const MODS: &str = include_str!("../../../../src/syscall/microkernel/workbench_consent/mod.rs");
const LOCAL: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs"
);
const DOC: &str = include_str!("../../../../src/syscall/microkernel/attest_doc.rs");

const DEV: &str = "#[cfg(feature = \"nonos-dev-attest\")]";

#[test]
fn sixteen_is_the_keyrings_on_a_development_kernel_alone() {
    let o = code(OPS);
    assert!(o.contains("pub const QUOTE_PUBLISH: u64 = 16;"));
    assert!(o.contains(&format!("{DEV}\n        QUOTE_PUBLISH => \"keyring\",")));
    let arm = "QUOTE_PUBLISH => super::quote::quote_publish(asker, a, b, c),";
    assert!(o.contains(&format!("{DEV}\n        {arm}")), "the arm without the feature");
    assert!(code(MODS).contains(&format!("{DEV}\nmod quote;")));
    let owner = o.find("if !crate::services::registry::caller_owns(caller_for(op)) {").unwrap();
    assert!(owner < o.find(arm).unwrap(), "the owner checked first");
}

#[test]
fn the_checks_run_in_the_order_of_the_record() {
    let q = code(QUOTE);
    let at = |s: &str| q.find(s).unwrap_or_else(|| panic!("{s} gone"));
    let order = [
        "Some(held) if held & NETWORK == 0 => {}",
        "read::<QUOTE_LEN>(rec)",
        "before_copy(receipt_len as usize, trailer_len as usize, caps, LOCAL_CEILING)",
        "copied(receipt_at, receipt_len as usize)",
        "after_copy(&receipt, sha256(&trailer), caps, folds, was_admitted)",
        "PACE.lock().take(",
        "crate::security::tpm::found()",
        "produce_publish(&head, &app_key)",
        "if encoded.len() as u64 > out_len",
    ];
    for w in order.windows(2) {
        assert!(at(w[0]) < at(w[1]), "{} after {}", w[0], w[1]);
    }
    assert!(q.contains("matches!(fold(digest, caps, &trailer), (Some(APP_SLOT), Some(_)))"));
}

#[test]
fn one_bucket_paces_documents_and_publish_quotes() {
    assert!(code(DOC).contains("pub(super) static PACE: Mutex<Pace> = Mutex::new(Pace::new());"));
    assert!(code(QUOTE).contains("super::super::attest_doc::PACE.lock()"));
}

#[test]
fn a_local_start_records_its_required_caps_after_it_started() {
    let l = code(LOCAL);
    let start = l
        .find("start(parent, Cleared { image: &image, verdict, caps }, asked_root, args, stdio)?;")
        .unwrap();
    let record = l.find("record_admitted(*verdict.measurement(), requested_caps);").unwrap();
    assert!(start < record, "recorded before the start succeeded");
    assert!(l.contains(&format!("{DEV}\n    crate::security::local_build::admitted")));
}
