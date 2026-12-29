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

//! The keep role's writer (capsule_linux/src/linux/keep/rule.rs) over a
//! data volume in memory that links a file only when it is whole and its
//! hash is the one named, as the kernel's feed does, and that can lose its
//! power before any one of its steps: a file said to be on the disk is
//! there whole, and nothing else of the run's is ever linked.

use std::collections::BTreeMap;

use crate::linux::keep::record::MAGIC;
use crate::linux::keep::rule::{stand, Fault, Heads, Stand, Volume, Writer, FILE_MAX, FORGET_PAST};
use crate::linux::keep::wire::*;

/// The volume's own hash, standing in for SHA-256 here.
fn hash(b: &[u8]) -> [u8; 32] {
    *blake3::hash(b).as_bytes()
}

/// A stream begun: its name, the hash named, its total and what came.
type Stream = (Vec<u8>, [u8; 32], u64, Vec<u8>);

#[derive(Default)]
struct Mem {
    linked: BTreeMap<Vec<u8>, Vec<u8>>,
    stream: Option<Stream>,
    /// Steps taken, and the step before which the power goes.
    steps: usize,
    cut_at: Option<usize>,
    /// The next feed fails, as a volume that is full does.
    fail_feed: bool,
}

impl Mem {
    fn step(&mut self) -> Result<(), Fault> {
        self.steps += 1;
        if self.cut_at.is_some_and(|at| self.steps > at) {
            // A cut: the stream fed so far is gone; what is linked stays.
            self.stream = None;
            return Err(Fault);
        }
        Ok(())
    }
}

impl Volume for Mem {
    fn begin(&mut self, name: &[u8], sha: &[u8; 32], total: u64) -> Result<(), Fault> {
        self.step()?;
        // One stream for each caller, as the kernel holds it.
        // The kernel links a new file only under a name that is free.
        if self.stream.is_some() || self.linked.contains_key(name) {
            return Err(Fault);
        }
        self.stream = Some((name.to_vec(), *sha, total, Vec::new()));
        Ok(())
    }
    fn feed(&mut self, chunk: &[u8]) -> Result<(), Fault> {
        self.step()?;
        if core::mem::take(&mut self.fail_feed) {
            return Err(Fault);
        }
        self.stream.as_mut().ok_or(Fault)?.3.extend_from_slice(chunk);
        Ok(())
    }
    fn end(&mut self, keep: bool) -> Result<(), Fault> {
        self.step()?;
        let (name, sha, total, bytes) = self.stream.take().ok_or(Fault)?;
        if !keep {
            return Ok(());
        }
        if bytes.len() as u64 != total || hash(&bytes) != sha {
            return Err(Fault);
        }
        self.linked.insert(name, bytes);
        Ok(())
    }
    fn remove(&mut self, name: &[u8]) -> Result<(), Fault> {
        self.step()?;
        self.linked.remove(name);
        Ok(())
    }
}

impl Heads for Mem {
    fn head(&mut self, name: &[u8], want: usize) -> Result<Option<Vec<u8>>, Fault> {
        if self.cut_at.is_some_and(|at| self.steps >= at) {
            return Err(Fault);
        }
        Ok(self.linked.get(name).map(|b| b[..want.min(b.len())].to_vec()))
    }
}

/// A record's bytes with the head a restart reads: its magic and number.
fn rec(seq: u64, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::from(&MAGIC[..]);
    out.extend_from_slice(&seq.to_le_bytes());
    out.extend_from_slice(&[7u8; 12]);
    out.extend_from_slice(body);
    out
}

const HOME: [u8; 8] = [0xab, 0xcd, 0, 1, 2, 3, 4, 5];

/// Every chunk of `bytes` as delta or snapshot `seq`, `step` bytes at a
/// time; the answers, in order.
fn put_all(w: &mut Writer, m: &mut Mem, kind: u8, seq: u64, bytes: &[u8], step: usize) -> Vec<u8> {
    let sha = hash(bytes);
    let mut out = Vec::new();
    let mut at = 0;
    loop {
        let chunk = &bytes[at..(at + step).min(bytes.len())];
        let p = Put { kind, seq, offset: at as u64, total: bytes.len() as u64, sha, chunk };
        let a = w.answer(m, true, PUT, &put_body(&p).unwrap());
        out.push(a);
        at += chunk.len();
        if a != OK || at >= bytes.len() {
            return out;
        }
    }
}

