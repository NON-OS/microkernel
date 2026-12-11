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

//! The rules of the watch table, one test each, on the source of the capsule.

use crate::sockets::SocketKey;
use crate::watch::doorbell::{self, HEADER, MAX_ENTRIES};
use crate::watch::doorbell_read::{decode_header, entry, Bad};
use crate::watch::table::{self, Armed, Ready, Refused, ERR, HUP, READ, WRITE};

/// As net.sockets holds it: one watch per socket its table can hold.
const WATCH_CAP: usize = crate::bounds::TABLE_CAP;
type Watches = table::Watches<SocketKey, WATCH_CAP>;

const TID: u32 = 900;

fn key(handle: u32) -> SocketKey {
    SocketKey { pid: 40, handle }
}

fn take_all(w: &mut Watches, tid: u32) -> Vec<Ready> {
    let mut out = [Ready { token: 0, bits: 0 }; 16];
    let (n, more) = w.take(tid, 16, &mut out);
    assert!(!more);
    out[..n].to_vec()
}

fn harvest(w: &mut Watches, tid: u32) -> Option<(u64, Vec<Ready>, bool)> {
    let mut out = [Ready { token: 0, bits: 0 }; MAX_ENTRIES];
    w.harvest(tid, MAX_ENTRIES, &mut out).map(|(seq, n, more)| (seq, out[..n].to_vec(), more))
}

#[test]
fn watch_answers_the_level_and_arms_only_what_is_not_ready() {
    let mut w = Watches::new();
    assert_eq!(w.watch(key(1), READ | WRITE, 7, TID, WRITE), Ok(WRITE));
    // Already writable: no doorbell for it, the reply said so.
    assert_eq!(w.observe(key(1), WRITE), None);
    // Readable rises: that is news.
    assert_eq!(w.observe(key(1), READ | WRITE), Some(TID));
    let (_, got, more) = harvest(&mut w, TID).unwrap();
    assert_eq!(got, vec![Ready { token: 7, bits: READ }]);
    assert!(!more);
}

#[test]
fn a_rise_is_told_once_until_eagain_rearms_it() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    assert_eq!(w.observe(key(1), READ), Some(TID));
    let (seq, _, _) = harvest(&mut w, TID).unwrap();
    assert_eq!(w.arm(TID, seq), Armed::Acked);
    // Still readable, not re-armed: nothing new to say.
    assert_eq!(w.observe(key(1), READ), None);
    // The client read until EAGAIN: the next rise is news even though the
    // socket never stopped being readable between the two looks.
    w.rearm(key(1), READ);
    assert_eq!(w.observe(key(1), READ), Some(TID));
}

#[test]
fn rearm_only_covers_what_was_asked_for() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.rearm(key(1), WRITE);
    assert_eq!(w.observe(key(1), WRITE), None, "write was never asked for");
}

#[test]
fn hup_and_err_are_told_unasked_and_only_once() {
    let mut w = Watches::new();
    w.watch(key(1), WRITE, 3, TID, 0).unwrap();
    assert_eq!(w.observe(key(1), HUP), Some(TID));
    let (seq, got, _) = harvest(&mut w, TID).unwrap();
    assert_eq!(got, vec![Ready { token: 3, bits: HUP }]);
    let _ = w.arm(TID, seq);
    assert_eq!(w.observe(key(1), HUP | ERR), None, "told already");
}

#[test]
fn a_hup_the_watch_reply_carried_is_not_told_again() {
    let mut w = Watches::new();
    assert_eq!(w.watch(key(1), READ, 3, TID, HUP), Ok(HUP));
    assert_eq!(w.observe(key(1), HUP), None);
}

#[test]
fn one_doorbell_is_outstanding_per_waiter_until_its_arm() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.watch(key(2), READ, 2, TID, 0).unwrap();
    assert_eq!(w.observe(key(1), READ), Some(TID));
    let (seq, got, _) = harvest(&mut w, TID).unwrap();
    assert_eq!(got.len(), 1);
    // A second socket becomes ready while the first doorbell is out: it is
    // queued, and no second doorbell is due.
    assert_eq!(w.observe(key(2), READ), None);
    assert!(harvest(&mut w, TID).is_none(), "one outstanding at a time");
    // ARM lets it go, and the queued one is there to hand over.
    assert_eq!(w.arm(TID, seq), Armed::Acked);
    let (seq2, got, _) = harvest(&mut w, TID).unwrap();
    assert_eq!(got, vec![Ready { token: 2, bits: READ }]);
    assert_ne!(seq, seq2);
}

