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

//! The enrol ask pinned in the kernel source: only the store makes and
//! collects it, its caps are the ones the trailer folds to, it is refused
//! before anything is shown past the ceiling, and it is recorded once.

use super::consent_sources::{code, ASK, HANDLER};

const RESOLVE: &str = include_str!("../../../../src/security/dev_roots/resolve.rs");
const RELEASE: &str = include_str!("../../../../src/security/dev_roots/release.rs");
const BAKED: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_apps.rs"
);

#[test]
fn the_enrol_ops_are_numbered_and_their_callers_are_baked() {
    let h = code(HANDLER);
    for (op, n) in [
        ("ASK_ENROL", 10),
        ("APPLY_ENROL", 11),
        ("WITHDRAW_ENROL", 12),
        ("REMOVE_ROOT", 13),
        ("RESTORE_ROOTS", 14),
    ] {
        assert!(h.contains(&format!("pub const {op}: u64 = {n};")), "{op} renumbered");
    }
    for name in ["(\"app.store\", \"systems.nonos.app.store\")", "(\"app.settings\","] {
        assert!(BAKED.contains(name), "{name} not baked: another capsule could claim it");
    }
}

#[test]
fn the_caps_shown_are_the_caps_the_trailer_folds_to_at_slot_zero() {
    let h = code(HANDLER);
    let perm = h.find("if caps & !LOCAL_CEILING != 0 {\n        return ERRNO_PERM;").unwrap();
    let fold = h.find("let (slot, root) = fold(&measurement, caps, &raw[48..]);").unwrap();
    let check = h.find("check_release(slot, caps, &root)").unwrap();
    let ask =
        h.find("ask::ask(asker, Widening::Enrol { release, root, caps }, &app[..n])").unwrap();
    assert!(perm < fold && fold < check && check < ask, "refused after it was shown");
    let r = code(RELEASE);
    assert!(r.contains("let ctx = capsule_context(digest, caps, RELEASE_EPOCH);"));
    assert!(r.contains("(slot_of(trailer), root_of_v5(Kind::Capsule, &ctx, trailer))"));
}

#[test]
fn only_the_store_collects_an_enrol_ask_and_it_enrols_what_was_shown() {
    let a = code(ASK);
    assert!(a.contains("collect(asker, ticket, &|w| matches!(w, Widening::Enrol { .. }))"));
    assert!(a.contains("return enrolled(&app[..app_len], pin, approved, asker);"));
    assert!(code(HANDLER).contains("APPLY_ENROL => apply_enrol(asker, a, b),"));
    assert!(code(RELEASE)
        .contains("pub fn enrol_release(root: [u8; 32], pin: Pin, _approved: Consent)"));
}

#[test]
fn an_enrol_ask_is_recorded_once_and_its_strip_line_is_the_kernels() {
    let a = code(ASK);
    let skip = a.find("Verdict::Approved { .. } if matches!(p.what, Widening::Enrol { .. }) => {}");
    let approved = a.find("Verdict::Approved { .. } => record(p, \"approved\"),");
    assert!(skip.unwrap() < approved.unwrap(), "an enrol approval recorded twice");
    for end in ["\"approved, enrolled\"", "\"approved, not enrolled\""] {
        assert!(a.contains(end), "{end} gone");
    }
    assert!(a.contains("l.text(WORDS[0]).text(&p.host[..p.host_len]).text(WORDS[1]).dec(release);"));
    assert!(a.contains("l.text(WORDS[3]).hex(root_prefix(&root));"));
    let fits = a.find("if !line.fits(&fb) {").unwrap();
    assert!(fits < a.find("strip::draw(&fb, &line, p.code, p.entry);").unwrap());
}

#[test]
fn the_signed_gate_never_folds_a_release_root() {
    assert!(code(RESOLVE).contains("if slot.used && slot.pin.is_none() {"));
}

#[test]
fn the_store_and_settings_are_checked_as_owners_before_anything_is_read() {
    let head = "pub fn sys_workbench_consent(op: u64, a: u64, b: u64, c: u64) -> i64 {";
    let h = code(HANDLER);
    let body = &h[h.find(head).unwrap() + head.len()..];
    let gate = body.find("if !crate::services::registry::caller_owns(caller_for(op)) {").unwrap();
    let first = body.lines().map(str::trim).find(|l| !l.is_empty()).unwrap();
    assert_eq!(first, "if !crate::services::registry::caller_owns(caller_for(op)) {");
    for op in ["ASK_ENROL => ask_enrol(", "REMOVE_ROOT => remove_root(", "RESTORE_ROOTS =>"] {
        assert!(gate < body.find(op).unwrap(), "{op} is read before its owner is checked");
    }
    let runtime = include_str!("../../../../src/services/registry/reserved.rs");
    let registrable =
        runtime.split("const RUNTIME_REGISTRABLE").nth(1).unwrap().split("];").next().unwrap();
    for name in ["app.store", "app.settings"] {
        assert!(!registrable.contains(name), "{name} is claimable at run time");
    }
}

#[test]
fn every_seal_takes_the_next_generation_and_a_restore_is_recorded_with_it() {
    let sealed = code(include_str!("../../../../src/security/dev_roots/sealed.rs"));
    let seal = sealed.find("pub fn sealed_list()").unwrap();
    let next = sealed.find("GENERATION.fetch_add(1, Ordering::SeqCst)").unwrap();
    let encode = sealed.find("encode(generation, &held[..n])").unwrap();
    assert!(seal < next && next < encode, "a list sealed without its generation");
    assert!(sealed.contains("Some(after_restore(g, kept.generation))"));
    assert!(sealed.contains("\"kept release roots restored: generation {}, {} roots\","));
    // Only ops 11 and 13 seal, through `kept`.
    let h = code(HANDLER);
    assert_eq!(h.matches("sealed_list()").count(), 1);
    assert_eq!(h.matches("kept(out)").count(), 2);
    assert!(h.contains("Ok(_) => kept(out),") && h.contains("Some(_) => kept(out),"));
}
