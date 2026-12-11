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

//! The views of the publisher screen (views.rs) through settle READ while no
//! transaction is under way: the next one asked when due, on the network
//! now, and its answer taken, or asked again after EVERY_MS.

use alloc::vec::Vec;

use nonos_settle_proto::parse_read_reply;

use super::kec::Kec;
use super::send_drive::EVERY_MS;
use super::sending::Asked;
use super::views::Views;
use crate::wallet::chain;
use crate::wallet::state::State;

pub(super) fn ask(state: &mut State, now_ms: u64) -> Option<(Asked, Vec<u8>)> {
    let p = &mut state.publisher;
    let e = p.entry.as_ref()?;
    let chain_id = chain::current().id;
    let account = state.acct.address;
    if p.views.for_account(chain_id, &account).is_none() {
        p.views = Views { chain_id, account, ..Views::default() };
    }
    let typed = super::work_flow::machine_id(&p.machine);
    if p.views.machine_id != typed {
        p.views.machine_id = typed;
        p.views.machine = None;
    }
    let r = p.views.next(&Kec, e, &account, now_ms)?;
    Some((Asked::View { view: r.view, chain_id, account }, r.encode()?))
}

/// Whether the screen changed.
pub(super) fn took(state: &mut State, view: u16, r: Result<Vec<u8>, i32>, now_ms: u64) -> bool {
    let views = &mut state.publisher.views;
    let words = r.ok().and_then(|b| parse_read_reply(&b));
    if !words.is_some_and(|w| views.took(view, w)) {
        views.next_ms = now_ms.saturating_add(EVERY_MS);
    }
    true
}
