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

//! The review of a public payment: exactly what the signature covers, what
//! it may cost, and how it leaves, then the button that signs only while
//! held. Going back or changing anything ends a hold with nothing signed.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;

use super::cells::eth6;
use super::pinned::Pinned;
use super::review_box::{review_box, seen, signed_now, way, Room, Row};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px};
use crate::wallet::screen::receive_address::checksummed_text;
use crate::wallet::send::dear::dear;
use crate::wallet::send::exact::exact_text;
use crate::wallet::send::{asset_name, decimals, fee_text, Draft, ASSET_ETH};
use crate::wallet::state::State;

/// The rows of `d` as signed from `from`, the fee now read `fee` per gas,
/// over the route `route`.
pub fn rows(d: &Draft, from: &[u8; 20], fee: Option<u64>, route: &str) -> Vec<Row> {
    let row = |name, value: String, mono| Row { name, value, mono };
    let mut out = Vec::from([way(d.chain_id, route), row("From", checksummed_text(from), true)]);
    out.extend(seen("both accounts, the amount and when", "nothing"));
    if d.asset != ASSET_ETH {
        out.push(row("Token contract", checksummed_text(&d.to), true));
    }
    let likely = match fee {
        Some(f) => format!("{} ETH", eth6(u128::from(d.gas) * u128::from(f).min(d.max_fee))),
        None => String::from("not read"),
    };
    out.push(row("Network fee, likely", likely, true));
    out.push(row("Network fee, at most", fee_text(d.fee_cap_wei()), true));
    out.push(row("Gas limit and nonce", format!("{} and {}", d.gas, d.nonce), true));
    out
}

/// The amount, who receives it and the most the payment `d` can cost.
pub fn pinned(d: &Draft) -> Pinned {
    let amount = format!("{} {}", exact_text(d.amount, decimals(d.asset)), asset_name(d.asset));
    let most = super::cost::most(d.asset, d.amount, d.fee_cap_wei());
    let dear = (d.asset == ASSET_ETH).then(|| dear(d.fee_cap_wei(), d.amount)).flatten();
    Pinned { amount, to: checksummed_text(&d.recipient), most, dear }
}

pub fn review_public(state: &State, fb: &mut PaintBuffer) {
    let c = super::frame::begin(state, fb);
    plain(fb, c.x, c.y, Kind::Title, "Review payment");
    let mut y = c.y + line(Kind::Title) + px(22);
    y = super::stops::stops(state, fb, c.x, y, c.w);
    if let Some(d) = &state.send.draft {
        let fee = state.reads.fee_ready.then_some(state.reads.fee_wei);
        let route = state.net.link.route.map_or("no route", |r| r.label());
        let p = pinned(d);
        y = p.first(fb, c, y);
        let all = rows(d, &state.acct.address, fee, route);
        let room = Room { x: c.x, y, w: c.w, bottom: p.bottom(c) };
        review_box(fb, &room, &p.amount, signed_now(state), &all);
        p.foot(fb, c);
    }
    super::sign_row::sign_row(state, fb, c, state.send.draft.as_ref(), "Go back");
}
