// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What any peer can send without being asked changes nothing it should
//! not: a refusal of a visit never asked for is not kept, and one refusal
//! is kept once.

use city_agora::*;

fn address(n: u8) -> Address {
    Address { identity: [n; 32], encryption: [n + 1; 32], gateway: [n + 2; 32] }
}

fn refused(log_id: [u8; 16]) -> Vec<u8> {
    Frame { request: 1, body: Body::VisitRefused { log_id } }.encode().unwrap()
}

#[test]
fn a_refusal_of_a_visit_not_open_is_not_kept() {
    let own = Own { log_id: [1; 16], log: &[], records: 0 };
    let mut a = Agora::new("a");
    a.me = Some(address(10));
    for n in 0..=255u8 {
        assert_eq!(a.on_message(&refused([n; 16]), &own, 1), Outcome::default());
    }
    assert!(a.refused.is_empty(), "no visit was open");
    let _ = a.visit(address(20), [2; 16]);
    a.on_message(&refused([2; 16]), &own, 2);
    assert_eq!(a.refused, vec![[2; 16]]);
    let _ = a.visit(address(20), [2; 16]);
    a.on_message(&refused([2; 16]), &own, 3);
    a.on_message(&refused([2; 16]), &own, 4);
    assert_eq!(a.refused, vec![[2; 16]], "kept once");
    assert!(a.visits.is_empty());
}
