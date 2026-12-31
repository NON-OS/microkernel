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

//! The words beside a receive QR: the address as text and what is known
//! of it, and on the Ethereum side the fresh account it offers.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::notice::notice;
use crate::wallet::look::ink::{AMBER, DIM, SOFT, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{broken, line, px, text, width, wrapped};
use crate::wallet::screen::receive_address::{address_text, checksummed_text};
use crate::wallet::shield::pool_facts::short;
use crate::wallet::state::State;

const WAITING: &str = "Your private address appears here once the shield has derived it from \
    your recovery words.";
const WHOLE: &str = "2,009 letters. Copy puts the whole address on the clipboard; the QR \
    holds all of it. Whoever pays you sees the same check code before signing.";
const FEES: &str = "m/44'/60'/0'/0/1 of these words sends your private payments, \
    withdrawals, inserts and claims, and pays their fee in ETH. ETH sent to it from your Ethereum \
    account ties the two together in public.";
const SETTLE: &str = "The Private side's 0x account, for network fees";
const FRESH: &str = "Anyone who saw a payment from it can follow what arrives here. A fresh \
    account of this wallet keeps new payments apart.";

/// A name and its value on one line, or the value under its name where the
/// column is too narrow; the y under them.
fn pair(fb: &mut PaintBuffer, c: Rect, y: u32, name: &str, value: &str, kind: Kind) -> u32 {
    let x = c.x;
    let at = text(fb, x, y, Kind::Body, name, DIM);
    if at + px(12) + width(kind, value) > x + c.w {
        let under = y + line(Kind::Body);
        return under + wrapped(fb, x, under, c.w, kind, value, SOFT) + px(4);
    }
    text(fb, at + px(12), y, kind, value, SOFT);
    y + line(Kind::Body).max(line(kind)) + px(4)
}

/// An address on as many lines as it takes, no letter cut; the height used.
fn whole(fb: &mut PaintBuffer, x: u32, y: u32, w: u32, address: &str) -> u32 {
    let pieces = broken(w, Kind::RowMono, address);
    for (piece, row) in pieces.iter().zip(0u32..) {
        text(fb, x, y + row * line(Kind::RowMono), Kind::RowMono, piece, TEXT);
    }
    pieces.len() as u32 * line(Kind::RowMono)
}

/// The Private side's column: the pool address and its check code, or
/// why there is none yet.
pub fn private_col(state: &State, fb: &mut PaintBuffer, c: Rect) {
    let pool = match &state.shield_ui.pool_address {
        Some(Ok(pool)) => pool,
        Some(Err(why)) => {
            wrapped(fb, c.x, c.y, c.w, Kind::Body, why, AMBER);
            return;
        }
        None => {
            wrapped(fb, c.x, c.y, c.w, Kind::Body, WAITING, SOFT);
            return;
        }
    };
    let mut y = c.y;
    text(fb, c.x, y, Kind::Label, "Your private address", DIM);
    y += line(Kind::Label) + px(6);
    y += wrapped(fb, c.x, y, c.w, Kind::RowMono, &short(&pool.text), TEXT) + px(12);
    y = pair(fb, c, y, "Check code", &pool.code, Kind::RowMono) + px(12);
    y += wrapped(fb, c.x, y, c.w, Kind::Hint, WHOLE, DIM) + px(24);
    fees(state, fb, c, y);
}

/* The settle account, which sends the pool's calls and pays their fee. */
fn fees(state: &State, fb: &mut PaintBuffer, c: Rect, y: u32) {
    let Some(settle) = crate::wallet::accounts::settle(state) else { return };
    let mut y = y;
    y += wrapped(fb, c.x, y, c.w, Kind::Label, SETTLE, DIM) + px(6);
    y += whole(fb, c.x, y, c.w, &checksummed_text(&settle.address)) + px(8);
    wrapped(fb, c.x, y, c.w, Kind::Hint, FEES, DIM);
}

/// The Ethereum side's column: the account, its address whole, where it
/// is read and how its key is kept, then the fresh account offered.
pub fn public_col(state: &State, fb: &mut PaintBuffer, c: Rect) {
    let mut y = c.y;
    let over = format!("Account {}", u16::from(state.acct.open) + 1);
    text(fb, c.x, y, Kind::Label, &over, DIM);
    y += line(Kind::Label) + px(6);
    y += whole(fb, c.x, y, c.w, &address_text(state)) + px(16);
    let key =
        if state.vault.saved { "sealed to this machine" } else { "in memory, gone at reboot" };
    y = pair(fb, c, y, "Network", crate::wallet::chain::current().name, Kind::Body);
    y = pair(fb, c, y, "Key", key, Kind::Body);
    if super::receive::fresh_offered(state) {
        notice(fb, c.x, y + px(20), c.w, "This account has paid in public", FRESH);
    }
}
