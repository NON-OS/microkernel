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

//! What stops a payment on a send or review screen, said above its
//! buttons: the reason the last step was refused (pressed away), no
//! route, or two nodes that disagree.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::notice::notice;
use crate::wallet::look::pen::px;
use crate::wallet::net::WalletRoute;
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::state::State;

/// The stops from `y`, `w` wide; the y under them.
pub fn stops(state: &State, fb: &mut PaintBuffer, x: u32, y: u32, w: u32) -> u32 {
    let mut y = y;
    let pool = state.view == crate::wallet::state::VIEW_SHIELD;
    if let Some(why) = state.shield_ui.failure.as_deref().filter(|_| pool) {
        let end = notice(fb, x, y, w, "Stopped before signing", why);
        hits::put(Press::Dismiss, Rect::new(x, y, w, end - y));
        y = end + px(20);
    }
    if let Some(why) = state.failure {
        let end = notice(fb, x, y, w, "Stopped before signing", why);
        hits::put(Press::Dismiss, Rect::new(x, y, w, end - y));
        y = end + px(20);
    }
    if let Some(why) = crate::wallet::event::hold_why::unsigned(state) {
        y = notice(fb, x, y, w, "Nothing was signed", why) + px(20);
    }
    if state.failure.is_none() && state.history.told.is_some() {
        let (head, why) = crate::wallet::history::UNLISTED;
        y = notice(fb, x, y, w, head, why) + px(20);
    }
    if let Some(WalletRoute::Down(why)) = state.net.link.route {
        y = notice(fb, x, y, w, "No route", why) + px(20);
    }
    if let Some(s) = &state.agree.split {
        let body = alloc::format!(
            "{} differs between {} and {}. Nothing can be sent until they agree.",
            s.what,
            s.hosts[0].0,
            s.hosts[1].0
        );
        y = notice(fb, x, y, w, "Two nodes disagree", &body) + px(20);
    }
    y
}