#[test]
fn a_delta_fed_in_chunks_is_on_the_disk_only_once_linked() {
    let (mut w, mut m) = (Writer::new(HOME, Stand::default()), Mem::default());
    let bytes: Vec<u8> = (0..10_000u32).map(|i| i as u8).collect();
    let answers = put_all(&mut w, &mut m, DELTA, 1, &bytes, 4096);
    assert_eq!(answers, vec![OK, OK, ON_DISK]);
    assert_eq!(m.linked[&name(&HOME, DELTA, 1)], bytes);
    assert_eq!(w.stand(), Stand { snapshot: None, last: Some(1) });
}

#[test]
fn the_name_is_the_homes_own_and_within_the_volume_rule() {
    assert_eq!(name(&HOME, DELTA, 0x1f), b"/h-abcd000102030405-d000000000000001f");
    assert_eq!(name(&HOME, SNAPSHOT, 0x1f), b"/h-abcd000102030405-s1");
    assert_eq!(name(&HOME, SNAPSHOT, 0x20), b"/h-abcd000102030405-s0");
    for n in [name(&HOME, DELTA, u64::MAX), name(&HOME, SNAPSHOT, 3)] {
        assert!(n.len() <= 64);
        assert!(n[1..].iter().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-'));
    }
    assert_ne!(name(&HOME, DELTA, 1), name(&HOME, SNAPSHOT, 1));
}

#[test]
fn only_the_run_role_is_answered() {
    let (mut w, mut m) = (Writer::new(HOME, Stand::default()), Mem::default());
    let p = Put { kind: DELTA, seq: 1, offset: 0, total: 1, sha: hash(b"x"), chunk: b"x" };
    assert_eq!(w.answer(&mut m, false, PUT, &put_body(&p).unwrap()), E_ACCES);
    assert_eq!(w.answer(&mut m, false, DROP, &drop_body(DELTA, 1)), E_ACCES);
    assert_eq!(m.steps, 0, "the volume is not asked");
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&p).unwrap()), ON_DISK);
}

#[test]
fn numbers_only_rise_and_chunks_come_in_their_place() {
    let (mut w, mut m) =
        (Writer::new(HOME, Stand { snapshot: Some(2), last: Some(5) }), Mem::default());
    assert_eq!(put_all(&mut w, &mut m, DELTA, 5, b"old", 3), vec![E_SEQ], "not past the last");
    assert_eq!(put_all(&mut w, &mut m, DELTA, 4, b"older", 5), vec![E_SEQ]);
    assert_eq!(put_all(&mut w, &mut m, SNAPSHOT, 3, b"snap", 4), vec![E_SEQ], "one sequence");
    let bytes = b"abcdefgh";
    let sha = hash(bytes);
    let at = |offset: u64, chunk: &'static [u8]| Put {
        kind: DELTA,
        seq: 6,
        offset,
        total: 8,
        sha,
        chunk,
    };
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&at(0, b"abc")).unwrap()), OK);
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&at(4, b"efgh")).unwrap()), E_SEQ, "a gap");
    assert_eq!(
        w.answer(&mut m, true, PUT, &put_body(&at(1, b"bcd")).unwrap()),
        E_SEQ,
        "an overlap"
    );
    let other = Put { total: 9, ..at(3, b"defgh") };
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&other).unwrap()), E_SEQ, "another total");
    let foreign = Put { seq: 7, ..at(3, b"defgh") };
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&foreign).unwrap()), E_SEQ, "another file");
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&at(3, b"defgh")).unwrap()), ON_DISK);
    assert_eq!(m.linked[&name(&HOME, DELTA, 6)], bytes);
}