#[test]
fn another_threads_arm_touches_nothing() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.observe(key(1), READ);
    let (seq, _, _) = harvest(&mut w, TID).unwrap();
    assert_eq!(w.arm(TID + 1, seq), Armed::Unknown, "another thread's seq");
    assert_eq!(w.outstanding(TID), Some(seq));
    assert_eq!(w.arm(TID, seq), Armed::Acked);
    assert_eq!(w.arm(TID, seq), Armed::Resent, "the same ARM twice owes nothing");
    assert_eq!(take_all(&mut w, TID), vec![], "and hands nothing back");
}

/// The kernel drops a doorbell that lands while its thread waits on a
/// the reply of the call. The client then ARMs with a seq that is not the one out,
/// and what that doorbell carried comes back in the reply.
#[test]
fn a_lost_doorbell_is_handed_over_again_by_the_next_arm() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.watch(key(2), WRITE, 2, TID, 0).unwrap();
    w.observe(key(1), READ);
    let (_lost, _, _) = harvest(&mut w, TID).unwrap();
    w.observe(key(2), WRITE);
    assert_eq!(w.arm(TID, 0), Armed::Resent);
    assert_eq!(w.outstanding(TID), None);
    assert_eq!(
        take_all(&mut w, TID),
        vec![Ready { token: 1, bits: READ }, Ready { token: 2, bits: WRITE }]
    );
}

/// An ARM for the doorbell that did arrive clears what it carried: nothing
/// is handed over twice.
#[test]
fn an_acked_doorbell_is_not_handed_over_again() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.observe(key(1), READ);
    let (seq, got, _) = harvest(&mut w, TID).unwrap();
    assert_eq!(got, vec![Ready { token: 1, bits: READ }]);
    assert_eq!(w.arm(TID, seq), Armed::Acked);
    assert_eq!(take_all(&mut w, TID), vec![]);
}

#[test]
fn take_hands_over_synchronously_and_leaves_nothing_outstanding() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.observe(key(1), READ);
    let mut out = [Ready { token: 0, bits: 0 }; 4];
    assert_eq!(w.take(TID, 4, &mut out), (1, false));
    assert_eq!(w.outstanding(TID), None);
}

#[test]
fn harvest_stops_at_max_and_says_more_is_left() {
    let mut w = Watches::new();
    for h in 1..=5 {
        w.watch(key(h), READ, u64::from(h), TID, 0).unwrap();
        w.observe(key(h), READ);
    }
    let mut out = [Ready { token: 0, bits: 0 }; 8];
    let (seq, n, more) = w.harvest(TID, 3, &mut out).unwrap();
    assert_eq!((n, more), (3, true));
    let _ = w.arm(TID, seq);
    let (_, n, more) = w.harvest(TID, 3, &mut out).unwrap();
    assert_eq!((n, more), (2, false));
}

#[test]
fn unwatch_drops_what_was_pending_and_the_idle_waiter() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.observe(key(1), READ);
    assert!(w.unwatch(key(1)));
    assert!(harvest(&mut w, TID).is_none());
    assert_eq!((w.watching(), w.waiters()), (0, 0));
    assert!(!w.unwatch(key(1)), "twice");
}

#[test]
fn a_gone_process_leaves_nothing_behind() {
    let mut w = Watches::new();
    w.watch(SocketKey { pid: 40, handle: 1 }, READ, 1, TID, 0).unwrap();
    w.watch(SocketKey { pid: 41, handle: 1 }, READ, 2, TID + 1, 0).unwrap();
    w.forget(|k| k.pid == 40);
    assert_eq!((w.watching(), w.waiters()), (1, 1));
}

#[test]
fn interest_must_be_read_or_write_and_nothing_else() {
    let mut w = Watches::new();
    assert_eq!(w.watch(key(1), 0, 1, TID, 0), Err(Refused::BadInterest));
    assert_eq!(w.watch(key(1), HUP, 1, TID, 0), Err(Refused::BadInterest));
    assert_eq!(w.watch(key(1), READ | 0x80, 1, TID, 0), Err(Refused::BadInterest));
}

#[test]
fn the_table_is_bounded_and_refuses_past_it() {
    let mut w = Watches::new();
    for h in 0..WATCH_CAP as u32 {
        w.watch(SocketKey { pid: h, handle: 1 }, READ, 0, h, 0).unwrap();
    }
    assert_eq!(w.watch(SocketKey { pid: 9999, handle: 1 }, READ, 0, 1, 0), Err(Refused::Full));
    // Re-watching a socket already held still works at the bound.
    assert!(w.watch(SocketKey { pid: 0, handle: 1 }, WRITE, 0, 0, 0).is_ok());
}

