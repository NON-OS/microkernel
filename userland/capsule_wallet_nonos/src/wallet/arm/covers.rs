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

//! What a held press would do, to eight bytes: every value the screen
//! shows for it and the signature covers. A hold ends when it changes.

use alloc::format;
use alloc::vec::Vec;

use super::moves::Shown;
use crate::wallet::chain;
use crate::wallet::intent::IntentStep;
use crate::wallet::order::intake::Pending;
use crate::wallet::remove::unsettled::standing;
use crate::wallet::screen::hits::Press;
use crate::wallet::screen::purchase::escrow_words::offered;
use crate::wallet::screen::shield::landed_move::{landed, ROW_MOVE};
use crate::wallet::screen::shield::review_list;
use crate::wallet::send::hold::of as signed;
use crate::wallet::state::State;

/// What `press` on `shown` would do now.
pub fn covers(state: &State, shown: Shown, press: Press) -> [u8; 8] {
    let who = (chain::current().id, state.acct.address);
    let mut b = format!("{shown:?} {press:?} {who:?} ").into_bytes();
    match shown {
        Shown::PayReview => b.extend(state.send.draft.iter().flat_map(signed)),
        Shown::StakeReview => {
            b.extend(state.stake.draft.iter().flat_map(signed));
            b.extend(state.stake.position.to_le_bytes());
        }
        Shown::ShieldReview => shield(state, &mut b),
        Shown::PublisherReview => publisher(state, &mut b),
        Shown::AttestReview => {
            b.extend(format!("{:?}", state.publisher.attest_digest).into_bytes());
        }
        Shown::Consent | Shown::Budget | Shown::Escrow => {
            b.extend(state.meter.purchase.as_deref().map(purchase).unwrap_or_default());
        }
        Shown::TakeBack(_) => {
            let of = state.shield_ui.spend.as_ref();
            let of = of.map(|s| (&s.id, s.asset, &s.amount, &s.state, &s.tx));
            b.extend(format!("{of:?}").into_bytes());
        }
        Shown::Landed(row) => {
            let of = landed(state).get(usize::from(row.wrapping_sub(ROW_MOVE))).copied();
            b.extend(format!("{of:?} {:?}", state.meter.landed.moving).into_bytes());
        }
        Shown::Meter => {
            let m = &state.meter;
            let to = m.picked.and_then(|i| m.account.as_ref()?.rows.get(usize::from(i)));
            let to = to.map(|r| {
                crate::wallet::meter::channel::channel_line(r, crate::wallet::nox::nox_text)
            });
            let form = (&m.cap_text, &m.days_text, &m.topup_text, m.picked);
            b.extend(format!("{form:?} {to:?}").into_bytes());
        }
        Shown::Publish => {
            let p = &state.publisher;
            b.extend(format!("{} {}", p.path, p.confirmed).into_bytes());
        }
        Shown::Remove => {
            let now = standing(state, crate::wallet::clock::now_s());
            let all = state.acct.list.iter().map(|a| (a.id, a.address));
            let of = (now, &state.remove.accepted, all.collect::<Vec<_>>());
            b.extend(format!("{of:?}").into_bytes());
        }
        Shown::Export => {}
    }
    let mut out = [0u8; 8];
    out.copy_from_slice(&nonos_hd::sha256(&b)[..8]);
    out
}

/* A pool call signed here by its bytes and by the amount and receiver the
 * review shows, which the bytes of a private one seal; an action of the shield service by
 * the figures its review shows. */
fn shield(state: &State, b: &mut Vec<u8>) {
    let ui = &state.shield_ui;
    if let Some(d) = &ui.flow.draft {
        let f = &ui.flow;
        b.extend(signed(d));
        return b.extend(format!("{} {} {:?}", f.base, f.to, f.receiver).into_bytes());
    }
    let p = review_list::pinned(ui);
    let id = ui.review.as_ref().map(|r| &r.id);
    b.extend(format!("{} {id:?} {} {p:?} {}", ui.from, ui.asset, ui.to).into_bytes());
    for row in review_list::rows(ui) {
        b.extend(format!("{}={};", row.name, row.value).into_bytes());
    }
}

fn publisher(state: &State, b: &mut Vec<u8>) {
    let Some(s) = &state.publisher.sending else { return };
    if let IntentStep::Review { quote } = s.step {
        b.extend(format!("{} {} {quote:?} ", s.send.kind, s.send.chain_id).into_bytes());
        b.extend(&s.send.calldata);
    }
}

fn purchase(p: &Pending) -> Vec<u8> {
    let form = (&p.form.deposit, &p.form.days, &p.form.cap, p.form.cap_wei);
    let escrow = (offered(p), p.escrow.as_ref().map(|e| &e.step), p.refund_to);
    format!("{:?} {:?} {:?} {form:?} {escrow:?}", p.read, p.fees, p.held).into_bytes()
}
