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

//! Shipping estimate decoding through the settlement wire to the wallet card.

#[path = "../../capsule_wallet_nonos/src/wallet/publish/estimate_refusal.rs"]
mod estimate_refusal;

use nonos_settle_proto::{
    intent_estimate, reply_body, status_reply, ReplyError, EINVAL, ENETDOWN, OP_INTENT,
    WITHDRAW_FEE_CHARGED, WITHDRAW_NO_CREDIT,
};

use estimate_refusal::quote_refusal;

const NO_CREDIT: &[u8] =
    br#"[{"id":2,"error":{"code":3,"message":"execution reverted: nothing to withdraw"}}]"#;
const FEE: &[u8] = br#"[{"id":2, "error" : { "message" : "fee charged", "code" : 3 }}]"#;
const GENERIC: &str = "settle did not quote the transaction; try again";

#[test]
fn the_two_creator_withdrawals_show_their_card_lines() {
    for kind in [17, 18] {
        for (estimate, expected, line) in [
            (NO_CREDIT, WITHDRAW_NO_CREDIT, "Nothing to withdraw yet."),
            (FEE, WITHDRAW_FEE_CHARGED, "The token moved a different amount; nothing was sent."),
        ] {
            let code = intent_estimate(kind, estimate).unwrap_err();
            assert_eq!(code, expected);
            let wire = status_reply(OP_INTENT, 0, 7, code);
            assert_eq!(reply_body(&wire, OP_INTENT, 7), Err(ReplyError::Status(code)));
            assert_eq!(quote_refusal(kind, code), line);
        }
    }
}

#[test]
fn other_intents_and_refusals_keep_the_generic_card_line() {
    for kind in [0, 1, 16, 19, 20, 255] {
        assert_eq!(intent_estimate(kind, NO_CREDIT), Err(EINVAL));
        assert_eq!(intent_estimate(kind, FEE), Err(EINVAL));
        assert_eq!(quote_refusal(kind, WITHDRAW_FEE_CHARGED), GENERIC);
        assert_eq!(quote_refusal(kind, WITHDRAW_NO_CREDIT), GENERIC);
    }
    assert_eq!(quote_refusal(17, ENETDOWN), GENERIC);
    assert_eq!(quote_refusal(18, EINVAL), GENERIC);
}

#[test]
fn unrelated_batch_replies_and_unknown_or_malformed_errors_do_not_give_a_reason() {
    for reply in [
        &br#"[{"id":1,"error":{"message":"nothing to withdraw"}},{"id":2}]"#[..],
        &br#"[{"id":2,"error":{"data":{"message":"nothing to withdraw"}}}]"#[..],
        &br#"[{"id":2,"error":{"message":"execution reverted: zero address"}}]"#[..],
        &br#"[{"id":2,"error":{"message":"fee charged elsewhere"}}]"#[..],
        &br#"[{"id":2,"error":{"message":"fee charged"invalid}}]"#[..],
        &br#"[{"id":2,"message":"fee charged"}]"#[..],
    ] {
        assert_eq!(intent_estimate(17, reply), Err(EINVAL));
    }
}

#[test]
fn a_successful_estimate_still_quotes_and_an_error_cannot_quote() {
    assert_eq!(intent_estimate(17, br#"[{"id":2,"result":"0x5208"}]"#), Ok(21_000));
    let inconsistent = br#"[{"id":2,"result":"0x5208","error":{"message":"fee charged"}}]"#;
    assert_eq!(intent_estimate(18, inconsistent), Err(WITHDRAW_FEE_CHARGED));
}
