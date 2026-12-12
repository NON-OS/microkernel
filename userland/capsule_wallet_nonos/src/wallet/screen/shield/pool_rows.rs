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
/* The balances of the depth 26 pool account, one row for each asset held. */

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use crate::wallet::etna::parts::fact::fact;
use crate::wallet::etna::parts::tile::{row_height, tile, tile_row};
use crate::wallet::etna::tokens::TEXT_3;
use crate::wallet::etna::wrap::wrapped;
use crate::wallet::etna::Role;
use crate::wallet::nox::NOX_DECIMALS;
use crate::wallet::shield::pool_amount::{line, UNREAD};
use crate::wallet::shield::pool_view::Holding;
use crate::wallet::state::State;

const EMPTY: &str = "This account holds nothing in the pool yet.";

/* The name of an asset and its balance line; an asset the wallet does not
 * know is named by its contract and counted in units of the pool. */
fn row(h: &Holding) -> (String, String) {
    let chain = crate::wallet::chain::current();
    if h.asset == [0; 20] {
        (String::from("Shielded ETH"), line(h, 18, 4))
    } else if h.asset == chain.nox {
        (String::from("Shielded NOX"), line(h, NOX_DECIMALS, 2))
    } else if h.asset == chain.usdc {
        (String::from("Shielded USDC"), line(h, 6, 2))
    } else {
        let name = format!("0x{:02x}{:02x}\u{2026}{:02x}", h.asset[0], h.asset[1], h.asset[19]);
        (name, format!("{} units (+{} pending)", h.spendable, h.pending))
    }
}

pub(super) fn balances(state: &State, fb: &mut PaintBuffer, c: Rect, y: u32) -> u32 {
    let Some(view) = &state.shield_ui.pool else {
        return fact(fb, c.x, y, c.w, "pool", UNREAD);
    };
    if view.held.is_empty() {
        return wrapped(fb, c.x as i32, y as i32, c.w as i32, Role::Lead, EMPTY, TEXT_3) as u32;
    }
    let at = Rect::new(c.x, y, c.w, row_height() * view.held.len() as u32);
    tile(fb, at);
    for (i, h) in view.held.iter().enumerate() {
        let (name, value) = row(h);
        let last = i + 1 == view.held.len();
        tile_row(fb, at, y + row_height() * i as u32, &name, &value, last);
    }
    at.h
}
