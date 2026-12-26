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

//! The history the wallet keeps: every row comes back as it was, the file
//! says nothing of how many there are and opens for one wallet alone, an
//! older copy or a missing one is noticed, a power cut at any step leaves a
//! list that is trusted, nothing is written on a boot that keeps nothing,
//! and what is forgotten is gone from the disk.

mod chain;
mod going;

use wallet_screen_proofs::wallet::history::book::{forget, put, take, Amiss, Shelf, Wrote};
use wallet_screen_proofs::wallet::history::file::{body, opened, sealed, Rows, Span, FILE_LEN};
use wallet_screen_proofs::wallet::history::seen::{dated, merge, SEEN_MAX};
use wallet_screen_proofs::wallet::history::{pool, Seen, Way};
use wallet_screen_proofs::wallet::send::sent::{
    Act, Did, Fate, Ledger, Payee, Sent, Word, SENT_MAX,
};

const KEY: [u8; 32] = [3; 32];
const ME: [u8; 20] = [7; 20];

fn sent(n: u8, act: Act, fate: Fate) -> Sent {
    let to = match act {
        Act::PayPrivately => Payee::Private(*b"nox1bgfdm", *b"ui4crrow"),
        _ => Payee::Account([n; 20]),
    };
    Sent {
        chain: 1,
        from: ME,
        signer: matches!(act, Act::Dispute | Act::PayPrivately).then_some([n ^ 9; 20]),
        nonce: u64::from(n),
        hash: [n; 32],
        at_ms: 5,
        at_s: Some(1_800_000_000 + u64::from(n)),
        eth_cost: u128::MAX - 1,
        token: n.is_multiple_of(2).then_some((1, u128::from(n) << 90)),
        did: Did { act, asset: 2, amount: 3_000_000_000_000_001, to, fee_cap: 77 },
        fate,
        misses: 0,
        word: [Word::Taken, Word::Taken, Word::Sending, Word::Unknown][usize::from(n % 4)],
    }
}

fn seen(n: u64, way: Way) -> Seen {
    let at_s = 1_800_000_000 + n;
    Seen { chain: 1, me: ME, way, asset: 1, amount: 1 << 100, block: n, at_s, hash: [9; 32] }
}

fn rows() -> Rows {
    let acts = [
        (Act::Pay, Fate::Waiting),
        (Act::PayPrivately, Fate::InBlock { block: 9, ok: true }),
        (Act::Withdraw, Fate::InBlock { block: 8, ok: false }),
        (Act::Deposit, Fate::Confirmed { ok: true }),
        (Act::Insert, Fate::Confirmed { ok: false }),
        (Act::AllowPool, Fate::Replaced),
        (Act::AllowStaking, Fate::Dropped),
        (Act::Stake, Fate::Waiting),
        (Act::Unstake, Fate::Waiting),
        (Act::Publish, Fate::Waiting),
        (Act::Dispute, Fate::Waiting),
        (Act::Refund, Fate::Confirmed { ok: true }),
        (Act::Settle, Fate::NotSent),
        (Act::Claim, Fate::InBlock { block: 7, ok: true }),
    ];
    let one = |(n, (act, fate)): (usize, (Act, Fate))| (sent(n as u8, act, fate), n == 9);
    let ways =
        [Way::PoolPublic(4), Way::PoolPrivate(12), Way::TokenIn([1; 20]), Way::TokenOut([2; 20])];
    Rows {
        sent: acts.into_iter().enumerate().map(one).collect(),
        seen: ways.into_iter().zip(1..).map(|(w, n)| seen(n, w)).collect(),
        spans: vec![Span { chain: 1, me: ME, low: 5, high: 9 }],
        dropped: 4,
        since: 11,
    }
}

/// A disk whose power goes after `left` more writes.
#[derive(Default, Clone)]
struct Disk {
    file: Vec<u8>,
    mark: u64,
    off: bool,
    left: Option<u8>,
    wrote: u32,
}

impl Disk {
    fn power(&mut self) -> bool {
        self.wrote += 1;
        match &mut self.left {
            None => true,
            Some(0) => false,
            Some(n) => {
                *n -= 1;
                true
            }
        }
    }
}

impl Shelf for Disk {
    fn keeps(&self) -> bool {
        !self.off
    }
    fn read(&mut self) -> Option<Vec<u8>> {
        Some(self.file.clone())
    }
    fn write(&mut self, file: &[u8]) -> bool {
        let on = self.power();
        if on {
            self.file = file.to_vec();
        }
        on
    }
    fn mark(&mut self, mark: u64) -> bool {
        let on = self.power();
        if on {
            self.mark = mark;
        }
        on
    }
    fn nonce(&mut self) -> Option<[u8; 12]> {
        Some([self.wrote as u8; 12])
    }
}

