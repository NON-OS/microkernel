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

//! Notices under prompts (NKA-2026-107): the shell paints the toasts under
//! every prompt and not at all while the chrome is in the trusted band,
//! toasts not drawn claim no presses, and a notice an app sends is shown
//! under the name of that app.

const CHROME: &str = include_str!("../../capsule_desktop_shell/src/render/chrome.rs");
const LAYER: &str = include_str!("../../capsule_desktop_shell/src/render/toasts/layer.rs");
const NOTIFY: &str = include_str!("../../capsule_desktop_shell/src/server/handlers/notify.rs");
const FROM: &str = include_str!("../../capsule_desktop_shell/src/server/handlers/notify_from.rs");
const BAND: &str = include_str!("../../capsule_desktop_shell/src/server/trusted_band.rs");

fn at(text: &str, s: &str) -> usize {
    text.find(s).unwrap_or_else(|| panic!("missing: {s}"))
}

#[test]
fn toasts_are_painted_under_every_prompt_and_hidden_in_the_band() {
    let toasts = at(
        CHROME,
        "super::toasts::paint_in_chrome(ctx, !crate::server::trusted_band::wants_band(ctx));",
    );
    for prompt in [
        "super::prompts::paint(ctx, Prompt::is_app);",
        "super::prompts::paint(ctx, |p| p == Prompt::PowerOff);",
        "super::input_menu::paint_input_menu(ctx);",
        "super::attention::paint(ctx);",
        "super::lock::paint_prompt(ctx);",
    ] {
        let last = CHROME.rfind(prompt).unwrap_or_else(|| panic!("missing: {prompt}"));
        assert!(toasts < last, "{prompt}");
    }
    // Over the lock screen only the power-off question is drawn, no toast.
    let lock = at(CHROME, "if super::lock::paint_screen(ctx) {");
    let back = lock + at(&CHROME[lock..], "return;");
    assert!(!CHROME[lock..back].contains("toasts"));
    assert_eq!(CHROME.matches("paint_in_chrome(").count(), 1);
    assert!(LAYER.contains("if shown && !ctx.toasts.is_empty() {"));
    assert!(BAND.contains("pub fn wants_band(ctx: &Context) -> bool {"));
    assert!(
        BAND.contains("let want = wants_band(ctx);"),
        "the band and the toasts ask the same question"
    );
}

#[test]
fn hidden_toasts_claim_no_presses() {
    let hide = at(LAYER, "let panel = if shown { bounds(&laid(ctx).1) } else { None };");
    assert!(hide < at(LAYER, "claim_presses(ctx, panel);"));
}

#[test]
fn a_notice_is_shown_under_its_sender_name() {
    let name =
        at(NOTIFY, "let text = super::notify_from::attributed(sender_pid, &body[8..text_end]);");
    assert!(name < at(NOTIFY, "ctx.toasts.push(&text, level, crate::server::toast_clock::now());"));
    assert!(!NOTIFY.contains("ctx.toasts.push(&body["));
    assert!(FROM.contains("find(|e| e.pid == sender)"));
    assert!(FROM.contains("out.extend_from_slice(b\": \");"));
}
