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

//! Where the shell hooks the lock in, read from its source: input reaches
//! the lock before anything else; the lock screen is painted alone; the
//! chrome goes to the trusted band and holds the grab for it; Super+L locks
//! and nothing locks without a passphrase; the lid locks when Settings says
//! so; the record on disk is the keyring blob and never the passphrase.

use nonos_toolkit::theme::{from_theme, Theme, SCHEMES};

use crate::shell_lock::veil::ground;

const FRAME: &str = include_str!("../../../../capsule_desktop_shell/src/server/input/frame.rs");
const CHROME: &str = include_str!("../../../../capsule_desktop_shell/src/render/chrome.rs");
const BAND: &str = include_str!("../../../../capsule_desktop_shell/src/server/trusted_band.rs");
const GRABS: &str = include_str!("../../../../capsule_desktop_shell/src/server/grabs.rs");
const CHORDS: &str = include_str!("../../../../capsule_desktop_shell/src/server/input/chords.rs");
const LOCK: &str = include_str!("../../../../capsule_desktop_shell/src/server/lock/mod.rs");
const CHECK: &str = include_str!("../../../../capsule_desktop_shell/src/server/lock/check.rs");
const KEEP: &str = include_str!("../../../../capsule_desktop_shell/src/server/lock/keep.rs");
const LID: &str = include_str!("../../../../capsule_desktop_shell/src/server/handlers/lid.rs");
const SCREEN: &str = include_str!("../../../../capsule_desktop_shell/src/render/lock/screen.rs");
const SHOW: &str = include_str!("../../../../capsule_desktop_shell/src/render/chrome/show.rs");
const TICK: &str = include_str!("../../../../capsule_desktop_shell/src/server/lock/tick.rs");
const START: &str = include_str!("../../../../capsule_desktop_shell/src/server/lock/start.rs");

#[test]
fn the_lock_takes_input_before_anything_else() {
    let lock = FRAME.find("crate::server::lock::filter(ctx, by, kind, buf)").unwrap();
    let attention = FRAME.find("handlers::attention::filter").unwrap();
    let keys = FRAME.find("super::key::key(").unwrap();
    assert!(lock < attention && lock < keys);
}

#[test]
fn the_lock_screen_is_painted_alone_on_a_ground_of_its_own() {
    let lock = CHROME.find("super::lock::paint_screen(ctx)").unwrap();
    let clear = CHROME.find("clear_overlay::clear_overlay(ctx)").unwrap();
    let toasts = CHROME.find("super::toasts::paint_in_chrome(ctx,").unwrap();
    assert!(lock < clear && lock < toasts, "nothing of the chrome, toasts included, under it");
    assert!(CHROME[lock..clear].contains("return;"));
    let painted = "let curtain = ground(roles().bg.argb(), ctx.lock.lets_through());";
    assert!(SCREEN.contains(painted), "the curtain is the ground");
    assert!(SCREEN.contains("Rect { x: 0, y: 0, w: ctx.width, h: ctx.height }, curtain"));
    for s in SCHEMES {
        let t = Theme::from_roles(s.bg & 0x00FF_FFFF, s.surface, s.accent, s.text, s.border);
        let bg = from_theme(&t).bg.argb();
        assert_eq!(ground(bg, false), bg, "the curtain is opaque in every scheme");
    }
}

/// Over a picture the clock, the date, the field and the note are on a card
/// of the opaque ground their colours are for, drawn before them.
#[test]
fn nothing_on_the_lock_screen_is_read_off_the_picture() {
    let one = &SCREEN[SCREEN.find("fn one(").unwrap()..];
    let card = one.find("super::rect(card(o, unit(), last + line_h(UI_PX)))").unwrap();
    let filled = one.find("fill(ctx, r, k.bg.argb());").unwrap();
    let time = one.find("text_aa(ctx, centre(label, TIME_PX)").unwrap();
    assert!(one.find("if ctx.lock.lets_through() {").unwrap() < card);
    assert!(card < filled && filled < time);
}

