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

//! ASK_UNTRUST_KEY from the Marketplace: the same request raises the
//! prompt to stop trusting the key, a click on Stop trusting sends the
//! market OP_UNTRUST_LOCAL and nothing else, and its words and toasts say
//! what the answer means.

use nonos_market_proto::{HDR_LEN, OP_TRUST_LOCAL, OP_UNTRUST_LOCAL};

use crate::protocol::{OP_ASK_REVIEW, OP_ASK_TRUST_KEY, OP_ASK_UNTRUST_KEY};
use crate::state::trust_ask::{check, market_op, trust_frame, trust_status};
use crate::state::trust_words::{answered, body, declined, key_text, title, LOSES};
use crate::trust_ask_tests::{key, reply};

const ASK: &str = include_str!("../../capsule_desktop_shell/src/server/handlers/trust_key/ask.rs");
const PROMPT: &str = include_str!("../../capsule_desktop_shell/src/render/trust_prompt.rs");
const BUTTONS: &str = include_str!("../../capsule_desktop_shell/src/render/prompt_buttons.rs");

#[test]
fn the_op_is_its_own_and_only_it_raises_the_prompt_to_stop() {
    assert_eq!(OP_ASK_UNTRUST_KEY, 0x0019);
    assert!(![OP_ASK_TRUST_KEY, OP_ASK_REVIEW].contains(&OP_ASK_UNTRUST_KEY));
    let mut body = key().to_vec();
    body.push(5);
    body.extend_from_slice(b"Hellocommunity.hello");
    assert!(!check(true, &body, false, 0).unwrap().revoke, "a body alone never revokes");
    assert!(ASK.contains("ask.revoke = req.op == OP_ASK_UNTRUST_KEY;"));
    assert!(PROMPT.contains("buttons: if ask.revoke { UNTRUST } else { TRUST },"));
    assert!(BUTTONS.contains(r#"[("Stop trusting", Kind::Primary), ("Keep", Kind::Secondary)]"#));
}

#[test]
fn stop_trusting_sends_the_market_op_17_with_exactly_the_key() {
    assert_eq!((market_op(false), market_op(true)), (OP_TRUST_LOCAL, OP_UNTRUST_LOCAL));
    assert_eq!(OP_UNTRUST_LOCAL, 17);
    let tx = trust_frame(&key(), true, 0x1234).unwrap();
    assert_eq!(&tx[6..8], &OP_UNTRUST_LOCAL.to_le_bytes());
    assert_eq!(&tx[HDR_LEN..], &key());
    assert_eq!(trust_status(&reply(OP_UNTRUST_LOCAL, 9, -61), true, 9), Some(-61));
    assert_eq!(trust_status(&reply(OP_TRUST_LOCAL, 9, 0), true, 9), None, "the trust answer");
    assert_eq!(trust_status(&reply(OP_UNTRUST_LOCAL, 9, 0), false, 9), None, "the other way");
}

#[test]
fn the_words_say_what_stopping_means() {
    assert_eq!(title(true), "Stop trusting this developer key?");
    assert_eq!(title(false), "Trust this developer key?");
    let said = body("Hello App", &key(), true);
    assert_eq!(said, format!("Hello App. {LOSES} Developer key: {}", key_text(&key())));
    assert_eq!(
        LOSES,
        "Apps signed by this key are no longer vouched for here, and none installs until the key \
         is trusted again."
    );
    assert_eq!((declined(true), declined(false)), (&b"Still trusted"[..], &b"Not trusted"[..]));
    assert_eq!(answered(b"Hello", true, Some(0)), b"Stopped trusting the developer key of Hello");
    assert_eq!(
        answered(b"Hello", true, Some(-61)),
        b"The market did not take back the key (ENODATA)"
    );
    assert_eq!(answered(b"Hello", true, None), b"The market did not take back the key (no reply)");
}