fn boot(d: &mut Disk) -> (u64, Result<Rows, Amiss>) {
    let mark = d.mark;
    take(d, &KEY, &ME, mark, 5).expect("the disk answers")
}

#[test]
fn every_row_comes_back_as_it_was() {
    let r = rows();
    let file = sealed(&KEY, &[1; 12], &ME, &body(&r, 42));
    assert_eq!(opened(&KEY, &ME, &file, 5), Some((42, r)));
}

#[test]
fn the_file_is_one_length_and_shows_none_of_what_it_holds() {
    let full = sealed(&KEY, &[1; 12], &ME, &body(&rows(), 1));
    let none = sealed(&KEY, &[1; 12], &ME, &body(&Rows::default(), 1));
    assert_eq!((full.len(), none.len()), (FILE_LEN, FILE_LEN));
    let clear = |f: &[u8]| f.windows(8).any(|w| w == &ME[..8] || w == b"nox1bgfd" || w == [0; 8]);
    assert!(!clear(&full) && !clear(&none));
}

#[test]
fn another_wallet_another_key_or_a_changed_byte_opens_nothing() {
    let file = sealed(&KEY, &[1; 12], &ME, &body(&rows(), 1));
    assert_eq!(opened(&KEY, &[8; 20], &file, 5), None);
    assert_eq!(opened(&[4; 32], &ME, &file, 5), None);
    for at in [0, 4, 16, 90, FILE_LEN / 2, FILE_LEN - 1] {
        let mut bad = file.clone();
        bad[at] ^= 1;
        assert_eq!(opened(&KEY, &ME, &bad, 5), None, "byte {at}");
    }
    assert_eq!(opened(&KEY, &ME, &file[..FILE_LEN - 1], 5), None);
}

#[test]
fn an_older_copy_a_missing_one_and_a_strange_one_are_noticed() {
    let mut d = Disk::default();
    assert_eq!(boot(&mut d), (0, Ok(Rows::default())), "none was ever written");
    let mut mark = 0;
    assert_eq!(put(&mut d, &KEY, &ME, &mut mark, &rows()), Wrote::Done);
    let first = d.file.clone();
    assert_eq!(put(&mut d, &KEY, &ME, &mut mark, &rows()), Wrote::Done);
    assert_eq!((mark, d.mark), (2, 2));
    assert_eq!(boot(&mut d), (2, Ok(rows())));
    let second = std::mem::replace(&mut d.file, first);
    assert_eq!(boot(&mut d), (2, Err(Amiss::Older)));
    d.file = Vec::new();
    assert_eq!(boot(&mut d), (2, Err(Amiss::Missing)));
    d.file = second;
    d.file[60] ^= 1;
    assert_eq!(boot(&mut d), (2, Err(Amiss::Broken)));
    /* The next one written is above every copy of the old. */
    assert_eq!(put(&mut d, &KEY, &ME, &mut mark, &rows()), Wrote::Done);
    assert_eq!(boot(&mut d), (3, Ok(rows())));
}

#[test]
fn a_power_cut_at_any_write_leaves_the_old_list_or_the_new_one() {
    let (old, new) = (Rows { dropped: 1, ..rows() }, rows());
    for left in 0..=2 {
        let mut d = Disk::default();
        let mut mark = 0;
        put(&mut d, &KEY, &ME, &mut mark, &old);
        d.left = Some(left);
        let wrote = put(&mut d, &KEY, &ME, &mut mark, &new);
        assert_eq!(wrote == Wrote::Done, left == 2, "{left}");
        let want = if left == 0 { &old } else { &new };
        assert_eq!(boot(&mut d).1.as_ref(), Ok(want), "{left}");
    }
}

#[test]
fn a_boot_that_keeps_nothing_writes_nothing() {
    let mut d = Disk { off: true, ..Disk::default() };
    let mut mark = 0;
    assert_eq!(put(&mut d, &KEY, &ME, &mut mark, &rows()), Wrote::Nothing);
    assert_eq!((d.wrote, mark), (0, 0));
}

