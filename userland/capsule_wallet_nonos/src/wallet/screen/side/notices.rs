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

//! The notices a home gives above its figures, each only when it holds:
//! no route, a wallet this computer does not keep, a look for accounts that
//! is not over, a payout the pool keeps, and words LONEWOLF does not restore. The figures follow them.

use nonos_app_skeleton::PaintBuffer;

use super::notice::notice;
use crate::wallet::look::pen::px;
use crate::wallet::net::WalletRoute;
use crate::wallet::screen::status_words::capital;
use crate::wallet::state::State;

const UNTAGGED: &str = "They restore here and in ordinary Ethereum wallets, but not in \
    LONEWOLF, as they carry no LONEWOLF tag.";

/// The notices from `y`, `w` wide; the y under them. The words notice is
/// the Private side's, where LONEWOLF opens the same pool account.
pub fn notices(state: &State, fb: &mut PaintBuffer, x: u32, y: u32, w: u32, private: bool) -> u32 {
    let mut y = y;
    if let Some(WalletRoute::Down(why)) = state.net.link.route {
        y = notice(fb, x, y, w, "No route", why) + px(28);
    }
    if let Some(note) = state.vault.kept_note {
        y = notice(fb, x, y, w, "Not kept on this computer", &capital(note)) + px(28);
    }
    if let Some((head, said)) = crate::wallet::accounts::scan_said::home(state) {
        y = notice(fb, x, y, w, head, &said) + px(28);
    }
    if let Some(said) = super::notes_kept::home(state).filter(|_| private) {
        y = notice(fb, x, y, w, "A payout was refused", &said) + px(28);
    }
    if private && state.vault.lonewolf == Some(false) {
        y = notice(fb, x, y, w, "LONEWOLF does not restore these words", UNTAGGED) + px(28);
    }
    y
}
