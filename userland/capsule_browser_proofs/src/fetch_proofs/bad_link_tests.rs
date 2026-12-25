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

//! A download over a bad link: a second each way, three segments in ten
//! lost and sent again after a timeout that doubles while losses run on,
//! and the link down for a while part way. The bytes reach the browser in
//! order, as TCP hands them on. A short outage is ridden out and the file
//! comes whole; a long one ends it at the silent budget, kept as far as it
//! got and marked cut short, and nothing is read after; a link that keeps
//! sending too slowly ends at the whole budget, said as slow, not stopped.
//! While the body comes, the status line says how much has, and once
//! nothing has for a while, for how long.

use super::fetch_fixtures::{step, url_of};
use super::fetch_wire::FakeWire;
use crate::browser::fetch::budget::DIRECT;
use crate::browser::fetch::open::open;
use crate::browser::fetch::progress::{status, status_at, SHOWN_STEP};
use crate::browser::fetch::types::{Fetch, Phase};
use crate::browser::fetch::words::too_slow;
use crate::browser::net::mixnet::Way;

const RTT_MS: i64 = 2_000;
const TICK_MS: i64 = 50;
const SEG: usize = 1460;
/* Segments the sender keeps in flight a round. */
const FLIGHT: usize = 8;
const RTO_MS: i64 = 3_000;

fn answer(body_len: usize) -> Vec<u8> {
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\n\
         Content-Length: {body_len}\r\n\r\n"
    );
    [head.as_bytes(), &b"x".repeat(body_len)].concat()
}

/* Three in ten, as a fixed sequence so a run is the same each time. */
fn lost(n: usize) -> bool {
    (n.wrapping_mul(2_654_435_761) >> 9) % 10 < 3
}

/// When each segment of `wire` is handed on to the browser, from the
/// request: sent `FLIGHT` a round, each lost one sent again after the
/// timeouts it waits, nothing crossing while the link is `down`, and none
/// handed on before every one ahead of it has come.
fn schedule(wire: &[u8], round_ms: i64, down: std::ops::Range<i64>) -> Vec<(i64, Vec<u8>)> {
    let mut out: Vec<(i64, Vec<u8>)> = Vec::new();
    let mut ahead = 0i64;
    for (i, seg) in wire.chunks(SEG).enumerate() {
        let mut at = (i / FLIGHT) as i64 * round_ms + RTT_MS;
        let mut try_n = 0usize;
        while lost(i * 5 + try_n) || down.contains(&at) {
            at += RTO_MS << try_n.min(5);
            try_n += 1;
        }
        ahead = ahead.max(at);
        out.push((ahead, seg.to_vec()));
    }
    out
}

/// A download of `wire` over the link until it ends or `stop_ms`, and the
/// status lines it showed.
fn download(
    wire: &[u8],
    round_ms: i64,
    down: std::ops::Range<i64>,
    stop_ms: i64,
) -> (FakeWire, Fetch, Vec<String>) {
    let mut w = FakeWire::at(0);
    w.writable = true;
    let mut f = open(&mut w, url_of("http://10.0.2.2/file.bin"), None).expect("open");
    f.way = Way::Direct;
    let (mut sent_at, mut lines) = (None, Vec::new());
    let mut due = schedule(wire, round_ms, down).into_iter().peekable();
    while !f.ended() && w.now.get() < stop_ms {
        let now = w.now.get();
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
        if !f.ended() {
            let line = status_at(&f, w.now.get(), None);
            if lines.last() != Some(&line) {
                lines.push(line);
            }
        }
        w.advance(TICK_MS);
    }
    (w, f, lines)
}

#[test]
fn a_short_outage_is_ridden_out_and_the_file_comes_whole() {
    let wire = answer(128 * 1024);
    let (w, f, lines) = download(&wire, RTT_MS, 20_000..28_000, 300_000);
    assert_eq!((f.phase, f.error, f.truncated, f.cut), (Phase::Done, None, false, None));
    assert_eq!(f.received, wire.len(), "every byte");
    assert!(w.now.get() > 28_000, "the outage was crossed: {} ms", w.now.get());
    assert!(w.now.get() < DIRECT.total_ms, "inside the whole budget: {} ms", w.now.get());
    /* The line counted up while it came, and said so while the link was down. */
    assert!(lines.iter().any(|l| l == "Downloading 10.0.2.2: 64 KB so far"), "{lines:?}");
    let quiet = lines.iter().filter(|l| l.contains("nothing has come for")).count();
    assert!(quiet >= 4, "the outage was said: {lines:?}");
    assert!(lines.len() < 40, "a line a step, not a line a read: {}", lines.len());
}

