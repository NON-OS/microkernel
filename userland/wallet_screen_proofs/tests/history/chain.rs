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

//! Token payments read back from the chain: the blocks asked for next to
//! each other with none left out, the answer taken only whole and only from
//! the network's own coins, and a reading that stops where it must.

use wallet_screen_proofs::wallet::history::chain::{
    answer, next, read_too, request, Stretch, Who, PAGE_MOST, SETTLED, TRANSFER,
};
use wallet_screen_proofs::wallet::history::file::Span;
use wallet_screen_proofs::wallet::history::seen::SEEN_MAX;
use wallet_screen_proofs::wallet::history::{reading, Seen, Way};
use wallet_screen_proofs::wallet::state::{new_state, State};

use crate::ME;

const NOX: [u8; 20] = [0xaa; 20];
const USDC: [u8; 20] = [0xbb; 20];
const WHO: Who = Who { chain: 1, me: ME, coins: [(1, NOX), (2, USDC)] };
const PAGE: Stretch = Stretch { from: 100, to: 199, older: true };

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// A transfer of `amount` at `token`, as a node lists it.
fn log(token: [u8; 20], from: [u8; 20], to: [u8; 20], amount: u128, block: u64) -> String {
    let word = |a: [u8; 20]| format!("0x{}{}", "0".repeat(24), hex(&a));
    format!(
        "{{\"address\":\"0x{}\",\"topics\":[\"0x{}\",\"{}\",\"{}\"],\"data\":\"0x{:064x}\",\
         \"blockNumber\":\"0x{block:x}\",\"transactionHash\":\"0x{}\",\"removed\":false}}",
        hex(&token),
        hex(&TRANSFER),
        word(from),
        word(to),
        amount,
        "4d".repeat(32)
    )
}

fn reply(chain: u64, head: u64, out: &str, into: &str) -> String {
    let one = |id: u64, r: String| format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{r}}}");
    let parts = [
        one(11, format!("[{into}]")),
        one(1, format!("\"0x{chain:x}\"")),
        one(10, format!("[{out}]")),
        one(2, format!("\"0x{head:x}\"")),
    ];
    format!("[{}]", parts.join(","))
}

fn read(out: &str, into: &str) -> Option<Vec<Seen>> {
    answer(reply(1, 1_000, out, into).as_bytes(), &WHO, &PAGE, PAGE_MOST, 100_000)
}

#[test]
fn the_blocks_asked_for_meet_with_none_left_out_and_none_twice() {
    let head = 1_000_000;
    let (mut span, mut seen, mut head_now) = (None::<Span>, Vec::new(), head);
    for step in 0..40 {
        if step == 5 {
            head_now += 70_000;
        }
        let Some(s) = next(span.as_ref(), head_now, PAGE_MOST) else { break };
        assert!(s.to - s.from < PAGE_MOST * 4 && s.to + SETTLED <= head_now);
        seen.push((s.from, s.to));
        span = Some(read_too(span.as_ref(), &s, 1, ME));
    }
    assert_eq!(next(span.as_ref(), head_now, PAGE_MOST), None, "read to the first block");
    seen.sort_unstable();
    assert_eq!((seen[0].0, seen[seen.len() - 1].1), (0, head_now - SETTLED));
    assert!(seen.windows(2).all(|w| w[0].1 + 1 == w[1].0), "{seen:?}");
    assert_eq!(next(None, SETTLED - 1, PAGE_MOST), None, "no settled block yet");
}

#[test]
fn payments_both_ways_become_rows_and_a_transfer_of_nothing_does_not() {
    let (a, b) = ([1; 20], [2; 20]);
    let out = [log(USDC, ME, a, 5, 100), log(USDC, ME, b, 0, 101), log(NOX, ME, ME, 9, 102)];
    let into = [log(NOX, b, ME, 7, 199), log(NOX, ME, ME, 9, 102), log(NOX, b, ME, 0, 103)];
    let rows = read(&out.join(","), &into.join(",")).expect("whole");
    let got: Vec<_> = rows.iter().map(|r| (r.way, r.asset, r.amount, r.block, r.at_s)).collect();
    assert_eq!(
        got,
        [
            (Way::TokenOut(a), 2, 5, 100, 100_000 - 900 * 12),
            (Way::TokenOut(ME), 1, 9, 102, 100_000 - 898 * 12),
            (Way::TokenIn(b), 1, 7, 199, 100_000 - 801 * 12),
        ]
    );
    assert!(rows.iter().all(|r| r.hash == [0x4d; 32] && r.me == ME));
}