/// A snapshot takes the slot of the older one and never that of the newer,
/// so the newer and the deltas after it stand through any cut.
#[test]
fn a_snapshot_takes_the_older_slot_and_never_the_newer() {
    let (mut w, mut m) = (Writer::new(HOME, Stand::default()), Mem::default());
    assert_eq!(put_all(&mut w, &mut m, SNAPSHOT, 1, &rec(1, b"one"), 64), vec![ON_DISK]);
    assert_eq!(put_all(&mut w, &mut m, DELTA, 2, &rec(2, b"d"), 64), vec![ON_DISK]);
    assert_eq!(w.stand().next(SNAPSHOT), 4, "3 would take the newer one's slot");
    assert_eq!(put_all(&mut w, &mut m, SNAPSHOT, 3, &rec(3, b"x"), 64), vec![E_SEQ]);
    assert_eq!(m.linked[&name(&HOME, SNAPSHOT, 1)], rec(1, b"one"), "the newer stays");
    assert_eq!(put_all(&mut w, &mut m, SNAPSHOT, 4, &rec(4, b"two"), 64), vec![ON_DISK]);
    assert_eq!(w.stand(), Stand { snapshot: Some(4), last: Some(4) });
    assert_eq!(w.stand().next(SNAPSHOT), 5);
    assert_eq!(w.stand().next(DELTA), 5);
    assert_eq!(put_all(&mut w, &mut m, SNAPSHOT, 5, &rec(5, b"three"), 64), vec![ON_DISK]);
    assert_eq!(m.linked[&name(&HOME, SNAPSHOT, 4)], rec(4, b"two"));
    assert_eq!(m.linked[&name(&HOME, SNAPSHOT, 5)], rec(5, b"three"), "slot 1 taken again");
}

#[test]
fn a_chunk_with_no_file_begun_is_refused() {
    let (mut w, mut m) = (Writer::new(HOME, Stand::default()), Mem::default());
    let p = Put { kind: DELTA, seq: 1, offset: 2, total: 4, sha: hash(b"abcd"), chunk: b"cd" };
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&p).unwrap()), E_SEQ);
    assert_eq!(m.steps, 0);
}

#[test]
fn a_file_past_the_room_is_refused_before_the_volume_is_asked() {
    let (mut w, mut m) = (Writer::new(HOME, Stand::default()), Mem::default());
    let p =
        Put { kind: SNAPSHOT, seq: 1, offset: 0, total: FILE_MAX + 1, sha: [0; 32], chunk: b"" };
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&p).unwrap()), E_FULL);
    assert_eq!(m.steps, 0);
}

#[test]
fn bytes_that_are_not_the_ones_named_are_never_linked() {
    let (mut w, mut m) = (Writer::new(HOME, Stand::default()), Mem::default());
    let p = Put { kind: DELTA, seq: 1, offset: 0, total: 3, sha: hash(b"abc"), chunk: b"abd" };
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&p).unwrap()), E_IO);
    assert!(m.linked.is_empty());
    assert_eq!(w.stand().last, None, "not counted");
}

#[test]
fn a_new_file_puts_down_the_one_left_part_fed() {
    let (mut w, mut m) = (Writer::new(HOME, Stand::default()), Mem::default());
    let sha = hash(b"abcdef");
    let half = Put { kind: DELTA, seq: 1, offset: 0, total: 6, sha, chunk: b"abc" };
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&half).unwrap()), OK);
    assert_eq!(put_all(&mut w, &mut m, DELTA, 2, b"next", 4), vec![ON_DISK]);
    assert!(!m.linked.contains_key(&name(&HOME, DELTA, 1)), "the part one is not linked");
    let rest = Put { offset: 3, chunk: b"def", ..half };
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&rest).unwrap()), E_SEQ);
}