/// The picture shows only while the wallpaper service runs, looked up when
/// the screen locks and each second after, and the frame says it is opaque
/// only when it is.
#[test]
fn the_ground_closes_when_the_wallpaper_service_is_gone() {
    let looked = "ctx.lock.picture.look(crate::setup::try_wallpaper());";
    let cover = LOCK.find("pub(crate) fn cover(ctx: &mut Context) {").unwrap();
    let (at, painted) = (LOCK.find(looked).unwrap(), LOCK[cover..].find("repaint(ctx)").unwrap());
    assert!(cover < at && at < cover + painted);
    let again = "if ctx.lock.picture.look(crate::setup::try_wallpaper()) {\n                crate::server::repaint::repaint(ctx);";
    assert!(TICK.contains(again));
    assert!(SHOW.contains("ctx.lock.screen.covers() && !ctx.lock.lets_through();"));
}

#[test]
fn the_band_and_the_grab_follow_the_lock() {
    assert!(BAND.contains("|| ctx.lock.in_band()"));
    assert!(GRABS.contains("|| ctx.lock.in_band()"));
}

#[test]
fn super_l_locks_and_nothing_locks_without_a_passphrase() {
    assert!(CHORDS.contains("escape::is_lock_chord(kind, code, flags)"));
    assert!(CHORDS.contains("crate::server::lock::lock_now(ctx)"));
    let offered = LOCK.find("if !ctx.lock.offered() {").unwrap();
    let cover = LOCK.find("    cover(ctx);\n}").unwrap();
    assert!(offered < cover);
}

#[test]
fn the_power_key_asks_over_the_lock_and_chords_are_dropped() {
    use crate::shell_lock::route::{route, Locked, Seen};
    let key = |power, system, chord| Seen::Key { power, system, chord };
    assert_eq!(route(key(true, true, false), false, false), Locked::AskPowerOff);
    assert_eq!(route(key(false, true, false), false, false), Locked::SystemKey);
    assert_eq!(route(key(false, false, true), false, false), Locked::Drop);
    assert_eq!(route(key(false, false, false), false, false), Locked::Field);
    assert_eq!(route(Seen::Press, false, false), Locked::Drop, "a press reaches nothing behind");
    assert_eq!(route(Seen::Other, false, false), Locked::Drop);
    // While the question is up, its keys and presses are its own, the field none.
    for seen in [key(false, false, false), key(true, true, false), Seen::Press] {
        assert_eq!(route(seen, true, true), Locked::Prompt, "{seen:?}");
    }
    assert_eq!(route(Seen::Other, true, true), Locked::Drop);
    assert!(CHECK.contains("power: system_key(code) == Some(SystemKey::Power),"));
    assert!(CHECK.contains("chord: nonos_lock::rules::chord(flags),"));
    // The prompt that sets the passphrase drops the same chords, by the same rule.
    let prompt = include_str!("../../../../capsule_desktop_shell/src/server/lock/prompt.rs");
    assert!(prompt.contains("if nonos_lock::rules::chord(read_u16(buf, 10).unwrap_or(0)) {"));
    assert!(!prompt.contains("MOD_CTRL") && !CHECK.contains("const MOD_ALT"));
    assert!(CHECK.contains("match route(seen, ctx.trusted.power_off.showing(), buttons) {"));
    assert!(CHECK.contains("crate::server::handlers::power_off::ask(ctx);"));
    assert!(CHECK.contains("crate::server::handlers::power_off::click(ctx, by, x, y);"));
    // Drawn over the lock, and the pointer drawn over it.
    assert!(CHROME.contains(
        "if super::lock::paint_screen(ctx) {\n        // The power-off question, asked by the Power key, over the lock.\n        super::prompts::paint(ctx, |p| p == Prompt::PowerOff);\n        return;"
    ));
    assert!(LOCK.contains("if ctx.trusted.power_off.showing() {\n        at.extend(crate::render::prompts::panel(ctx));"));
}

#[test]
fn the_lid_locks_when_settings_say_so() {
    assert!(LID.contains("crate::state::lid::locks(lock_on_lid(), ctx.lock.offered())"));
    assert!(LID.contains("Field::LockOnLid"));
    use crate::shell_system_keys::lid::locks;
    assert!(locks(true, true));
    assert!(!locks(false, true));
    assert!(!locks(true, false));
}

