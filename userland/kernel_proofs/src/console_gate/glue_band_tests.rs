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
//! The consent band once a GPU driver holds the screen: drawn only for the
//! process holding the covering claim, written out by one call alone, and
//! refused to a workbench member before its capabilities are read.

use super::text::code;
use super::text_items::{at, flat_body, naming};

const CALL: &str = "syscall/microkernel/workbench_consent/band.rs";

#[test]
fn only_the_holder_of_the_screen_is_handed_the_band() {
    let call = flat_body(CALL, "pub fn sys_consent_band(");
    let gate = at(&call, "if!broker::holds_scanout(broker::holder_of(pid)){returnERRNO_PERM;}");
    assert!(gate < at(&call, "matchhand(w,h,"), "the band is drawn before the caller is checked");
    let held = flat_body("hardware/broker/claim/scanout_holder.rs", "pub(crate) fn holds_scanout(");
    assert!(
        held.contains("bootfb::covers(c.device_id)"),
        "a claim that did not take the screen counts"
    );
    assert!(held.contains("c.pid==pid&&c.stage==Stage::Ready"), "a claim not yet made counts");
}

#[test]
fn the_band_leaves_the_kernel_through_that_call_alone() {
    assert_eq!(naming("ask::{hand, Band}"), [CALL]);
    assert_eq!(naming("strip::draw_rows("), ["security/workbench/ask/driver_band.rs"]);
    let call = code(CALL);
    assert_eq!(call.matches("copy_to_user(").count(), 1, "the band is written out twice");
}

#[test]
fn a_workbench_member_never_reaches_the_band() {
    assert!(!code("syscall/contract/member.rs").contains("MkConsentBand"));
}

#[test]
fn an_ask_stands_without_the_console_only_when_the_holder_can_show_it() {
    let first = flat_body("security/workbench/ask/screen.rs", "pub(super) fn first_show(");
    assert!(first.contains("letSome(fb)=framebuffer::drawable()else{returncarries(line);};"));
    let carries = flat_body("security/workbench/ask/driver_band.rs", "pub(super) fn carries(");
    assert!(carries.contains("framebuffer::surrendered()&&w!=0&&line.fits_width(w,scale_for(w,h))"));
}
