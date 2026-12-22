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

//! The authority each verdict carries is the one its check read: the local
//! tag from the root it checked, the release fold from the slot it found, a
//! copy from the attested record of its parent read once in security, the
//! tool form from the slot its second step checked, while it still holds;
//! and what a start records is the authority of its verdict.

use super::measured_tests::{read, SPAWN};

const ADMITTED: &str = "security/capsule_attest/admitted.rs";

#[test]
fn each_verdict_carries_the_authority_its_check_read() {
    let sign = read("security/local_build/sign.rs");
    let verify = &sign[sign.find("pub fn verify(").expect("the local check")..];
    let derived = verify.find("let authority = developer(root)?;").expect("from its root");
    assert!(derived < verify.find("tag_admits(").expect("the tag"), "derived before the tag");
    let slot = "        Some(a @ Authority::Developer(_)) => Some(a),\n        _ => None,";
    assert!(sign.contains(slot));
    let release = read("security/dev_roots/release.rs");
    assert!(release.contains("Admitted::of(image, Authority::Developer(slot))"));
    let admitted = read(ADMITTED);
    let parent =
        "(parent.measurement == *image.digest()).then(|| Self::of(image, parent.authority));";
    assert!(admitted.contains(parent));
    let copy = read(&format!("{SPAWN}from_vfs/load/copy_child.rs"));
    assert!(copy.contains("Admitted::of_parent(&image, parent.pid())"));
    assert!(!copy.contains("attested_of("), "a record read apart from the verdict");
    let attest = read("security/capsule_attest/verify.rs");
    assert!(attest.contains("Ok(_) => return Ok(Authority::Vendor),"));
    assert!(attest.contains("return authority_for(root).ok_or(AttestError::Rejected);"));
    // What is recorded is the authority of the verdict, never one named here.
    let recorded = "(*verdict.measurement(), params.caps, verdict.authority())";
    for route in ["local_finish.rs", "copy.rs"] {
        let text = read(&format!("{SPAWN}runner/install/{route}"));
        assert!(text.contains(recorded) && !text.contains("Authority::"), "{route}");
    }
    let gate = read(&format!("{SPAWN}runner/preflighted.rs"));
    assert!(gate.contains("(*self.proved.measurement(), self.proved.authority())"));
    assert!(!gate.contains("Authority::"));
}

#[test]
fn the_tool_form_starts_under_the_slot_its_second_step_checked_before_its_line() {
    let sign = read("security/local_build/sign.rs");
    let made = &sign[sign.find("pub(crate) fn developer_verdict(").expect("the tool verdict")..];
    assert!(made.contains("image: &MeasuredImage<'_>, checked: Authority"));
    assert!(made.contains("let live = developer(&super::identity::root()?)?;"));
    assert!(made.contains("(live == checked).then(|| Admitted::of(image, checked))"));
    let tool = read(&format!("{SPAWN}from_vfs/load/tool_child.rs"));
    let made = "    let verdict = developer_verdict(&measured, second.authority).ok_or(EPERM);\n";
    let said = "    let verdict = verdict.inspect_err(|e| deny(*e, caller, caps))?;\n";
    let verdict = tool.find(&format!("{made}{said}")).expect("the verdict, its refusal said");
    assert!(verdict < tool.find("tool_line(").expect("the line"), "a line before a refusal");
    assert!(verdict > tool.find("step_two_why(").expect("the second step"));
    assert!(!tool.contains("Authority::"));
    // A refused verdict writes the line of a refused step: EPERM is its errno.
    let deny = &tool[tool.find("\nfn deny(").expect("the refusal line")..];
    assert!(deny.contains(
        "    if e == EPERM {\n        let line = alloc::format!(\"[CAP-DENY] tool spawn:"
    ));
}
