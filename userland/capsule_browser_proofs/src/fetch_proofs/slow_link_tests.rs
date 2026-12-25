// NONOS Operating System (AGPL-3.0-or-later)
#![cfg(test)]
//! A page over a slow, lossy link: 300 ms each way round, one segment a
//! round, and one segment in twenty lost and sent again after a timeout
//! that doubles while losses run on. The page loads, its request sent
//! once. A link that goes quiet ends the load at its budget in plain
//! words, and nothing is sent again once the request left; only a
//! connection never made is tried again. Stop closes the page and all it
//! has in flight at once, and nothing follows it.

use super::fetch_fixtures::{step, url_of};
use super::fetch_wire::FakeWire;
use crate::browser::fetch::budget::DIRECT;
use crate::browser::fetch::open::open;
use crate::browser::fetch::retryable_error::retry_nav;
use crate::browser::fetch::types::{Fetch, Phase};
use crate::browser::fetch::words::words;
use crate::browser::http::response::cut_short;
use crate::browser::net::mixnet::Way;

const RTT_MS: i64 = 300;
const TICK_MS: i64 = 50;
const SEGMENT: usize = 1460;
/* The first wait before a lost segment is sent again, doubled per loss
 * in a row (RFC 6298's least is a second). */
const RTO_MS: i64 = 1_000;

fn answer(body_len: usize) -> Vec<u8> {
    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {body_len}\r\n\r\n");
    [head.as_bytes(), &b"x".repeat(body_len)].concat()
}

/// When each segment of `wire` arrives, counted from the request: one a
/// round, and one in twenty (`lost`) only after the timeouts it waits.
fn schedule(wire: &[u8], lost: impl Fn(usize) -> bool) -> Vec<(i64, Vec<u8>)> {
    let (mut at, mut run) = (0i64, 0u32);
    let mut out = Vec::new();
    for (i, seg) in wire.chunks(SEGMENT).enumerate() {
        at += RTT_MS;
        while lost(i * 7 + run as usize) {
            at += RTO_MS << run.min(6);
            run += 1;
        }
        run = 0;
        out.push((at, seg.to_vec()));
    }
    out
}

/* One in twenty, spread as a fixed sequence so the run is the same each
 * time. */
fn one_in_twenty(n: usize) -> bool {
    (n.wrapping_mul(2_654_435_761) >> 7) % 20 == 0
}

/// A load of http://10.0.2.2/ over the link until it ends or `stop_ms`.
fn load(
    wire: &[u8],
    lost: impl Fn(usize) -> bool,
    accept: bool,
    stop_ms: i64,
) -> (FakeWire, Fetch) {
    let mut w = FakeWire::at(0);
    let mut f = open(&mut w, url_of("http://10.0.2.2/page"), None).expect("open");
    let mut sent_at = None;
    let mut due = schedule(wire, lost).into_iter().peekable();
    while !f.ended() && w.now.get() < stop_ms {
        let now = w.now.get();
        w.writable = accept && now >= RTT_MS / 2;
        if sent_at.is_none() && !w.sent.is_empty() {
            sent_at = Some(now);
        }
        if let Some(t0) = sent_at {
            while due.peek().is_some_and(|(at, _)| t0 + at <= now) {
                let (_, seg) = due.next().unwrap();
                w.deliver(f.handle, &seg);
            }
        }
        step(&mut w, &mut f);
        w.advance(TICK_MS);
    }
    (w, f)
}

fn requests(w: &FakeWire) -> usize {
    w.sent.iter().filter(|(_, b)| b.starts_with(b"GET ")).count()
}

#[test]
fn a_page_loads_over_a_slow_lossy_link_with_its_request_sent_once() {
    let body = 40_000;
    let wire = answer(body);
    let lost = (0..wire.len().div_ceil(SEGMENT) * 7).filter(|&n| one_in_twenty(n)).count();
    assert!(lost >= 1, "the link does lose segments");
    let (w, f) = load(&wire, one_in_twenty, true, DIRECT.total_ms + 1_000);
    assert_eq!((f.phase, f.error), (Phase::Done, None), "loaded");
    assert_eq!(f.received, wire.len());
    assert_eq!(requests(&w), 1, "the request went once");
    assert!(w.now.get() < DIRECT.total_ms, "inside its budget: {} ms", w.now.get());
    assert!(w.now.get() > 28 * RTT_MS, "the link was slow: {} ms", w.now.get());
}

#[test]
fn a_link_that_goes_quiet_ends_at_its_budget_in_plain_words_and_is_not_asked_again() {
    /* The head and part of the body arrive, then nothing: kept as far as
     * it got and marked cut short, so the page says how much came. */
    let wire = answer(40_000);
    let part = wire.len() - 30_000;
    let (w, f) = load(&wire[..part], |_| false, true, 120_000);
    assert_eq!((f.phase, f.error, f.truncated), (Phase::Done, None, true));
    let quiet_at = w.now.get();
    assert!(quiet_at <= 8 * RTT_MS + DIRECT.body_silent_ms + 2 * TICK_MS, "at {quiet_at} ms");
    let why = cut_short(&f.buf).words();
    assert!(why.contains("10000") && why.contains("40000"), "{why}");
    assert!(!retry_nav(&why, f.requested), "not sent again");
    /* Part of the head, then nothing: stalled, in words. */
    let (_, f) = load(&wire[..20], |_| false, true, 60_000);
    assert_eq!(f.error, Some("stalled"));
    let said = words("stalled", Way::Direct, "10.0.2.2");
    assert!(said.contains("stopped sending") && said.contains("Reload"), "{said}");
    assert!(!retry_nav("stalled", f.requested));
    /* Nothing at all after the request: timed out, and not sent again. */
    let (w, f) = load(&[], |_| false, true, 60_000);
    assert_eq!((f.error, f.requested, requests(&w)), (Some("timed out"), true, 1));
    assert!(!retry_nav("timed out", f.requested), "the request left: the reload is the person's");
    let said = words("timed out", Way::Direct, "10.0.2.2");
    assert!(said.contains("did not answer in 12 s") && said.contains("try again later"), "{said}");
}

#[test]
fn a_connection_never_made_ends_at_its_budget_and_only_it_is_tried_again() {
    let (w, f) = load(&answer(10), |_| false, false, 60_000);
    assert_eq!((f.error, f.requested, requests(&w)), (Some("connect failed"), false, 0));
    assert!(w.now.get() <= DIRECT.connect_ms + 2 * TICK_MS, "at {} ms", w.now.get());
    assert!(retry_nav("connect failed", f.requested), "nothing left: tried again as it was");
}

/* Stop: the page's fetch and everything of the page in flight close, no
 * retry or queued fetch starts after it, and a result still on its way is
 * dropped by its generation. */
#[test]
fn stop_closes_everything_in_flight_and_nothing_follows() {
    let stop = include_str!("../../../capsule_browser/src/browser/event/stop.rs");
    for step in [
        "socket_close(state.sockets_port, job.handle);",
        "state.pool.cancel_live(&mut NetWire(state.sockets_port));",
        "state.pending_nav = None;",
        "state.retries = 0;",
        "state.ui.nav_gen = state.ui.nav_gen.wrapping_add(1);",
        "state.image_queue.clear();",
    ] {
        assert!(stop.contains(step), "{step}");
    }
    let fail = include_str!("../../../capsule_browser/src/browser/fetch/fail.rs");
    assert!(fail
        .contains("if !should_commit(state.ui.nav_gen, state.ui.loading_gen) {\n        return;"));
    assert!(fail.contains("retryable_error::retry_nav(code, again.requested)"));
}
