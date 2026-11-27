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

//! What the gateway's clear-text frames mean for the link. Each frame is
//! given with the `type` its JSON carries, as net.nym reads it.

use crate::server::said::{said, Said};

#[test]
fn an_error_from_the_gateway_is_a_refusal() {
    let frames: [(&[u8], &str); 2] = [
        (br#"{"type":"error","message":"failed to decrypt the received message"}"#, "error"),
        (br#"{"type":"typedError","error":{"type":"unexpectedKey"}}"#, "typedError"),
    ];
    for (f, kind) in frames {
        assert_eq!(said(f, Some(kind)), Said::Refused, "{kind}");
    }
}

#[test]
fn running_out_of_allowance_is_its_own_answer() {
    let f = br#"{"type":"typedError","error":{"type":"out_of_bandwidth"}}"#;
    assert_eq!(said(f, Some("typedError")), Said::OutOfAllowance);
}

#[test]
fn an_answer_or_a_notice_is_neither() {
    let frames: [(&[u8], Option<&str>); 4] = [
        (br#"{"type":"bandwidth","available_total":1000000}"#, Some("bandwidth")),
        (br#"{"type":"send","remaining_bandwidth":1}"#, Some("send")),
        (br#"{"type":"errorish","message":"not an error"}"#, Some("errorish")),
        (b"not json at all", None),
    ];
    for (f, kind) in frames {
        assert_eq!(said(f, kind), Said::Other, "{kind:?}");
    }
}
