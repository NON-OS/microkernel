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

//! The order request, the kept offer it names, and the frame helpers the
//! handler tests share.

use nonos_nox_chunks::Offer;
use nonos_nox_meter::escrow::KeptOffer;
use nonos_nox_meter::flow::Work as Job;
use nonos_payment_proto::{parse_header, OrderNew};

use crate::jobs::Work;
use crate::meter::Meter;
use crate::server::Call;
use crate::stand_ins::{set, Rig};

/// The clock the tests run at, in seconds.
pub const NOW_S: u64 = 1_800_000_000;
/// Two days out: past the minimum lead, inside the longest delivery.
pub const DEADLINE: u64 = NOW_S + 2 * 86_400;
/// The pid every test request comes from.
pub const SENDER: u32 = 42;

pub fn request(chain_id: u64) -> OrderNew {
    OrderNew {
        chain_id,
        listing_id: [0x01; 32],
        release_id: [0x02; 32],
        bond_id: [0x03; 32],
        payee: [0x04; 20],
        amount: 5_000,
        chunk_root: [0x06; 32],
        content_len: 4_096,
        cipher_root: [0x07; 32],
        key_commit: [0x08; 32],
        deadline: DEADLINE,
        refund_to: [0x09; 20],
        refund_salt: [0x0a; 32],
    }
}

/// The kept offer `n` names.
pub fn kept(n: &OrderNew) -> KeptOffer {
    KeptOffer {
        chain_id: n.chain_id,
        listing_key: n.listing_id,
        release_key: n.release_id,
        chunk_root: n.chunk_root,
        content_len: n.content_len,
        buyer_sk: [0x11; 32],
        made_at: NOW_S,
        offer: Offer {
            cipher_root: n.cipher_root,
            key_commit: n.key_commit,
            hashes: Vec::new(),
            ciphertext: Vec::new(),
        },
    }
}

/// A rig at NOW_S (and 999 ms past it), drawing `fill`, holding `offers`.
pub fn rig(fill: Option<u8>, offers: Vec<KeptOffer>) -> Rig {
    let offers = offers.into_iter().enumerate().collect();
    Rig { now_ms: NOW_S * 1_000 + 999, fill, offers, ..Rig::default() }
}

/// The status and body of `op` with `body`, from SENDER, and the jobs it
/// started, after setting `rig`.
pub fn run(
    rig: Rig,
    op: u16,
    body: &[u8],
    handler: fn(&mut Meter, &mut Work, &Call<'_>) -> Vec<u8>,
) -> (i32, Vec<u8>, Vec<(u32, Job)>) {
    set(rig);
    let mut work = Work::default();
    let req = Call { op, flags: 0, id: 7, body, sender: SENDER };
    let out = handler(&mut Meter, &mut work, &req);
    let (status, rest) = framed(&out, op, 7);
    (status, rest, work.started)
}

/// The status and body of a reply to request `id` of `op`, its header checked.
pub fn framed(out: &[u8], op: u16, id: u32) -> (i32, Vec<u8>) {
    let (h, payload) = parse_header(out).expect("a whole reply frame");
    assert_eq!((h.op, h.flags, h.request_id), (op, 0, id), "the reply echoes the request");
    let status = i32::from_le_bytes(payload[..4].try_into().expect("a status word"));
    (status, payload[4..].to_vec())
}
