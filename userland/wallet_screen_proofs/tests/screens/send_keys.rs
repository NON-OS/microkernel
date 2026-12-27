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

//! The Ethereum Send and its review by keyboard: the presses each draws,
//! in Tab order, and none that signs or reviews while it is stopped.

use wallet_screen_proofs::wallet::screen::hits::Press;
use wallet_screen_proofs::wallet::state::side::Side;

use crate::side_keys::{column, presses};
use crate::side_states::{self, split};

/// The send form and its review by keyboard: the fields, the coins left
/// to right, then the buttons; the sign button only while it may be held.
pub fn send_presses() {
    use wallet_screen_proofs::wallet::state::{SEND_FIELD_AMOUNT, SEND_FIELD_TO};
    let column = column(Side::Ethereum);
    let form = [
        Press::Field(SEND_FIELD_TO),
        Press::Field(SEND_FIELD_AMOUNT),
        Press::Asset(0),
        Press::Asset(1),
        Press::Asset(2),
        Press::Footer(0),
        Press::Footer(1),
    ];
    assert_eq!(presses(&crate::send_states::filled()), [column.as_slice(), &form].concat());
    let empty = presses(&crate::send_states::empty());
    assert!(!empty.contains(&Press::Footer(0)), "nothing to review yet");
    let review = [Press::Footer(0), Press::Footer(1)];
    assert_eq!(presses(&crate::send_states::review()), [column.as_slice(), &review].concat());
    for s in
        [split(crate::send_states::review()), side_states::no_route(crate::send_states::review())]
    {
        assert!(!presses(&s).contains(&Press::Footer(0)), "no hold while stopped");
    }
    let split_form = presses(&split(crate::send_states::filled()));
    assert!(!split_form.contains(&Press::Footer(0)), "no review while nodes disagree");
    let refused = presses(&crate::send_states::no_fee());
    assert!(refused.contains(&Press::Dismiss), "the refusal can be put away");
}

/// The Private Send and its review by keyboard: the same order, Prove only
/// with a receiver and an amount and no proof under way, the hold only
/// while it may be held.
pub fn private_presses() {
    use crate::private_states::{empty, filled, proving, refused, review, stalled};
    use wallet_screen_proofs::wallet::state::shield_ui::{FIELD_AMOUNT, FIELD_TO};
    let fields = [
        Press::Field(FIELD_TO),
        Press::Field(FIELD_AMOUNT),
        Press::Asset(0),
        Press::Asset(1),
        Press::Asset(2),
    ];
    let column = column(Side::Private);
    assert_eq!(presses(&empty()), [column.as_slice(), &fields].concat(), "nothing to prove");
    let ready = [fields.as_slice(), &[Press::Footer(0)]].concat();
    assert_eq!(presses(&filled()), [column.as_slice(), &ready].concat());
    assert!(!presses(&proving()).contains(&Press::Footer(0)), "one proof at a time");
    assert!(!presses(&split(filled())).contains(&Press::Footer(0)), "no proof while split");
    let reviewed = [Press::Footer(0), Press::Footer(1)];
    assert_eq!(presses(&review()), [column.as_slice(), &reviewed].concat());
    assert!(!presses(&split(review())).contains(&Press::Footer(0)), "no hold while split");
    assert!(presses(&stalled()).contains(&Press::Footer(0)), "a held call is reviewed again");
    assert!(presses(&refused()).contains(&Press::Dismiss), "the shield's refusal is put away");
}

/// On Sepolia NOX has no pinned token code, so it is refused when picked
/// and before Review, never after the network is read; on mainnet it is
/// picked as before.
pub fn sepolia_nox() {
    use wallet_screen_proofs::wallet::chain;
    use wallet_screen_proofs::wallet::send::offered::{offered, NOT_OFFERED};
    use wallet_screen_proofs::wallet::send::{ASSET_ETH, ASSET_NOX, STAGE_FORM};
    chain::pick(true);
    let mut s = crate::send_states::filled();
    crate::side_keys::click(&mut s, Press::Asset(ASSET_NOX));
    assert_eq!((s.send.token, s.failure), (ASSET_ETH, Some(NOT_OFFERED)), "refused when picked");
    s.failure = None;
    s.send.token = ASSET_NOX;
    crate::side_keys::click(&mut s, Press::Footer(0));
    assert_eq!(s.failure, Some(NOT_OFFERED), "and before Review");
    assert!(s.send.draft.is_none() && s.send.stage == STAGE_FORM, "nothing was read or drafted");
    let here = chain::current();
    assert!(offered(here.id, &here.nox, 0) && !offered(here.id, &here.nox, ASSET_NOX));
    chain::pick(false);
    let mut s = crate::send_states::filled();
    crate::side_keys::click(&mut s, Press::Asset(ASSET_NOX));
    assert_eq!((s.send.token, s.failure), (ASSET_NOX, None), "mainnet holds its code");
    let here = chain::current();
    assert!(offered(here.id, &here.nox, ASSET_NOX));
}
