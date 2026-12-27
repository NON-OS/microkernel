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
//! The screen and keys of a workbench consent, pinned in the kernel source:
//! only the keyboard drivers answer, nothing reads the framebuffer back to a
//! process, and every void starts the wait.

use super::consent_sources::{code, ASK, POST};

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
        "driver.i2c_hid1",
        "driver.spi_hid0",
        "driver.virtio_input0",
    ] {
        assert!(list.contains(name), "{name} left the list");
    }
    assert_eq!(list.matches("\"driver.").count(), 6, "a poster was added to the keyboards");
    // `driver.` names are a family only the root-signed spawn sites hold.
    let baked = include_str!(
        "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_names.rs"
    );
    let families = baked.split("const FAMILIES").nth(1).unwrap().split("];").next().unwrap();
    assert!(families.contains("\"driver\""), "driver left the trusted families");
    // Posts the kernel makes itself (the scripted injector) come with poster 0,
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
    // it is held the kernel draws nothing, so no ask is shown there; past a
    // GPU takeover the ask stands only for the driver holding the screen.
    let hold = include_str!("../../../../src/hardware/broker/bootfb/hold.rs");
    let admitted = code(hold);
    let held = admitted.find("set_held(true)").unwrap();
    let blank = admitted.find("leave_no_code()").unwrap();
    assert!(held < blank);
    assert!(code(ASK).contains(
        "if !first_show(&describe(&p), &p) {\n        return Err(AskError::NoTrustedDisplay);"
    ));
    assert!(code(ASK)
        .contains("let Some(fb) = framebuffer::drawable() else {\n        return carries(line);"));
}

#[test]
fn every_void_starts_the_wait_and_an_approval_lapses() {
    let a = code(ASK);
    let void = a
        .split("fn void_as(asks: &mut Asks, why: &str)")
        .nth(1)
        .unwrap()
        .split("\n}")
        .next()
        .unwrap();
    assert!(void.contains("Some(Verdict::Asking) => {\n            missed(asks);"));
    assert!(void.contains("Some(Verdict::Approved { .. }) => missed(asks),"));
    let withdraw = a.split("pub fn withdraw(").nth(1).unwrap().split("\n}").next().unwrap();
    assert!(
        withdraw.contains("void_as(&mut asks, \"withdrawn\");"),
        "withdrawing no longer counts"
    );
    assert!(a.contains("Verdict::Approved { until_ms } => answer::lapsed(now, until_ms),"));
    // The registry applies an approval only to the workbench as it stood.
    let reg = include_str!("../../../../src/security/workbench/registry.rs");
    for f in ["pub fn grant(", "pub fn allow(", "pub fn grant_cred("] {
        let body = reg.split(f).nth(1).unwrap().split("\n}").next().unwrap();
        assert!(body.contains("change_at(id, Some(generation),"), "{f} ignores the generation");
    }
}