#[test]
fn a_drop_takes_only_what_a_newer_snapshot_took_up() {
    let (mut w, mut m) = (Writer::new(HOME, Stand::default()), Mem::default());
    assert_eq!(put_all(&mut w, &mut m, SNAPSHOT, 1, &rec(1, b"s"), 64), vec![ON_DISK]);
    assert_eq!(put_all(&mut w, &mut m, DELTA, 2, &rec(2, b"d"), 64), vec![ON_DISK]);
    assert_eq!(w.answer(&mut m, true, DROP, &drop_body(DELTA, 2)), E_SEQ, "after the newer");
    assert_eq!(w.answer(&mut m, true, DROP, &drop_body(SNAPSHOT, 1)), E_SEQ, "the newer");
    assert_eq!(put_all(&mut w, &mut m, SNAPSHOT, 4, &rec(4, b"t"), 64), vec![ON_DISK]);
    assert_eq!(w.answer(&mut m, true, DROP, &drop_body(DELTA, 2)), OK, "taken up by 4");
    assert!(!m.linked.contains_key(&name(&HOME, DELTA, 2)));
    assert_eq!(w.answer(&mut m, true, DROP, &drop_body(SNAPSHOT, 1)), OK, "the older");
    assert_eq!(w.answer(&mut m, true, DROP, &drop_body(SNAPSHOT, 6)), E_SEQ, "the newer's slot");
    assert_eq!(w.answer(&mut m, true, DROP, &drop_body(DELTA, 9)), E_SEQ);
    assert_eq!(w.answer(&mut m, true, DROP, &drop_body(DELTA, 3)), OK, "never there");
    assert_eq!(w.answer(&mut m, true, DROP, &[DELTA]), E_LEN);
    assert_eq!(w.answer(&mut m, true, DROP, &[7, 0, 0, 0, 0, 0, 0, 0, 0]), E_LEN);
    assert_eq!(w.stand().last, Some(4), "a dropped number is not used again");
}

/// The power goes before each step of the volume in turn, over a snapshot
/// and the deltas after it: whatever was said to be on the disk is there
/// whole, every linked file is whole, and a file cut short is not linked.
#[test]
fn a_power_cut_at_every_step_leaves_only_whole_files() {
    let files: Vec<(u8, u64, Vec<u8>)> = vec![
        (SNAPSHOT, 1, rec(1, &(0..9000u32).map(|i| (i * 7) as u8).collect::<Vec<u8>>())),
        (DELTA, 2, rec(2, &(0..5000u32).map(|i| (i * 3) as u8).collect::<Vec<u8>>())),
        (DELTA, 3, rec(3, b"short")),
    ];
    let total_steps = {
        let (mut w, mut m) = (Writer::new(HOME, Stand::default()), Mem::default());
        for (kind, seq, bytes) in &files {
            put_all(&mut w, &mut m, *kind, *seq, bytes, 4096);
        }
        m.steps
    };
    assert!(total_steps >= 9);
    for cut in 0..=total_steps {
        let mut m = Mem { cut_at: Some(cut), ..Mem::default() };
        let mut w = Writer::new(HOME, Stand::default());
        let mut on_disk = Vec::new();
        for (kind, seq, bytes) in &files {
            if put_all(&mut w, &mut m, *kind, *seq, bytes, 4096).last() == Some(&ON_DISK) {
                on_disk.push(name(&HOME, *kind, *seq));
            }
        }
        for n in &on_disk {
            assert!(m.linked.contains_key(n), "cut {cut}: said on the disk and not there");
        }
        for (n, bytes) in &m.linked {
            let whole = files.iter().find(|(k, s, _)| &name(&HOME, *k, *s) == n).unwrap();
            assert_eq!(bytes, &whole.2, "cut {cut}: a linked file not whole");
        }
        assert!(m.stream.is_none() || cut >= total_steps, "cut {cut}: a stream left open");
        // The power back, and a restart: the next number is past every
        // linked one, and what was on the disk still is.
        m.cut_at = None;
        let mut again = Writer::recover(HOME, &mut m).unwrap();
        let seq = again.stand().next(DELTA);
        assert!(files
            .iter()
            .filter(|(k, s, _)| m.linked.contains_key(&name(&HOME, *k, *s)))
            .all(|f| f.1 < seq));
        assert_eq!(put_all(&mut again, &mut m, DELTA, seq, b"after", 8).last(), Some(&ON_DISK));
        for n in &on_disk {
            assert!(m.linked.contains_key(n), "cut {cut}: lost after the restart");
        }
    }
}