#[test]
fn a_forgotten_history_is_gone_and_no_copy_of_it_comes_back() {
    let day = 1_800_000_500;
    let mut d = Disk::default();
    let mut mark = 0;
    put(&mut d, &KEY, &ME, &mut mark, &rows());
    let copy = d.file.clone();
    assert!(forget(&mut d, &mut mark, day));
    assert_eq!(d.file, vec![0; FILE_LEN], "zeros in its place");
    let since = Rows { since: day, ..Rows::default() };
    assert_eq!(boot(&mut d).1, Ok(since.clone()), "nothing owed, and the day kept");
    let clean = std::mem::replace(&mut d.file, copy);
    assert_eq!(boot(&mut d).1, Err(Amiss::Older));
    d.file = clean;
    assert_eq!(put(&mut d, &KEY, &ME, &mut mark, &since), Wrote::Done);
    assert_eq!(boot(&mut d), (day + 1, Ok(since)));
    /* A disk that does not take the zeros forgets nothing. */
    d.left = Some(0);
    let before = mark;
    assert!(!forget(&mut d, &mut mark, day));
    assert_eq!((mark, boot(&mut d).1.is_ok()), (before, true));
}

#[test]
fn a_restored_payment_is_followed_again_from_its_own_day_and_holds_its_nonce() {
    let now_s = 1_800_000_100;
    let mut l = Ledger::default();
    l.record(sent(20, Act::Pay, Fate::Waiting));
    let kept =
        vec![(sent(7, Act::Pay, Fate::Waiting), true), (sent(20, Act::Pay, Fate::Dropped), false)];
    l.restore(kept, 1_000, now_s);
    assert_eq!(l.list.iter().map(|s| s.nonce).collect::<Vec<_>>(), [7, 20]);
    assert_eq!(l.list[0].at_ms, 1_000 - 93_000);
    assert_eq!(l.list[1].fate, Fate::Waiting, "what this boot knows stands");
    assert_eq!(l.publisher, [[7; 32]]);
    let mut l = Ledger::default();
    l.restore(vec![(sent(7, Act::Pay, Fate::Waiting), false)], 1_000, 0);
    assert_eq!(l.next_nonce(1, &ME, 2), Some(8), "never signed twice after a restart");
    assert_eq!(l.list[0].at_ms, 1_000, "no clock: waited for from now");
}

#[test]
fn the_lists_keep_their_newest_and_count_what_went() {
    let mut list = Vec::new();
    let many: Vec<Seen> = (1..=SEEN_MAX as u64 + 3).map(|n| seen(n, Way::PoolPublic(n))).collect();
    assert_eq!(merge(&mut list, &many), 3);
    assert_eq!((list.len(), list[0].block), (SEEN_MAX, 4));
    /* A leaf read again takes its own place and its first date. */
    let again = Seen { at_s: 1_900_000_000, block: 50, ..seen(9, Way::PoolPublic(9)) };
    assert_eq!(merge(&mut list, &[again]), 0);
    let nine: Vec<&Seen> = list.iter().filter(|s| s.way == Way::PoolPublic(9)).collect();
    assert_eq!((nine.len(), nine[0].block, nine[0].at_s), (1, 50, 1_800_000_009));
    let sent: Vec<_> =
        (0..SENT_MAX as u8 + 1).map(|n| (sent(n, Act::Pay, Fate::Dropped), false)).collect();
    let file = sealed(&KEY, &[1; 12], &ME, &body(&Rows { sent, ..Rows::default() }, 1));
    let (_, back) = opened(&KEY, &ME, &file, 5).expect("opens");
    assert_eq!((back.sent.len(), back.sent[0].0.nonce), (SENT_MAX, 1));
}

#[test]
fn the_shields_list_becomes_rows_or_is_refused_whole() {
    let coin = |a: &[u8; 20]| (*a == [0; 20]).then_some(0);
    let eth = format!("0x{}", "00".repeat(20));
    let read = |got: &str| {
        let text = format!("open=1\nread_to=1000\nolder=2\ngot={eth}|{got}\n");
        pool::arrived(&text, 1, ME, 50_000, coin)
    };
    let a = read("5|100|900|private|12").expect("reads");
    let want = Way::PoolPrivate(12);
    let row = Seen {
        chain: 1,
        me: ME,
        way: want,
        asset: 0,
        amount: 500,
        block: 900,
        at_s: 48_800,
        hash: [0; 32],
    };
    assert_eq!((a.rows, a.older), (vec![row], 2));
    assert_eq!(read("5||900|public|0").expect("reads").rows, [], "no unit yet");
    for bad in
        ["5|100|900|other|1", "5|100|900|public", "x|100|900|public|1", "5|100|900|public|1|2"]
    {
        assert_eq!(read(bad), None, "{bad}");
    }
    assert_eq!(pool::arrived("open=0\n", 1, ME, 0, coin), None);
    let unread = pool::arrived("open=1\n", 1, ME, 0, coin).expect("open");
    assert!(unread.rows.is_empty());
    assert_eq!((dated(90, 100, 0), dated(90, 100, 1_000)), (0, 880));
}
