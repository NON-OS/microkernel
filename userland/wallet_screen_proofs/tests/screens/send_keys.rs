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

use crate::side_keys::{column, presses};
use crate::side_states::{self, split};

/// The send form and its review by keyboard: the fields, the coins left
/// to right, then the buttons; the sign button only while it may be held.
pub fn send_presses() {
    use wallet_screen_proofs::wallet::state::{SEND_FIELD_AMOUNT, SEND_FIELD_TO};
    let column = column();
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
