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
//! Where a workbench consent comes from, pinned in the kernel source: the
//! one place a `Consent` is made, the caller check that comes before anything
//! else in MkWorkbenchConsent, and the code kept off every path but the
//! strip (consent_screen_tests: the screen and the keys).

use super::consent_sources::{code, ASK, CONSENT, HANDLER, HELD, POST};

#[test]
fn a_consent_has_one_maker_and_it_is_private_to_the_workbench() {
    let c = code(CONSENT);
    assert!(c.contains("pub struct Consent {\n    _sealed: (),\n}"), "Consent gained a field");
    assert!(!c.contains("derive"), "Consent must be neither Clone nor Copy");
    assert_eq!(c.matches("Consent { _sealed: () }").count(), 1, "a second way to make one");
    assert!(c.contains("pub(super) fn typed_back() -> Self"), "the maker's reach changed");
}

#[test]
fn only_an_approved_ask_is_made_into_a_consent() {
    let a = code(ASK);
    assert_eq!(a.matches("Consent::typed_back()").count(), 1);
    let at = a.find("Consent::typed_back()").unwrap();
    let apply = a.find("\npub(super) fn collect(").unwrap();
    let next = a[apply + 1..].find("\npub fn ").map(|n| apply + 1 + n).unwrap();
    assert!(apply < at && at < next, "typed_back is called outside collect");
    let body = &a[apply..at];
    for must in [
        "p.ticket != ticket || p.asker != asker",
        "Verdict::Approved { .. } => record(p, \"approved\"),",
    ] {
        assert!(body.contains(must), "collect no longer checks {must}");
    }
    // Nothing else in the kernel makes one.
    for (name, src) in [("handler", HANDLER), ("post", POST), ("held", HELD)] {
        assert!(!code(src).contains("typed_back"), "{name} makes a Consent");
    }
}

#[test]
fn mk_workbench_consent_refuses_every_other_caller_before_reading_anything() {
    let head = "pub fn sys_workbench_consent(op: u64, a: u64, b: u64, c: u64) -> i64 {";
    let at = HANDLER.find(head).expect("the handler's signature moved");
    let body = &HANDLER[at + head.len()..];
    let lines: Vec<&str> = body.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    assert_eq!(
        lines[..3],
        ["if !crate::services::registry::caller_owns(caller_for(op)) {", "return ERRNO_PERM;", "}"],
        "the caller check is no longer the handler's first statement"
    );
    let gate = body.find("caller_owns(caller_for(op))").unwrap();
    for read in ["match op", "host_named", "ask::", "ask_publish"] {
        assert!(
            body.find(read).unwrap_or(usize::MAX) > gate,
            "{read} comes before the caller check"
        );
    }
    let baked = include_str!(
        "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_names.rs"
    );
    assert_eq!(baked.matches("(\"desktop_shell\",").count(), 1, "desktop_shell baked twice");
    let runtime = include_str!("../../../../src/services/registry/reserved.rs");
    let registrable =
        runtime.split("const RUNTIME_REGISTRABLE").nth(1).unwrap().split("];").next().unwrap();
    assert!(!registrable.contains("desktop_shell"), "desktop_shell is claimable at run time");
}

#[test]
fn the_code_goes_to_the_strip_or_the_holder_of_the_screen_and_nowhere_else() {
    let a = code(ASK);
    for leak in ["serial", "log::", "println", "copy_to_user", "write_user"] {
        assert!(!a.contains(leak), "ask/ reaches {leak}");
    }
    let h = code(HANDLER);
    assert!(!h.contains(".code"), "the handler reads the code");
    // The code is drawn by the strip alone, from the pending ask: on the
    // console, or into the rows MkConsentBand hands the holder of the screen.
    assert!(a.contains("if !first_show(&describe(&p), &p) {"));
    assert!(a.contains("strip::draw(&fb, line, p.code, p.entry)"));
    assert!(a.contains(
        "let Some((line, code, entry)) = asking.map(|p| (describe(p), p.code, p.entry))"
    ));
}

#[test]
fn key_events_pass_the_kernel_before_any_ring() {
    let p = code(POST);
    let take = p.find("ask::takes(ev.kind, ev.code, poster)").expect("post_stamped no longer asks");
    let push = p.find("push(&mut RING.lock(), ev)").unwrap();
    assert!(take < push, "a key event reaches the ring before the kernel decides");
}

#[test]
fn a_takeover_blanks_the_code_before_the_driver_is_let_in() {
    let h = code(HELD);
    let stop = h.find("pub(crate) fn stop_drawing()").unwrap();
    let body = &h[stop..h[stop..].find("\n}").map(|n| stop + n).unwrap()];
    let quiet = body.find("wait_quiet()").unwrap();
    let blank = body.find("leave_no_code()").expect("stop_drawing no longer blanks the code");
    assert!(quiet < blank, "the code is blanked before the last draw has ended");
}