#[test]
fn a_frame_reads_back_and_one_that_does_not_is_refused() {
    let body = drop_body(SNAPSHOT, 4);
    let f = frame(DROP, 0, &body).unwrap();
    assert_eq!(&f[..12], &[b'N', b'K', b'P', b'1', 2, 0, 0, 0, 9, 0, 0, 0]);
    assert_eq!(request(&f), Some((DROP, &body[..])));
    let mut bad = f.clone();
    bad[5] = 1;
    assert_eq!(request(&bad), None, "a request has status 0");
    let mut op = f.clone();
    op[4] = 4;
    assert_eq!(request(&op), None);
    let forget = frame(FORGET, 0, &[]).unwrap();
    assert_eq!(request(&forget), Some((FORGET, &[][..])));
    assert_eq!(request(&f[..f.len() - 1]), None);
    assert!(frame(PUT, 0, &vec![0; MAX_BODY + 1]).is_none());
    let p = Put { kind: 3, seq: 1, offset: 0, total: 1, sha: [0; 32], chunk: b"x" };
    assert_eq!(put_of(&put_body(&p).unwrap()), None, "no kind 3");
    let k = Put { kind: KEY, ..p };
    assert_eq!(put_of(&put_body(&k).unwrap()), Some(k), "the key is a kind");
    assert_eq!(drop_of(&drop_body(KEY, 0)), None, "and dropped never");
    let over = Put { kind: DELTA, seq: 1, offset: 2, total: 2, sha: [0; 32], chunk: b"x" };
    assert_eq!(put_of(&put_body(&over).unwrap()), None, "past its total");
}

#[test]
fn a_keep_role_is_named_its_listing_and_nothing_more() {
    const CORE: &[u8] = b"linux.kali.nonos-simplex-core";
    assert_eq!(home_of(b"keep\0linux.kali.nonos-simplex-core"), Some(home_id(CORE)));
    assert_ne!(home_id(CORE), home_id(b"linux.kali.nonos-simplex-chat"));
    assert_eq!(home_of(b"run\0linux.kali.nonos-simplex-core"), None);
    assert_eq!(home_of(b"keep\0Linux.Kali"), None, "lowercase only");
    assert_eq!(home_of(b"keep\0a/b"), None);
    assert_eq!(home_of(b"keep\0core\0more"), None);
    assert_eq!(home_of(b"keep"), None);
    assert_eq!(home_of(&[&b"keep\0"[..], &[b'a'; 65]].concat()), None, "past 64");
}

#[test]
fn a_feed_the_volume_refuses_ends_the_file_and_it_is_not_linked() {
    let (mut w, mut m) = (Writer::new(HOME, Stand::default()), Mem::default());
    let sha = hash(b"abcdefghi");
    let first = Put { kind: DELTA, seq: 1, offset: 0, total: 9, sha, chunk: b"abc" };
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&first).unwrap()), OK);
    m.fail_feed = true;
    let middle = Put { offset: 3, chunk: b"def", ..first };
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&middle).unwrap()), E_IO, "said at once");
    assert!(m.stream.is_none(), "the stream is put down");
    let last = Put { offset: 6, chunk: b"ghi", ..first };
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&last).unwrap()), E_SEQ, "not taken up again");
    assert!(m.linked.is_empty());
    assert_eq!(
        put_all(&mut w, &mut m, DELTA, 1, b"abcdefghi", 9),
        vec![ON_DISK],
        "begun again whole"
    );
}