#[test]
fn a_long_outage_ends_at_the_body_silent_budget_as_far_as_it_got() {
    let wire = answer(128 * 1024);
    let (w, f, lines) = download(&wire, RTT_MS, 10_000..200_000, 400_000);
    assert_eq!((f.phase, f.error, f.truncated, f.cut), (Phase::Done, None, true, Some("stalled")));
    assert!(f.received > 0 && f.received < wire.len(), "{}", f.received);
    let ended = w.now.get();
    let bound = 10_000 + RTO_MS + DIRECT.body_silent_ms + 4 * TICK_MS;
    assert!(ended < bound, "no hang: at {ended} ms");
    let last = lines.last().expect("lines");
    assert!(
        last.contains("nothing has come for 59 s") || last.contains("nothing has come for 60 s"),
        "{last}"
    );
    /* Cut, not slow: the words say how much came of how much. */
    let why = crate::browser::http::response::cut_short(&f.buf).words();
    assert!(why.contains("cut short") && why.contains(&format!("{}", 128 * 1024)), "{why}");
}

#[test]
fn the_body_waits_as_long_as_tcp_waits_before_it_sends_again() {
    /* net.tcp's longest wait before a lost segment goes again: the body
     * may be silent that long and still come. The first byte waits only
     * the shorter silent budget. */
    let tcp = include_str!("../../../capsule_net_tcp/src/tcp/constants.rs");
    assert!(tcp.contains("pub const RTO_MAX_MS: u32 = 60_000;"));
    assert_eq!(DIRECT.body_silent_ms, 60_000);
    assert_eq!(crate::browser::fetch::budget::TOR.body_silent_ms, 60_000);
    let nym = &crate::browser::fetch::budget::NYM;
    assert!(nym.body_silent_ms >= nym.silent_ms);
    const { assert!(DIRECT.silent_ms < DIRECT.body_silent_ms, "the first byte waits less") };
}

#[test]
fn a_link_too_slow_to_finish_ends_at_the_whole_budget_said_as_slow() {
    /* Every segment comes, one round in twenty seconds: never quiet for
     * the silent budget, never done inside the whole one. */
    let wire = answer(512 * 1024);
    let (w, f, _) = download(&wire, 3_000, 0..0, 300_000);
    assert_eq!((f.phase, f.error, f.truncated, f.cut), (Phase::Done, None, true, Some("too slow")));
    assert!(
        w.now.get() <= DIRECT.total_ms + 2 * TICK_MS,
        "at the whole budget: {} ms",
        w.now.get()
    );
    let crate::browser::http::response::refusal::Refusal::Short { got, declared } =
        crate::browser::http::response::cut_short(&f.buf)
    else {
        panic!("short")
    };
    let said = too_slow(f.way, &f.url.host, got, declared);
    assert!(said.contains("10.0.2.2 was still sending after 2 minutes"), "{said}");
    assert!(said.contains(&format!("of the {} bytes", 512 * 1024)), "{said}");
    assert!(said.contains("Try again on a faster connection."), "{said}");
}

#[test]
fn a_cut_download_is_told_by_why_it_was_cut() {
    let land = include_str!("../../../capsule_browser/src/browser/fetch/nav/commit_nav.rs");
    assert!(land.contains("let why = incomplete::cut_words(&raw, &job);"));
    let cut = include_str!("../../../capsule_browser/src/browser/fetch/incomplete.rs");
    assert!(cut.contains(
        "(Some(\"too slow\"), http::response::refusal::Refusal::Short { got, declared })"
    ));
    let expire = include_str!("../../../capsule_browser/src/browser/fetch/expire.rs");
    assert!(expire.contains("f.cut = (!whole).then_some(reason);"));
}

#[test]
fn the_plain_line_still_moves_only_with_the_phase() {
    let f = Fetch::new(url_of("http://10.0.2.2/"), 11, Phase::ReadBody, 0);
    assert_eq!(status(&f), "Downloading 10.0.2.2");
    let mut g = Fetch::new(url_of("http://10.0.2.2/"), 11, Phase::ReadBody, 0);
    g.received = SHOWN_STEP - 1;
    assert_eq!(status_at(&g, 0, None), "Downloading 10.0.2.2: 0 KB so far");
    g.received = 3 * SHOWN_STEP + 5;
    assert_eq!(status_at(&g, 1_999, None), "Downloading 10.0.2.2: 192 KB so far");
    assert_eq!(
        status_at(&g, 6_500, None),
        "Downloading 10.0.2.2: 192 KB so far, nothing has come for 6 s"
    );
}
