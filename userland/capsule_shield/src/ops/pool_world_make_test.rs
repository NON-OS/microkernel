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

//! The logs of the world as the pool emits them, and the two hosts a read
//! of the shield is held to (pool_hosts), one of them the hostile copy.

use shield_pool_wallet::{Chain, Session};
use shielded_pool_core::keys::Address;
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::pay;
use shielded_pool_core::transfer::{build, plan, Action, Intent, Speed};

use super::super::pool_hosts::checked;
use super::{word, Entry, World, BOB, HERE, PAY, TRANSFER};

fn bytes(b: &[u8]) -> Vec<u8> {
    let mut out = word(b.len() as u64).to_vec();
    out.extend(b);
    out.resize(out.len() + (32 - b.len() % 32) % 32, 0);
    out
}

/// The data of a `Pay` log: the commitment, the asset, the ciphertext.
pub(in super::super) fn pay_data(cm: &[u8; 32], payment: &[u8]) -> Vec<u8> {
    let mut out = cm.to_vec();
    out.extend([0u8; 12]);
    out.extend(ETH);
    out.extend(word(96));
    out.extend(bytes(payment));
    out
}

/// The data of a `Transfer` log: the record, the indices.
pub(in super::super) fn transfer_data(record: &[u8], idx: &[u64]) -> Vec<u8> {
    let body = bytes(record);
    let mut out = word(64).to_vec();
    out.extend(word(64 + body.len() as u64));
    out.extend(body);
    out.extend(word(idx.len() as u64));
    idx.iter().for_each(|i| out.extend(word(*i)));
    out
}

impl World {
    fn log(&mut self, block: u64, topic: &'static str, data: Vec<u8>) {
        let index = self.logs.iter().filter(|e| e.topic == topic).count() as u64;
        self.logs.push(Entry { block, topic, index, data });
    }

    /// A public payment of `units` ETH to `to`.
    pub(in super::super) fn pays(&mut self, block: u64, to: &Session, units: u64) {
        let to = Address::parse(&to.address().expect("an address")).expect("parses");
        let p = pay(&to, &ETH, units).expect("a payment");
        self.log(block, PAY, pay_data(&p.cm, &p.payment));
    }

    /// `from`, read to now, settles `action` in ETH.
    pub(in super::super) fn settles(&mut self, block: u64, from: &mut Session, action: Action) {
        from.sync(self, &|_, _| {}).expect("reads");
        let (keys, view) = from.parts();
        let intent = Intent { asset: ETH, action, relay: 0, tip: 0, speed: Speed::Private };
        let built = build(keys, view, &plan(view, &intent).expect("plans"), HERE, [0x99; 20]);
        let built = built.expect("builds");
        self.log(block, TRANSFER, transfer_data(&built.record, &built.idx));
    }

    /// The root and the queue the pool holds once every log is in.
    pub(in super::super) fn settled(&mut self) {
        let mut truth = open(BOB);
        truth.sync(self, &|_, _| {}).expect("the truth reads");
        let view = truth.parts().1;
        self.root = view.tree().root();
        let leaf = |i: u64| view.window(&[i]).map(|w| (i, w[0]));
        self.queue = view.waiting().into_iter().filter_map(leaf).collect();
    }
}

/// The hostile host first, then the one that tells the truth, each asked
/// through the check every read of the shield goes through.
pub(in super::super) struct Two {
    pub(in super::super) hostile: World,
    pub(in super::super) honest: World,
    pub(in super::super) at: usize,
}

impl Chain for Two {
    fn ask(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        let (hostile, honest) = (&mut self.hostile, &mut self.honest);
        let mut post = |host: &str| {
            Ok(if host == "hostile" { hostile.answer(body) } else { honest.answer(body) })
        };
        checked(&["hostile", "honest"], &mut self.at, body, &mut post)
    }
}

impl Chain for World {
    fn ask(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        Ok(self.answer(body))
    }
}

/// A session of `words` on the pool, nothing read.
pub(in super::super) fn open(words: &str) -> Session {
    Session::open(words, HERE, 5).expect("opens")
}
