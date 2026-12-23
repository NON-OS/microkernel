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

//! The foot of the left column: the route reads take, the network, and the
//! block the last whole read stopped at. Each says plainly when it is not
//! known, never what the wallet would like it to be.

use alloc::borrow::Cow;
use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;

use super::ink::{AMBER, CYAN, DIM};
use super::kind::Kind;
use super::pen::{line, plain, px, text, width};
use crate::wallet::net::wallet_route::WalletRoute;
use crate::wallet::state::State;

pub struct Foot {
    pub route: &'static str,
    /// Whether the route is up: the dot is cyan, amber when it is down,
    /// grey before anything was checked.
    pub up: Option<bool>,
    pub network: &'static str,
    pub read: String,
}

/// The foot of `state`, as the column says it.
pub fn foot(state: &State) -> Foot {
    let (route, up) = match state.net.link.route {
        None => ("Route not checked yet", None),
        Some(WalletRoute::Down(_)) => ("No route", Some(false)),
        Some(r) => (r.label(), Some(true)),
    };
    let chain = crate::wallet::chain::current();
    let picked = usize::from(crate::wallet::chain::picked());
    let read = match state.net.last_read.get(picked).copied().flatten() {
        Some(r) => format!("Read to block {}", crate::wallet::net::last_read::grouped(r.block)),
        None => String::from("Not read yet"),
    };
    Foot { route, up, network: chain.name, read }
}

/// The foot's top in `fb`.
pub fn top(fb: &PaintBuffer) -> u32 {
    fb.height.saturating_sub(px(30) + 3 * line(Kind::Foot))
}

/* The route and the block in fewer words, where `w` is too narrow. */
fn fitted(w: u32, kind: Kind, words: &str) -> Cow<'_, str> {
    if width(kind, words) <= w {
        return Cow::Borrowed(words);
    }
    match words.strip_prefix("Read to block ") {
        Some(block) => Cow::Owned(format!("Block {block}")),
        None if words == "Route not checked yet" => Cow::Borrowed("Not checked"),
        None => Cow::Borrowed(words),
    }
}

/// `f` at the foot of the column, in lines no wider than `w`.
pub fn draw(fb: &mut PaintBuffer, x: u32, w: u32, f: &Foot) {
    let l = line(Kind::Foot);
    let mut y = top(fb);
    let dot = match f.up {
        Some(true) => CYAN,
        Some(false) => AMBER,
        None => DIM,
    };
    let d = px(8);
    fb.fill_round(x, y + (l - d) / 2, d, d, d / 2, dot);
    let route = fitted(w.saturating_sub(d + px(9)), Kind::FootOn, f.route);
    text(fb, x + d + px(9), y, Kind::FootOn, &route, super::ink::TEXT);
    y += l;
    plain(fb, x, y, Kind::Foot, f.network);
    plain(fb, x, y + l, Kind::Foot, &fitted(w, Kind::Foot, &f.read));
}
