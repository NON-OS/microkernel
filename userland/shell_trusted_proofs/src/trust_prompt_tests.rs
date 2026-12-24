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

//! The trust prompt: it names the key as the Marketplace card does, only a
//! click on Trust approves it, and each answer leaves its toast.

use crate::state::consent_guard::{counts, Via, GUARD_MS};
use crate::state::trust_words::{answered, body, key_text, NOT_TRUSTED, RIGHTS};
use crate::store::developer_key::shown;
use crate::trust_ask_tests::key;

/// The id of `key()` as the Marketplace pins it.
const KEY_ID: &str = "e528e95798037df410543d9f31e396ecdd458d71b157d6014398bae32fb56c65";

#[test]
fn the_key_is_named_as_the_marketplace_card_names_it() {
    let card = shown(b"community.hello", &key()).unwrap();
    assert_eq!(key_text(&key()), card, "byte for byte");
    let groups: Vec<&str> = card.split(' ').collect();
    assert_eq!(groups.len(), 16);
    assert!(groups.iter().all(|g| g.len() == 4));
    assert_eq!(groups.concat(), KEY_ID);
    let said = body("Hello App", &key(), false);
    assert_eq!(said, format!("Hello App. {RIGHTS} Developer key: {card}"));
    assert_eq!(RIGHTS, "Apps signed by this key run on this machine with the rights they ask for.");
}

#[test]
fn no_key_ever_approves_and_a_click_does_only_after_the_guard() {
    const RAISED: i64 = 10_000;
    for dt in [-5, 0, 1, GUARD_MS - 1, GUARD_MS, GUARD_MS + 1, 60_000] {
        let now = RAISED + dt;
        assert!(!counts(Some(RAISED), now, Via::Key, true), "no key approves, {dt} ms");
        let late = dt >= GUARD_MS;
        assert_eq!(counts(Some(RAISED), now, Via::Click, true), late, "Trust at {dt} ms");
        assert_eq!(counts(Some(RAISED), now, Via::Key, false), late, "Esc at {dt} ms");
        assert_eq!(counts(Some(RAISED), now, Via::Click, false), late, "outside at {dt} ms");
    }
}

#[test]
fn the_toasts_say_what_happened() {
    assert_eq!(answered(b"Hello", false, Some(0)), b"Trusted the developer key of Hello");
    assert_eq!(answered(b"Hello", false, Some(-1)), b"The market did not take the key (EPERM)");
    assert_eq!(answered(b"Hello", false, Some(-90)), b"The market did not take the key (EMSGSIZE)");
    assert_eq!(answered(b"Hello", false, Some(-7)), b"The market did not take the key (-7)");
    assert_eq!(answered(b"Hello", false, None), b"The market did not take the key (no reply)");
    assert_eq!(NOT_TRUSTED, b"Not trusted");
}

/* EIO: the market holds the answer this boot, but its keys did not reach
 * the disk. A key taken back is trusted again after a restart: the person
 * is told, never shown the answer as kept. */
#[test]
fn an_answer_held_this_boot_only_says_so() {
    let trusted = answered(b"Hello", false, Some(-5));
    assert_eq!(
        trusted,
        b"Trusted the developer key of Hello for this boot only: it could not be kept on the disk"
    );
    let taken_back = answered(b"Hello", true, Some(-5));
    assert_eq!(
        taken_back,
        b"Stopped trusting the developer key of Hello for this boot only: \
          it is trusted again after a restart"
    );
}

const ANSWER: &str =
    include_str!("../../capsule_desktop_shell/src/server/handlers/trust_key/answer.rs");

const KEYS: &str = include_str!("../../capsule_desktop_shell/src/server/handlers/dialog_key.rs");

const CLICKS: &str =
    include_str!("../../capsule_desktop_shell/src/server/handlers/prompt_click.rs");

const DISPATCH: &str = include_str!("../../capsule_desktop_shell/src/server/dispatch.rs");

#[test]
fn keys_and_presses_reach_the_prompt_only_through_the_guard() {
    assert!(KEYS.contains("Prompt::Trust => super::trust_key::key(ctx, choice),"));
    assert!(CLICKS.contains("super::trust_key::click(ctx, choice);"));
    assert!(ANSWER.contains("if takes(ctx, Via::Key, choice) {"));
    assert!(ANSWER.contains("if takes(ctx, Via::Click, choice) {"));
    assert!(ANSWER.contains("counts(raised, mk_uptime_ms(), via, choice == Choice::Act)"));
    assert!(ANSWER.contains("let Some(ask) = ctx.pending.trust_ask.take() else"));
    assert!(DISPATCH.contains("OP_ASK_TRUST_KEY | OP_ASK_UNTRUST_KEY => {"));
    assert!(DISPATCH.contains("handlers::trust_key::handle(ctx, sender_pid, &req, body, tx)"));
}
