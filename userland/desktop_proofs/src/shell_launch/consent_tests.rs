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
//! The launch requests a Terminal makes of the shell (OP_LAUNCH_LIST,
//! A consent prompt a Terminal's request raised: no input answers it inside
//! the guard, no key ever approves it, a click approves it after, and a
//! second request never replaces the prompt on screen. The person's own
//! prompt takes every answer, as before.

use super::consent_guard::{counts, Via, GUARD_MS};

const RAISED: i64 = 50_000;

#[test]
fn the_persons_own_prompt_takes_every_answer() {
    for via in [Via::Key, Via::Click] {
        for approve in [true, false] {
            assert!(counts(None, 0, via, approve));
        }
    }
}

#[test]
fn nothing_answers_a_requested_prompt_inside_the_guard() {
    // A key or click already on its way when the prompt appears lands here.
    for dt in 0..GUARD_MS {
        for via in [Via::Key, Via::Click] {
            for approve in [true, false] {
                assert!(!counts(Some(RAISED), RAISED + dt, via, approve), "{dt} ms");
            }
        }
    }
    assert!(!counts(Some(RAISED), RAISED - 1, Via::Click, true), "a clock before the prompt");
}

#[test]
fn after_the_guard_a_click_answers_and_a_key_only_declines() {
    for dt in [GUARD_MS, GUARD_MS + 1, 10_000, 3_600_000] {
        let now = RAISED + dt;
        assert!(counts(Some(RAISED), now, Via::Click, true), "a click on Approve");
        assert!(counts(Some(RAISED), now, Via::Click, false), "a click off it declines");
        assert!(counts(Some(RAISED), now, Via::Key, false), "Esc declines");
        assert!(!counts(Some(RAISED), now, Via::Key, true), "no key approves, {dt} ms");
    }
}

const INSTALLED: &str =
    include_str!("../../../capsule_desktop_shell/src/server/handlers/launch_by_name/installed.rs");
const CONSENT: &str = include_str!("../../../capsule_desktop_shell/src/server/handlers/consent.rs");
const KEYS: &str = include_str!("../../../capsule_desktop_shell/src/server/handlers/dialog_key.rs");
const CLICKS: &str =
    include_str!("../../../capsule_desktop_shell/src/server/handlers/prompt_click.rs");

#[test]
fn a_second_request_never_replaces_the_prompt_and_every_answer_is_guarded() {
    let refuse = INSTALLED.find("return (Status::Refused, PROMPT_UP.to_vec());").unwrap();
    let take = INSTALLED.find("ctx.pending.pending_consent = Some(name);").unwrap();
    assert!(refuse < take, "a prompt up is refused before the name is written");
    assert!(INSTALLED.contains("ctx.pending.consent_raised = Some(nonos_libc::mk_uptime_ms());"));
    assert!(CONSENT.contains(
        "counts(ctx.pending.consent_raised, mk_uptime_ms(), Via::Click, choice == Choice::Act)"
    ));
    assert!(CONSENT.contains("Via::Key, choice == Choice::Act)"));
    // Both ways in reach the prompt through those two guarded answers.
    assert!(KEYS.contains("Prompt::Consent => super::consent::key(ctx, choice),"));
    assert!(CLICKS.contains("super::consent::click(ctx, choice);"));
    assert!(CONSENT.contains("ctx.pending.consent_raised = None;"), "answered, the mark goes");
}
