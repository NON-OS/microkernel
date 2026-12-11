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
//! Step 7 on documents made dishonest one part at a time, by nsh_attest
//! own builders: the challenge, the signature, the log, the registry flag
//! and the admission the log records.

mod common;

use common::{attachments, build::Spec, document, receipt};
use nonos_receipt::{Bundle, Receipt};
use nonos_receipt_check::{check, Mode, Status};

fn step_7(r: &Receipt, change: fn(&mut Spec)) -> Status {
    let mut r = r.clone();
    r.quote.document = document(&r, change);
    let b = Bundle { receipt: r, attachments: attachments() }.encode().unwrap();
    let report = check(&b, Mode::Bundle);
    assert!(report.steps[..6].iter().all(|s| s.status == Status::Pass), "{:#?}", report.steps);
    report.steps[6].status.clone()
}

fn field(s: Status) -> &'static str {
    match s {
        Status::Fail { field, .. } => field,
        other => panic!("{other:?}"),
    }
}

#[test]
fn each_dishonest_document_fails_by_name() {
    let r = receipt(&attachments(), 4);
    assert_eq!(step_7(&r, |_| {}), Status::Pass);
    assert_eq!(field(step_7(&r, |s| s.challenge = Some([9; 32]))), "challenge");
    assert_eq!(field(step_7(&r, |s| s.signing_key = 2)), "quote", "another key signed");
    assert_eq!(
        field(step_7(&r, |s| s.bound_dma = Some((1, false, 0, 0)))),
        "quote",
        "the posture is not the bound one"
    );
    assert_eq!(field(step_7(&r, |s| s.doc = |p| p.flags[0] = 0)), "registry_complete");
    assert_eq!(field(step_7(&r, |s| s.version = 4)), "document");
}

#[test]
fn the_log_must_admit_link_5s_capsule_as_its_kind() {
    let r = receipt(&attachments(), 4);
    // The log admits the same certificate and verifier, but as kind 1.
    let mut vendor = r.clone();
    vendor.admission.event_body[64] = 1;
    vendor.quote.document = document(&vendor, |_| {});
    let mut claimed = r.clone();
    claimed.quote = vendor.quote.clone();
    let b = Bundle { receipt: claimed, attachments: attachments() }.encode().unwrap();
    let s = &check(&b, Mode::Bundle).steps[6].status;
    assert!(matches!(s, Status::Fail { field: "challenge" | "admission_event", .. }), "{s:?}");
    let other = |s: &mut Spec| s.log = common::build::tcg_log::Log::standard().with_capsules();
    assert_eq!(field(step_7(&r, other)), "admission_event");
}