#[test]
fn a_restart_finds_where_the_home_stands() {
    let (mut w, mut m) = (Writer::new(HOME, Stand::default()), Mem::default());
    assert_eq!(stand(&mut m, &HOME), Ok(Stand::default()));
    for (kind, seq) in [(SNAPSHOT, 1), (DELTA, 2), (DELTA, 3), (SNAPSHOT, 4), (DELTA, 5)] {
        assert_eq!(put_all(&mut w, &mut m, kind, seq, &rec(seq, b"x"), 64), vec![ON_DISK]);
    }
    assert_eq!(stand(&mut m, &HOME), Ok(Stand { snapshot: Some(4), last: Some(5) }));
    assert_eq!(Writer::recover(HOME, &mut m).unwrap().stand(), w.stand());
    // A slot whose record says a number of the other parity, or no number.
    m.linked.insert(name(&HOME, SNAPSHOT, 1), rec(6, b"x"));
    assert_eq!(stand(&mut m, &HOME), Err(Fault));
    m.linked.insert(name(&HOME, SNAPSHOT, 1), b"not a record".to_vec());
    assert_eq!(stand(&mut m, &HOME), Err(Fault));
    m.linked.remove(&name(&HOME, SNAPSHOT, 1));
    m.cut_at = Some(m.steps);
    assert_eq!(stand(&mut m, &HOME), Err(Fault), "a disk that cannot say");
}

/// The run's records written one by one, as Stand::next numbers them, with
/// a restart between any two: no number is used twice, and everything said
/// to be on the disk is there after the last restart.
#[test]
fn a_restart_between_any_two_writes_loses_nothing_and_reuses_no_number() {
    let plan = [SNAPSHOT, DELTA, DELTA, SNAPSHOT, DELTA, DELTA, SNAPSHOT, DELTA];
    for restart in 0..=plan.len() {
        let mut m = Mem::default();
        let mut w = Writer::recover(HOME, &mut m).unwrap();
        let mut said: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
        let mut used = std::collections::BTreeSet::new();
        for (i, kind) in plan.iter().enumerate() {
            if i == restart {
                w = Writer::recover(HOME, &mut m).unwrap();
            }
            let seq = w.stand().next(*kind);
            assert!(used.insert(seq), "restart {restart}: {seq} used again");
            let body = rec(seq, format!("record {seq}").as_bytes());
            assert_eq!(
                put_all(&mut w, &mut m, *kind, seq, &body, 7),
                vec![OK; body.len().div_ceil(7) - 1]
                    .into_iter()
                    .chain([ON_DISK])
                    .collect::<Vec<_>>()
            );
            if *kind == SNAPSHOT {
                said.retain(|(n, _)| n != &name(&HOME, SNAPSHOT, seq));
            }
            said.push((name(&HOME, *kind, seq), body));
        }
        for (n, body) in &said {
            assert_eq!(m.linked.get(n), Some(body), "restart {restart}: lost");
        }
        assert_eq!(Writer::recover(HOME, &mut m).unwrap().stand(), w.stand());
    }
}

/// The home's key is put once, whole, as number 0, beside the home and
/// apart from its records: a second key is refused, since the home is
/// sealed under the first, and a key is never dropped.
#[test]
fn the_key_is_kept_once_and_never_taken_away() {
    let (mut w, mut m) = (Writer::new(HOME, Stand::default()), Mem::default());
    let sealed = vec![7u8; 80];
    assert_eq!(put_all(&mut w, &mut m, KEY, 0, &sealed, 4096), vec![ON_DISK]);
    assert_eq!(m.linked[&b"/h-abcd000102030405-k"[..]], sealed);
    assert_eq!(w.stand(), Stand::default(), "a key moves no number");
    assert_eq!(put_all(&mut w, &mut m, KEY, 0, &[9u8; 80], 4096), vec![E_SEQ], "one is kept");
    assert_eq!(m.linked[&name(&HOME, KEY, 0)], sealed);
    assert_eq!(w.answer(&mut m, true, DROP, &drop_body(KEY, 0)), E_LEN);
    assert!(m.linked.contains_key(&name(&HOME, KEY, 0)));
    assert_eq!(put_all(&mut w, &mut m, DELTA, 1, &rec(1, b"d"), 64), vec![ON_DISK]);
}

#[test]
fn a_key_comes_whole_as_number_nothing_and_small() {
    let (mut w, mut m) = (Writer::new(HOME, Stand::default()), Mem::default());
    assert_eq!(put_all(&mut w, &mut m, KEY, 1, &[1u8; 80], 4096), vec![E_LEN], "number 0 alone");
    assert_eq!(put_all(&mut w, &mut m, KEY, 0, &[1u8; 80], 40), vec![E_LEN], "in one chunk");
    assert_eq!(put_all(&mut w, &mut m, KEY, 0, &[1u8; 257], 4096), vec![E_FULL]);
    assert_eq!(put_all(&mut w, &mut m, KEY, 0, &[], 4096), vec![E_LEN]);
    assert!(m.linked.is_empty());
    assert_eq!(put_all(&mut w, &mut m, KEY, 0, &[1u8; 256], 4096), vec![ON_DISK]);
}