#[test]
fn a_doorbell_round_trips_through_its_wire_form() {
    let entries: Vec<Ready> = (0..MAX_ENTRIES as u64)
        .map(|t| Ready { token: t.wrapping_mul(0x9E37_79B9_7F4A_7C15), bits: (t % 15 + 1) as u8 })
        .collect();
    let mut buf = vec![0u8; HEADER + 12 * MAX_ENTRIES];
    let n = doorbell::encode(4460, 77, true, &entries, &mut buf).unwrap();
    assert_eq!(n, buf.len());
    let h = decode_header(&buf).unwrap();
    assert_eq!((h.port, h.seq, h.count, h.more), (4460, 77, MAX_ENTRIES as u16, true));
    for (i, e) in entries.iter().enumerate() {
        assert_eq!(entry(&buf, &h, i as u16), Some(*e));
    }
    assert_eq!(entry(&buf, &h, h.count), None);
}

#[test]
fn a_doorbell_that_is_short_or_wrong_is_refused() {
    let mut buf = vec![0u8; HEADER + 12];
    let n = doorbell::encode(1, 1, false, &[Ready { token: 9, bits: READ }], &mut buf).unwrap();
    assert_eq!(decode_header(&buf[..HEADER - 1]), Err(Bad::Short));
    assert_eq!(decode_header(&buf[..n - 1]), Err(Bad::Truncated));
    let mut bad = buf.clone();
    bad[0] ^= 1;
    assert_eq!(decode_header(&bad), Err(Bad::Magic));
    let mut bad = buf.clone();
    bad[4] = 2;
    assert_eq!(decode_header(&bad), Err(Bad::Version));
    let mut bad = buf.clone();
    bad[20] = 2;
    assert_eq!(decode_header(&bad), Err(Bad::Flags));
    let mut bad = buf.clone();
    bad[18..20].copy_from_slice(&(MAX_ENTRIES as u16 + 1).to_le_bytes());
    assert_eq!(decode_header(&bad), Err(Bad::TooMany));
    // Too many entries to write, or no room: refused, nothing half written.
    let many = vec![Ready { token: 0, bits: READ }; MAX_ENTRIES + 1];
    assert_eq!(doorbell::encode(1, 1, false, &many, &mut vec![0; 8192]), None);
    assert_eq!(doorbell::encode(1, 1, false, &many[..1], &mut [0u8; HEADER]), None);
}

#[test]
fn an_entry_with_undefined_or_no_bits_is_refused() {
    let mut buf = vec![0u8; HEADER + 12];
    doorbell::encode(1, 1, false, &[Ready { token: 9, bits: READ }], &mut buf).unwrap();
    let h = decode_header(&buf).unwrap();
    buf[HEADER + 8] = 0x10;
    assert_eq!(entry(&buf, &h, 0), None);
    buf[HEADER + 8] = 0;
    assert_eq!(entry(&buf, &h, 0), None);
    buf[HEADER + 8] = READ;
    buf[HEADER + 9] = 1;
    assert_eq!(entry(&buf, &h, 0), None, "bits above the low byte");
}

/// Found by the model run: a waiter dropped and made again started its
/// numbers over, so an ARM for an old doorbell could clear a new one.
#[test]
fn a_doorbell_number_is_never_handed_out_twice() {
    let mut w = Watches::new();
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.observe(key(1), READ);
    let (first, _, _) = harvest(&mut w, TID).unwrap();
    w.unwatch(key(1));
    assert_eq!(w.waiters(), 0, "nothing watched, nothing kept");
    w.watch(key(1), READ, 1, TID, 0).unwrap();
    w.observe(key(1), READ);
    let (second, _, _) = harvest(&mut w, TID).unwrap();
    assert_ne!(first, second);
    assert_eq!(w.arm(TID, first), Armed::Resent, "an old ARM never vouches for a new doorbell");
    assert_eq!(take_all(&mut w, TID), vec![Ready { token: 1, bits: READ }]);
}

/// Waiter slots cannot be held by threads that watch nothing: a waiter
/// goes with its last watch even with a doorbell out.
#[test]
fn a_waiter_watching_nothing_holds_no_slot() {
    let mut w = Watches::new();
    for t in 0..WATCH_CAP as u32 {
        w.watch(key(1), READ, 1, 2000 + t, 0).unwrap();
        w.observe(key(1), READ);
        harvest(&mut w, 2000 + t).unwrap();
        w.unwatch(key(1));
    }
    assert_eq!((w.watching(), w.waiters()), (0, 0));
    assert!(w.watch(key(2), READ, 2, TID, 0).is_ok());
}

#[test]
fn key_at_names_each_watched_key_and_nothing_else() {
    let mut w = Watches::new();
    let a = SocketKey { pid: 7, handle: 1 };
    let b = SocketKey { pid: 7, handle: 2 };
    w.watch(a, READ, 1, 70, 0).unwrap();
    w.watch(b, WRITE, 2, 70, 0).unwrap();
    w.unwatch(a);
    let keys: Vec<SocketKey> = (0..WATCH_CAP + 4).filter_map(|i| w.key_at(i)).collect();
    assert_eq!(keys, vec![b]);
}
