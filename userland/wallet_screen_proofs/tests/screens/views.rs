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

//! The first screen, then home, receive and send of one account, and a
//! purchase at its consent, its funding, its failure and its delivery,
//! whole or with a bad chunk. Each is drawn at the scale of a 1080p, 1440p
//! and 2160p panel (5, 6 and 8 quarters, as the shell picks them), at the
//! window size the manifest asks for before a display clamps it.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::{scale, set_scale};
use wallet_screen_proofs::wallet::paint::paint;
use wallet_screen_proofs::wallet::state::{
    new_state, State, VIEW_HOME, VIEW_PURCHASE, VIEW_RECEIVE, VIEW_SEND,
};

use crate::golden::check;
use crate::purchase::{consent, delivered, failed, funding};
use crate::shot::Shot;
use nonos_payment_proto::DeliveredMade;
use wallet_screen_proofs::wallet::order::intake::Pending;

const SCALES: [u32; 3] = [5, 6, 8];
const WIDTH: u32 = 1280;
const HEIGHT: u32 = 800;

fn wallet(view: u8, opened: bool) -> State {
    let mut s = new_state();
    s.status = b"";
    s.view = view;
    s.acct.address = [0x5a; 20];
    s.acct.address_ready = opened;
    s
}

fn bad_chunk() -> DeliveredMade {
    DeliveredMade::BadChunk { index: 3, calldata: Vec::new() }
}

fn buying(p: Box<Pending>) -> State {
    let mut s = wallet(VIEW_PURCHASE, true);
    s.meter.purchase = Some(p);
    s
}

fn shot(state: &State, quarters: u32) -> Shot {
    set_scale(quarters);
    let (w, h) = (scale().px(WIDTH), scale().px(HEIGHT));
    let mut px = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    paint(state, &mut fb);
    Shot { w, h, px }
}

/* One test: the scale is one setting for the process. */
#[test]
fn the_wallet_screens_match_their_goldens_at_each_scale() {
    let screens = [
        ("wallet_01_welcome", wallet(VIEW_HOME, false)),
        ("wallet_02_home", wallet(VIEW_HOME, true)),
        ("wallet_03_receive", wallet(VIEW_RECEIVE, true)),
        ("wallet_04_send", wallet(VIEW_SEND, true)),
        ("wallet_05_purchase_consent", buying(consent())),
        ("wallet_06_purchase_fund", buying(funding())),
        ("wallet_07_purchase_failed", buying(failed())),
        (
            "wallet_08_purchase_delivered",
            buying(delivered(DeliveredMade::Ok { content_len: 70_000 })),
        ),
        ("wallet_09_purchase_bad_chunk", buying(delivered(bad_chunk()))),
    ];
    for q in SCALES {
        for (name, state) in &screens {
            check(name, &shot(state, q));
        }
    }
}