#[test]
fn a_key_that_does_not_link_is_not_kept() {
    let (mut w, mut m) = (Writer::new(HOME, Stand::default()), Mem::default());
    m.fail_feed = true;
    assert_eq!(put_all(&mut w, &mut m, KEY, 0, &[1u8; 80], 4096), vec![E_IO]);
    assert!(m.linked.is_empty() && m.stream.is_none());
    let mut bad = Put { kind: KEY, seq: 0, offset: 0, total: 80, sha: [0; 32], chunk: &[1u8; 80] };
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&bad).unwrap()), E_IO, "its hash is not that");
    bad.sha = hash(&[1u8; 80]);
    assert_eq!(w.answer(&mut m, true, PUT, &put_body(&bad).unwrap()), ON_DISK);
}

/// The person chose to keep the home no more: its key goes first, so that
/// none of it opens whatever a cut leaves, then every record of it; the
/// writer stands at nothing, and a new key can be kept.
#[test]
fn a_forgotten_home_leaves_nothing_and_its_key_goes_first() {
    let build = || {
        let (mut w, mut m) = (Writer::new(HOME, Stand::default()), Mem::default());
        assert_eq!(put_all(&mut w, &mut m, KEY, 0, &[7u8; 80], 4096), vec![ON_DISK]);
        for seq in 1..=3 {
            assert_eq!(put_all(&mut w, &mut m, DELTA, seq, &rec(seq, b"d"), 64), vec![ON_DISK]);
        }
        assert_eq!(put_all(&mut w, &mut m, SNAPSHOT, 4, &rec(4, b"s"), 64), vec![ON_DISK]);
        assert_eq!(put_all(&mut w, &mut m, DELTA, 5, &rec(5, b"d"), 64), vec![ON_DISK]);
        (w, m)
    };
    let (mut w, mut m) = build();
    assert_eq!(w.answer(&mut m, true, FORGET, &[]), OK);
    assert!(m.linked.is_empty(), "{:?}", m.linked.keys().collect::<Vec<_>>());
    assert_eq!(w.stand(), Stand::default());
    assert_eq!(put_all(&mut w, &mut m, KEY, 0, &[8u8; 80], 4096), vec![ON_DISK], "a new key");
    assert_eq!(w.answer(&mut m, true, FORGET, &[1]), E_LEN);
    assert_eq!(w.answer(&mut m, false, FORGET, &[]), E_ACCES);
    for cut in 0..12 {
        let (mut w, mut m) = build();
        let before = m.linked.len();
        m.cut_at = Some(m.steps + cut);
        let _ = w.answer(&mut m, true, FORGET, &[]);
        let key_there = m.linked.contains_key(&name(&HOME, KEY, 0));
        assert!(!key_there || m.linked.len() == before, "cut {cut}: a key beside a part home");
    }
}

/// Deltas a snapshot before the newer one left behind go with the home.
#[test]
fn a_forget_takes_away_what_an_earlier_snapshot_left() {
    let (mut w, mut m) =
        (Writer::new(HOME, Stand { snapshot: Some(10), last: Some(12) }), Mem::default());
    for seq in [4, 9, 11, 12, 12 + FORGET_PAST] {
        m.linked.insert(name(&HOME, DELTA, seq), rec(seq, b"d"));
    }
    m.linked.insert(name(&HOME, SNAPSHOT, 10), rec(10, b"s"));
    m.linked.insert(name(&HOME, SNAPSHOT, 7), rec(7, b"s"));
    assert_eq!(w.answer(&mut m, true, FORGET, &[]), OK);
    assert!(m.linked.is_empty(), "{:?}", m.linked.keys().collect::<Vec<_>>());
}