#[test]
fn the_record_on_disk_is_the_keyrings_blob_on_a_keeping_boot() {
    assert!(KEEP.contains("const PATH: &[u8] = b\"/nonos/lock/record\";"));
    assert!(KEEP.contains("if !mk_keeping() {"));
    assert!(!KEEP.contains("field"), "no passphrase field reaches the disk");
}

#[test]
fn auto_lock_locks_only_with_a_passphrase_and_says_nothing_without() {
    let idle = LOCK.find("pub fn lock_idle(ctx: &mut Context) {").unwrap();
    let body = &LOCK[idle..LOCK[idle..].find("\n}\n").map_or(LOCK.len(), |e| idle + e)];
    assert!(body.contains("if ctx.lock.offered() && !ctx.lock.screen.covers() {"));
    assert!(!body.contains("toasts"), "nothing said to an empty room");
    let notice = FRAME.find("router_notice::is_idle_lock(buf)").unwrap();
    let lock = FRAME.find("crate::server::lock::filter(ctx, by, kind, buf)").unwrap();
    assert!(notice < lock, "an auto-lock notice is no key for the field");
}

/// Unlocked, the curtain still shown leaves the trusted band before the
/// the chrome of the desktop is painted, so the compositor moves an opaque twin
/// (compositor state/twin.rs) and composes the screen once, for the chrome.
#[test]
fn the_curtain_leaves_the_trusted_band_before_the_chrome_is_painted() {
    let release = CHECK.find("fn release(ctx: &mut Context) {").unwrap();
    let body = &CHECK[release..];
    let moved = body.find("crate::server::trusted_band::sync(ctx);").unwrap();
    let painted = body.find("crate::server::repaint::repaint(ctx);").unwrap();
    let told = body.find("super::router::tell(ctx);").unwrap();
    assert!(told < moved && moved < painted);
}

#[test]
fn a_boot_with_a_passphrase_set_starts_locked() {
    // The passphrase is the login: the shell covers at start when the
    // keyring holds one, after the blob on disk is handed back to it, as
    // well as when the router was already locked.
    // The disk is asked first (start::disk hands its blob back), and the
    // screen also stays covered while the disk has not said (disk_tests.rs).
    assert!(START.contains("Some(blob) => load(ctx, &blob),"));
    let disk = START.find("    disk(ctx);\n").unwrap();
    let held = START
        .find("if was_locked || ctx.lock.offered() || ctx.lock.held_for_disk {\n")
        .unwrap();
    let branch = &START[held..held + START[held..].find("\n    }\n").unwrap()];
    assert!(branch.contains("\n        cover(ctx);"), "covered in that branch");
    assert!(disk < held);
}

/// A lock screen came up in a walk with nothing on serial to say why: each
/// way it comes up says its cause just before, and only when it will come up.
#[test]
fn each_way_the_lock_comes_up_says_its_cause_first() {
    let pairs = [
        (CHORDS, "words::BY_CHORD_LINE", "crate::server::lock::lock_now(ctx)"),
        (LID, "words::BY_LID_LINE", "crate::server::lock::lock_now(ctx)"),
        (LOCK, "say_why(ctx, words::BY_IDLE_LINE)", "        cover(ctx);"),
        (START, "words::BY_START_LINE", "        cover(ctx);"),
    ];
    for (src, said, locks) in pairs {
        let s = src.find(said).unwrap_or_else(|| panic!("{said} is said"));
        let l = s + src[s..].find(locks).unwrap_or_else(|| panic!("{locks} after {said}"));
        assert!(s < l);
    }
    let why = LOCK.find("pub fn say_why(").unwrap();
    let body = &LOCK[why..LOCK[why..].find("\n}\n").map_or(LOCK.len(), |e| why + e)];
    assert!(body.contains("if ctx.lock.offered() && !ctx.lock.screen.covers() {"));
    let words = include_str!("../../../../capsule_desktop_shell/src/state/lock/words.rs");
    for line in ["BY_CHORD_LINE", "BY_LID_LINE", "BY_IDLE_LINE", "BY_START_LINE"] {
        let at = words.find(&format!("pub const {line}: &[u8] = b\"[SHELL] lock: ")).unwrap();
        assert!(words[at..].split_once('\n').unwrap().0.ends_with("\\n\";"), "{line}");
    }
}
