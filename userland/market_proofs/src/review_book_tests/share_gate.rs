// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Only the City lists the reviews written here: the share handler refuses
//! any sender but the running `app.city` before it reads the ask or the
//! records, and the runner hands it the pid the kernel stamped.

use nonos_market_proto::REVIEW_PEER;

const SHARE: &str = include_str!("../../../capsule_market/src/server/handlers/share_reviews.rs");
const PUT: &str = include_str!("../../../capsule_market/src/server/handlers/put_review.rs");
const RUNNER: &str = include_str!("../../../capsule_market/src/server/runner.rs");

fn at(text: &str, needle: &str) -> usize {
    text.find(needle).unwrap_or_else(|| panic!("missing: {needle}"))
}

#[test]
fn the_share_handler_asks_who_sent_before_it_reads_anything() {
    let gate = at(SHARE, "if let Err(no) = from_only(sender, city_pid()) {");
    let refuse = at(SHARE, "return reply_status(tx, req, no);");
    let ask = at(SHARE, "parse_share_ask(body)");
    let records = at(SHARE, "reviews.mine.records()");
    assert!(gate < refuse && refuse < ask && ask < records);
    assert_eq!(SHARE.matches("reviews.mine").count(), 2, "one load check, one read");
}

#[test]
fn the_city_is_the_service_named_for_review_peers() {
    assert_eq!(REVIEW_PEER, b"app.city");
    assert!(PUT.contains("service_lookup_into(REVIEW_PEER, Some(&mut port), Some(&mut pid));"));
    assert!(PUT.contains("(rc >= 0 && pid != 0).then_some(pid)"));
}

#[test]
fn the_runner_hands_the_share_handler_the_stamped_sender() {
    let recv =
        at(RUNNER, "ipc_recv_from(0, &mut rx[..RX_BUF_LEN], bonds.wait_ms(), &mut sender, None);");
    let call = at(RUNNER, "handlers::share_reviews::handle(&reviews, sender, body, &req, &mut tx)");
    assert!(recv < call);
    assert_eq!(RUNNER.matches("let mut sender").count(), 1, "one sender, the stamped one");
}
