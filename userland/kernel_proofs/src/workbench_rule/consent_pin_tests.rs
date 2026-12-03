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

//! Where a workbench consent comes from, pinned in the kernel's source: the
//! one place a `Consent` is made, the shell check that comes before anything
//! else in MkWorkbenchConsent, and the code kept off every path but the
//! strip.

const CONSENT: &str = include_str!("../../../../src/security/workbench/consent.rs");
const ASK: &str = include_str!("../../../../src/security/workbench/ask.rs");
const HANDLER: &str = include_str!("../../../../src/syscall/microkernel/workbench_consent.rs");
const POST: &str = include_str!("../../../../src/kernel_core/surface_registry/input_ring/post.rs");
const HELD: &str = include_str!("../../../../src/kernel_core/init/framebuffer/held.rs");

/// The source without its comments, so a mention in prose does not count.
fn code(src: &str) -> String {
    src.lines()
        .map(|l| match l.find("//") {
            Some(i) => &l[..i],
            None => l,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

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
    let apply = a.find("pub fn apply(").unwrap();
    let next = a[apply + 1..].find("\npub fn ").map(|n| apply + 1 + n).unwrap();
    assert!(apply < at && at < next, "typed_back is called outside apply");
    let body = &a[apply..at];
    for must in ["p.ticket != ticket || p.asker != asker", "Verdict::Approved { .. } => {}"] {
        assert!(body.contains(must), "apply no longer checks {must}");
    }
    // Nothing else in the kernel makes one.
    for (name, src) in [("handler", HANDLER), ("post", POST), ("held", HELD)] {
        assert!(!code(src).contains("typed_back"), "{name} makes a Consent");
    }
}

#[test]
fn mk_workbench_consent_refuses_everyone_but_the_shell_before_reading_anything() {
    let head = "pub fn sys_workbench_consent(op: u64, a: u64, b: u64, c: u64) -> i64 {";
    let at = HANDLER.find(head).expect("the handler's signature moved");
    let body = &HANDLER[at + head.len()..];
    let lines: Vec<&str> = body.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    assert_eq!(
        lines[..3],
        [
            "if !crate::services::registry::caller_owns(\"desktop_shell\") {",
            "return ERRNO_PERM;",
            "}"
        ],
        "the shell check is no longer the handler's first statement"
    );
    let gate = body.find("caller_owns(\"desktop_shell\")").unwrap();
    for read in ["match op", "host_named", "ask::"] {
        assert!(
            body.find(read).unwrap_or(usize::MAX) > gate,
            "{read} comes before the shell check"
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
fn the_code_goes_to_the_strip_and_nowhere_else() {
    let a = code(ASK);
    for leak in ["serial", "log::", "println", "copy_to_user", "write_user"] {
        assert!(!a.contains(leak), "ask.rs reaches {leak}");
    }
    let h = code(HANDLER);
    assert!(!h.contains(".code"), "the handler reads the code");
    // The code is drawn by the strip alone, from the pending ask.
    assert!(a.contains("strip::draw(&fb, &describe(&p), p.code, p.entry)"));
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

const GRAPHICS_BACKEND: &str =
    include_str!("../../../../src/syscall/dispatch/router/graphics_backend.rs");
const BLIT: &str = include_str!("../../../../src/syscall/dispatch/router/graphics_present/blit.rs");

#[test]
fn only_the_keyboard_drivers_answer_and_the_kernel_injector_is_not_one() {
    let a = code(ASK);
    let list = a.split("const KEYBOARDS").nth(1).unwrap().split("];").next().unwrap();
    for name in [
        "driver.ps2_kbd0",
        "driver.usb_hid0",
        "driver.i2c_hid0",
        "driver.spi_hid0",
        "driver.virtio_input0",
    ] {
        assert!(list.contains(name), "{name} left the list");
    }
    assert_eq!(list.matches("\"driver.").count(), 5, "a poster was added to the keyboards");
    // `driver.` names are a family only the root-signed spawn sites hold.
    let baked = include_str!(
        "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_names.rs"
    );
    let families = baked.split("const FAMILIES").nth(1).unwrap().split("];").next().unwrap();
    assert!(families.contains("\"driver\""), "driver left the trusted families");
    // The kernel's own posts (the scripted injector) come with poster 0,
    // which no keyboard is.
    assert!(a.contains("let trusted = poster != 0 && asks.keyboards.contains(&poster);"));
    assert!(code(POST).contains("post_stamped(ev, KERNEL, 0)"));
}

#[test]
fn nothing_reads_the_framebuffer_back_to_a_process() {
    // The present copies from the process into the framebuffer, never back.
    let b = code(BLIT);
    for back in ["copy_to_user", "write_user", "read_volatile"] {
        assert!(!b.contains(back), "the present reads the framebuffer back: {back}");
    }
    // The only other system call that touches it hands out its size alone.
    let g = code(GRAPHICS_BACKEND);
    let at = g.find("framebuffer_state()").unwrap();
    let rest = &g[at..];
    let writes = rest.split("let writes = ").nth(1).unwrap().split(';').next().unwrap();
    assert_eq!(
        writes.trim(),
        "[(out_w, fb.width), (out_h, fb.height), (out_mm, mm), (out_why, 0)]"
    );
    // A capsule that maps the boot framebuffer holds it first, and while
    // it is held the kernel draws nothing, so no ask is shown there.
    let hold = include_str!("../../../../src/hardware/broker/bootfb/hold.rs");
    let admitted = code(hold);
    let held = admitted.find("set_held(true)").unwrap();
    let blank = admitted.find("leave_no_code()").unwrap();
    assert!(held < blank);
    assert!(code(ASK).contains("let Some(fb) = framebuffer::drawable() else {\n        return Err(AskError::NoTrustedDisplay);"));
}

#[test]
fn every_void_starts_the_wait_and_an_approval_lapses() {
    let a = code(ASK);
    let void = a.split("fn void(asks: &mut Asks)").nth(1).unwrap().split("\n}").next().unwrap();
    assert!(void.contains("Some(Verdict::Asking) => {\n            missed(asks);"));
    assert!(void.contains("Some(Verdict::Approved { .. }) => missed(asks),"));
    let withdraw = a.split("pub fn withdraw(").nth(1).unwrap().split("\n}").next().unwrap();
    assert!(withdraw.contains("void(&mut asks);"), "withdrawing no longer counts");
    assert!(a.contains("Verdict::Approved { until_ms } => answer::lapsed(now, until_ms),"));
    // The registry applies an approval only to the workbench as it stood.
    let reg = include_str!("../../../../src/security/workbench/registry.rs");
    for f in ["pub fn grant(", "pub fn allow(", "pub fn grant_cred("] {
        let body = reg.split(f).nth(1).unwrap().split("\n}").next().unwrap();
        assert!(body.contains("change_at(id, Some(generation),"), "{f} ignores the generation");
    }
}