#[test]
fn an_answer_that_is_not_what_was_asked_is_refused_whole() {
    let good = log(NOX, [2; 20], ME, 7, 150);
    assert_eq!(read("", &good).map(|r| r.len()), Some(1));
    for bad in [
        log([0xcc; 20], [2; 20], ME, 7, 150),
        log(NOX, [2; 20], [3; 20], 7, 150),
        log(NOX, [2; 20], ME, 7, 99),
        log(NOX, [2; 20], ME, 7, 200),
        good.replace(&hex(&TRANSFER), &"11".repeat(32)),
        good.replace(&format!("0x{:064x}", 7), &format!("0x1{:063x}", 7)),
    ] {
        assert_eq!(read("", &format!("{good},{bad}")), None, "{bad}");
    }
    let whole = |r: String| answer(r.as_bytes(), &WHO, &PAGE, PAGE_MOST, 0);
    assert!(whole(reply(1, 1_000, "", "")).is_some());
    assert_eq!(whole(reply(5, 1_000, "", "")), None, "another network");
    assert_eq!(whole(reply(1, 198, "", "")), None, "a node behind the blocks asked");
    let refused =
        reply(1, 1_000, "", "").replace("\"id\":11,\"result\":[]", "\"id\":11,\"error\":{}");
    assert_eq!(whole(refused), None, "a page not listed is not an empty page");
    let asked = String::from_utf8(request(&WHO, &PAGE, 50)).expect("text");
    assert_eq!(asked.matches("eth_getLogs").count(), 4, "two pages, both ways");
}

fn reader() -> (State, Who) {
    let mut s = new_state();
    s.acct.address = ME;
    let who = Who { chain: wallet_screen_proofs::wallet::chain::current().id, ..WHO };
    reading::start(&mut s);
    (s, who)
}

#[test]
fn a_node_that_refuses_is_asked_for_less_and_then_said() {
    let (mut s, who) = reader();
    let mut page = PAGE_MOST;
    for _ in 0..3 {
        reading::took(&mut s, &who, &PAGE, page, None);
        assert!(reading::on(&s));
        page = s.history.reading.expect("on").page;
    }
    reading::took(&mut s, &who, &PAGE, page, None);
    assert_eq!((reading::on(&s), s.history.said), (false, Some(reading::REFUSED)));
    assert_eq!(reading::span(&s), None, "nothing is taken as read");
}

#[test]
fn a_full_list_stops_the_reading_and_what_the_wallet_sent_is_not_listed_twice() {
    let (mut s, who) = reader();
    let row = |n: u64| Seen {
        chain: who.chain,
        me: ME,
        way: Way::TokenIn([2; 20]),
        asset: 1,
        amount: 1,
        block: n,
        at_s: n,
        hash: [n as u8; 32],
    };
    s.broadcast.sent.list.push(wallet_screen_proofs::wallet::send::sent::Sent {
        chain: who.chain,
        ..crate::sent(9, crate::Act::Pay, crate::Fate::Waiting)
    });
    let rows: Vec<Seen> = (1..=SEEN_MAX as u64).map(row).collect();
    reading::took(&mut s, &who, &PAGE, PAGE_MOST, Some(&rows));
    assert_eq!(s.history.seen.len(), SEEN_MAX - 1, "the one it sent is left out");
    assert_eq!(reading::span(&s).map(|x| (x.low, x.high)), Some((100, 199)));
    let older = Stretch { from: 50, to: 99, older: true };
    reading::took(&mut s, &who, &older, PAGE_MOST, Some(&[row(200), row(201)]));
    assert_eq!((reading::on(&s), s.history.said), (false, Some(reading::FULL)));
    assert_eq!((s.history.seen.len(), s.history.dropped), (SEEN_MAX - 1, 0));
    /* A newer payment always finds room: the oldest row goes, and counts. */
    reading::start(&mut s);
    let newer = Stretch { from: 200, to: 300, older: false };
    reading::took(&mut s, &who, &newer, PAGE_MOST, Some(&[row(202), row(203)]));
    assert_eq!((s.history.seen.len(), s.history.dropped), (SEEN_MAX, 1));
    /* An answer for an account no longer open is not taken. */
    let other = Who { me: [8; 20], ..who };
    reading::took(&mut s, &other, &newer, PAGE_MOST, Some(&[row(210)]));
    assert_eq!(s.history.seen.last().map(|r| r.block), Some(203));
}
