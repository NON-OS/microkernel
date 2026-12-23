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

//! Two programs saving one document at once, each by its own temporary
//! name, in turns taken in many orders: cut at every write, and with the
//! volume filling part way. The next start finds the old document or one of
//! the two saves, whole, and no object nothing needs; once the volume has
//! room again, what the programs were answered is what the next start finds.

use nonos_user_files::limits::DEFAULT_QUOTA;
use nonos_user_files::wire::flags::{CREATE, TRUNC, WRITE};
use nonos_user_files::Broker;

use super::live::no_strays;
use super::{get_file, pattern, put_file, settle, APP};
use crate::doubles::{client, Desk, Volume};

const OTHER: u32 = 8;
const DOC: &[u8] = b"Documents/report.odt";
const PIECE: usize = 200_000;

/// One program's safe save, a step at a time: open its temporary name,
/// write each piece, sync, close, rename over the document.
struct Save {
    pid: u32,
    tmp: &'static [u8],
    body: Vec<u8>,
    handle: Option<u64>,
    at: usize,
}

impl Save {
    fn new(pid: u32, tmp: &'static [u8], body: Vec<u8>) -> Save {
        Save { pid, tmp, body, handle: None, at: 0 }
    }

    fn steps(&self) -> usize {
        self.body.len().div_ceil(PIECE) + 4
    }

    /// The next step, or the refusal that ends the save.
    fn step(&mut self, b: &mut Broker<Volume>, desk: &Desk) -> Result<(), i32> {
        let pieces = self.body.len().div_ceil(PIECE);
        let mut c = client(b, desk, self.pid);
        let k = self.at;
        self.at += 1;
        match k {
            0 => self.handle = Some(c.open(self.tmp, WRITE | CREATE | TRUNC, 0o644)?.0),
            k if k <= pieces => {
                let from = (k - 1) * PIECE;
                let to = (from + PIECE).min(self.body.len());
                c.write(self.handle.ok_or(-1)?, from as u64, &self.body[from..to]).map(drop)?
            }
            k if k == pieces + 1 => c.fsync(self.handle.ok_or(-1)?)?,
            k if k == pieces + 2 => c.close(self.handle.ok_or(-1)?)?,
            _ => c.rename(self.tmp, DOC, 0)?,
        }
        Ok(())
    }
}

/// Which program takes each turn: one then the other, both ways, strictly
/// alternating, and twelve orders from a fixed seed.
fn orders(a: usize, b: usize) -> Vec<Vec<bool>> {
    let mut out =
        vec![[vec![true; a], vec![false; b]].concat(), [vec![false; b], vec![true; a]].concat()];
    let mut alt = Vec::new();
    for i in 0..a.max(b) {
        if i < a {
            alt.push(true);
        }
        if i < b {
            alt.push(false);
        }
    }
    out.push(alt);
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    for _ in 0..12 {
        let (mut left_a, mut left_b, mut order) = (a, b, Vec::new());
        while left_a + left_b > 0 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let take_a = left_b == 0 || (left_a > 0 && seed & 1 == 1);
            if take_a {
                left_a -= 1;
            } else {
                left_b -= 1;
            }
            order.push(take_a);
        }
        out.push(order);
    }
    out
}

fn bodies() -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    (pattern(1, 450_000), pattern(2, 300_000), pattern(3, 650_000))
}

/// Both saves in `order`, each stopping at its first refusal; `fill` makes
/// the volume full once that many turns have been taken.
fn both(b: &mut Broker<Volume>, desk: &Desk, order: &[bool], fill: Option<usize>) {
    let (_, a, o) = bodies();
    let mut saves =
        [Save::new(APP, b"Documents/.a.tmp", a), Save::new(OTHER, b"Documents/.o.tmp", o)];
    let mut stopped = [false; 2];
    for (turn, first) in order.iter().enumerate() {
        if fill == Some(turn) {
            b.objects().full = true;
        }
        let k = usize::from(!*first);
        if !stopped[k] && saves[k].step(b, desk).is_err() {
            stopped[k] = true;
        }
    }
}

fn start() -> (Volume, Desk) {
    let desk = Desk::new(&[APP, OTHER]);
    let mut b = Broker::new(Volume::default(), DEFAULT_QUOTA);
    put_file(&mut b, &desk, DOC, &bodies().0);
    settle(&mut b, &desk);
    (b.objects().reboot(), desk)
}

/// The document the next start finds: the old one or one of the saves,
/// whole; with no object left that nothing needs.
fn next_start(v: &Volume, desk: &Desk, at: &str) -> Vec<u8> {
    let (old, a, o) = bodies();
    let mut next = Broker::new(v.reboot(), DEFAULT_QUOTA);
    let found = get_file(&mut next, desk, DOC).expect("the document is there");
    assert!(found == old || found == a || found == o, "{at}: {} bytes, no save", found.len());
    no_strays(next.objects());
    found
}

#[test]
fn two_saves_at_once_cut_at_every_write_leave_one_whole_document() {
    let (before, desk) = start();
    let steps =
        (Save::new(APP, b"", bodies().1).steps(), Save::new(OTHER, b"", bodies().2).steps());
    for (n, order) in orders(steps.0, steps.1).iter().enumerate() {
        let mut whole = Broker::new(before.reboot(), DEFAULT_QUOTA);
        both(&mut whole, &desk, order, None);
        let last = if order.iter().rposition(|t| *t) > order.iter().rposition(|t| !*t) {
            bodies().1
        } else {
            bodies().2
        };
        assert_eq!(get_file(&mut whole, &desk, DOC), Ok(last), "order {n}: the last rename wins");
        let writes = whole.objects().spent;
        for cut in 0..=writes {
            let mut v = before.reboot();
            v.cut = Some(cut);
            let mut b = Broker::new(v, DEFAULT_QUOTA);
            both(&mut b, &desk, order, None);
            next_start(b.objects(), &desk, &format!("order {n}, cut {cut}"));
        }
    }
}

#[test]
fn two_saves_at_once_on_a_volume_that_fills_leave_one_whole_document() {
    let (before, desk) = start();
    let steps =
        (Save::new(APP, b"", bodies().1).steps(), Save::new(OTHER, b"", bodies().2).steps());
    for (n, order) in orders(steps.0, steps.1).iter().enumerate() {
        for fill in 0..=order.len() {
            let mut b = Broker::new(before.reboot(), DEFAULT_QUOTA);
            both(&mut b, &desk, order, Some(fill));
            let at = format!("order {n}, full at turn {fill}");
            next_start(b.objects(), &desk, &at);
            let now = get_file(&mut b, &desk, DOC).expect("the document still reads");
            b.objects().full = false;
            settle(&mut b, &desk);
            let then = next_start(b.objects(), &desk, &at);
            assert!(then == now, "{at}: ran {} bytes, starts {}", now.len(), then.len());
        }
    }
}
