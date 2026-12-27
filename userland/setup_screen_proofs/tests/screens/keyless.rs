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

//! Setup on a machine where no key comes: after the quiet, screen 1 says so
//! with what was found, and every screen that takes typing can be typed on
//! by the pointer alone, a name and a passphrase included.

use nonos_libc::{InputEvent, INPUT_KIND_BUTTON_DOWN, INPUT_KIND_KEY_DOWN};
use setup_screen_proofs::keyless::quiet::QUIET_MS;
use setup_screen_proofs::keyless::{caps, Found, Keyless, SHIFT};
use setup_screen_proofs::lock::Stage;
use setup_screen_proofs::render::screens::draw;
use setup_screen_proofs::server::order::{HOST, KEYBOARD, LOCK, NAME};
use setup_screen_proofs::server::press::outcome;
use setup_screen_proofs::server::step::Outcome;
use setup_screen_proofs::state::Context;

use nonos_brand::screen::spots::{Press, Spot};

const SIZES: [(u32, u32); 3] = [(1280, 720), (1920, 1080), (3840, 2160)];

fn click(ctx: &mut Context, s: &Spot) -> Option<Outcome> {
    let (x, y) = ((s.x + s.w / 2) as i32, (s.y + s.h / 2) as i32);
    let ev = InputEvent {
        kind: INPUT_KIND_BUTTON_DOWN,
        flags: 0,
        code: 1,
        x,
        y,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    };
    outcome(ctx, &ev)
}

fn key_spot(ctx: &Context, code: u32) -> Option<Spot> {
    ctx.spots.all().into_iter().rev().find(|s| s.press == Press::Key(code))
}

/// Type `text` with the keyboard on screen, a click a key, Shift as needed.
fn type_by_pointer(ctx: &mut Context, text: &[u8]) {
    for &b in text {
        let code = u32::from(b);
        if key_spot(ctx, code).is_none() {
            let shift = key_spot(ctx, SHIFT).expect("Shift on screen");
            assert!(matches!(click(ctx, &shift), Some(Outcome::Stay)));
            draw(ctx);
        }
        let spot = key_spot(ctx, code).unwrap_or_else(|| panic!("no key for {:?}", b as char));
        let _ = click(ctx, &spot);
        draw(ctx);
    }
}

fn offered(step: u8, (w, h): (u32, u32), px: &mut Vec<u32>) -> Context {
    px.resize((w * h) as usize, 0);
    let mut ctx = crate::state::context(px.as_mut_ptr() as u64, w, h, step);
    ctx.keyless = Keyless::default();
    assert!(ctx.keyless.tick(QUIET_MS, || Found {
        built_in: false,
        usb: true,
        ..Found::default()
    }));
    draw(&ctx);
    ctx
}

#[test]
fn the_quiet_offers_the_keyboard_on_screen_and_a_key_takes_it_back() {
    let mut k = Keyless::default();
    let found = || Found { built_in: true, usb: false, ..Found::default() };
    assert!(!k.tick(QUIET_MS - 1, found), "too soon");
    assert!(k.tick(QUIET_MS, found) && k.offered);
    assert!(!k.tick(QUIET_MS + 1_000, found), "nothing new to show");
    assert!(
        k.tick(QUIET_MS + 2_000, || Found { built_in: true, usb: true, ..Found::default() }),
        "a driver came up"
    );
    k.key();
    assert!(!k.offered && !k.tick(QUIET_MS * 4, found), "a key came: no more offered");
}

#[test]
fn screen_one_says_no_key_came_and_what_was_found() {
    let k = Found { built_in: false, usb: true, ..Found::default() }.lines();
    assert_eq!(k[0], b"Built-in keyboard: none answered.");
    assert_eq!(k[1], &b"USB keyboard: the ports are read; no USB keyboard sent a key."[..]);
    let k = Found { built_in: true, usb: false, ..Found::default() }.lines();
    assert!(k[0].starts_with(b"Built-in keyboard: its controller answered"));
    assert_eq!(k[1], b"USB keyboard: the USB ports are not read.");
    // With DMA protection off no USB controller may be claimed: said, with the way on.
    let k = Found { built_in: true, usb: false, dma_off: true, ..Found::default() }.lines();
    let usb = core::str::from_utf8(k[1]).unwrap();
    assert!(usb.contains("DMA protection is off, so no USB controller may be claimed"), "{usb}");
    assert!(usb.contains("Turn VT-d or AMD-Vi on in the firmware"));
    let read = Found { usb: true, dma_off: true, ..Found::default() }.lines();
    assert_eq!(read[1], &b"USB keyboard: the ports are read; no USB keyboard sent a key."[..]);
    for size in SIZES {
        let mut px = Vec::new();
        let ctx = offered(KEYBOARD, size, &mut px);
        assert_eq!(ctx.spots.all().iter().filter(|s| matches!(s.press, Press::Row(_))).count(), 6);
        assert!(key_spot(&ctx, 0x0D).is_some(), "Next by the pointer, {size:?}");
        assert!(key_spot(&ctx, u32::from(b'q')).is_none(), "no keyboard on screen 1");
    }
}

#[test]
fn a_key_from_a_keyboard_takes_the_keyboard_on_screen_away() {
    let mut px = Vec::new();
    let mut ctx = offered(NAME, (1920, 1080), &mut px);
    assert!(key_spot(&ctx, u32::from(b'q')).is_some());
    let ev = InputEvent {
        kind: INPUT_KIND_KEY_DOWN,
        flags: 0,
        code: u32::from(b'a'),
        x: 0,
        y: 0,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    };
    let _ = outcome(&mut ctx, &ev);
    ctx.spots.clear();
    draw(&ctx);
    assert!(key_spot(&ctx, u32::from(b'q')).is_none());
    assert_eq!(ctx.name.typed(), b"a");
}

#[test]
fn a_keyboard_gone_quiet_and_the_pointer_used_bring_the_keyboard_on_screen_back() {
    let found = || Found { built_in: true, ..Found::default() };
    let mut k = Keyless::default();
    assert!(k.tick(QUIET_MS, found));
    k.key();
    assert!(!k.tick(QUIET_MS + 10, found), "the key is the start of a new quiet");
    k.pointer();
    assert!(!k.tick(QUIET_MS * 2, found), "the keyboard has not been quiet long enough");
    assert!(k.tick(QUIET_MS * 2 + 10, found) && k.offered, "quiet, and the pointer used");
    let mut idle = Keyless::default();
    assert!(idle.tick(QUIET_MS, found));
    idle.key();
    assert!(!idle.tick(QUIET_MS * 10, found), "a working keyboard left alone: nothing offered");
}

#[test]
fn a_click_after_the_keyboard_went_quiet_offers_typing_by_pointer_again() {
    let mut px = Vec::new();
    let mut ctx = offered(NAME, (1920, 1080), &mut px);
    let ev = InputEvent {
        kind: INPUT_KIND_KEY_DOWN,
        flags: 0,
        code: u32::from(b'a'),
        x: 0,
        y: 0,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    };
    let _ = outcome(&mut ctx, &ev);
    let found = || Found { usb: true, ..Found::default() };
    assert!(!ctx.keyless.tick(QUIET_MS + 1, found));
    ctx.spots.clear();
    draw(&ctx);
    assert!(key_spot(&ctx, u32::from(b'q')).is_none(), "the keyboard works");
    let _ = click(&mut ctx, &Spot { x: 0, y: 0, w: 2, h: 2, press: Press::Row(0) });
    assert!(ctx.keyless.tick(QUIET_MS * 2 + 2, found), "quiet since the key, and a click");
    ctx.spots.clear();
    draw(&ctx);
    type_by_pointer(&mut ctx, b"b");
    assert_eq!(ctx.name.typed(), b"ab");
}

#[test]
fn a_name_and_a_host_name_are_typed_by_the_pointer() {
    for size in SIZES {
        let mut px = Vec::new();
        let mut ctx = offered(NAME, size, &mut px);
        type_by_pointer(&mut ctx, b"ada_7");
        assert_eq!(ctx.name.typed(), b"ada_7", "{size:?}");
        let enter = key_spot(&ctx, 0x0D).expect("Enter");
        assert!(matches!(click(&mut ctx, &enter), Some(Outcome::Advance)));
        let mut ctx = offered(HOST, size, &mut px);
        type_by_pointer(&mut ctx, b"box-1");
        assert_eq!(ctx.host.typed(), b"box-1", "{size:?}");
    }
}

#[test]
fn a_passphrase_of_every_printable_kind_is_typed_by_the_pointer_twice() {
    let pass = b"Tr0ub4dor & 3: {x}|~`?";
    for size in SIZES {
        let mut px = Vec::new();
        let mut ctx = offered(LOCK, size, &mut px);
        type_by_pointer(&mut ctx, pass);
        let enter = key_spot(&ctx, 0x0D).expect("Enter");
        let _ = click(&mut ctx, &enter);
        draw(&ctx);
        assert_eq!(ctx.lock.stage, Stage::Again, "{size:?}");
        type_by_pointer(&mut ctx, pass);
        let enter = key_spot(&ctx, 0x0D).expect("Enter");
        let _ = click(&mut ctx, &enter);
        assert_eq!(ctx.lock.stage, Stage::Chosen, "{size:?}: the same passphrase twice");
    }
}

#[test]
fn every_key_on_screen_lies_in_its_box_and_none_overlaps_another() {
    for shift in [false, true] {
        let keys = caps(100, 200, 1300, 500, shift);
        let printable = keys.iter().filter(|c| (0x21..0x7f).contains(&c.code)).count();
        assert_eq!(printable, 47, "half of the 94 printable keys a row set");
        for (i, a) in keys.iter().enumerate() {
            assert!(a.x >= 100 && a.x + a.w <= 1400 && a.y >= 200 && a.y + a.h <= 700);
            for b in &keys[i + 1..] {
                let apart =
                    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                assert!(apart, "{:?} over {:?}", a.label, b.label);
            }
        }
    }
    let mut all: Vec<u32> =
        [false, true].iter().flat_map(|&s| caps(0, 0, 1300, 500, s)).map(|c| c.code).collect();
    all.sort();
    all.dedup();
    assert!(
        (0x21..0x7f).all(|c| all.contains(&c)),
        "every printable ASCII key, once shifted or not"
    );
}

#[test]
fn screen_one_names_an_i2c_keyboard_driven_or_found_and_unread() {
    use setup_screen_proofs::keyless::found::I2cKeyboard;
    let none = Found { built_in: true, usb: true, ..Found::default() }.lines();
    assert_eq!(none.len(), 2, "no I2C line when the I2C driver holds no keyboard");
    let driven = Found { i2c: I2cKeyboard::Driven, ..Found::default() }.lines();
    assert_eq!(driven[2], &b"I2C keyboard: it is driven, but no key came from it."[..]);
    let unread = Found { i2c: I2cKeyboard::Unread, ..Found::default() }.lines();
    assert!(unread[2].starts_with(b"I2C keyboard: one was found, but its keys"));
}

#[test]
fn the_i2c_drivers_answer_is_read_for_its_keyboard_alone() {
    use setup_screen_proofs::keyless::found::{keyboard_of, I2cKeyboard};
    let reply = |bits: u8, status: i32| {
        let mut r = vec![0u8; 24 + 56];
        r[0..4].copy_from_slice(&0x4E48_4944u32.to_le_bytes());
        r[20..24].copy_from_slice(&status.to_le_bytes());
        r[26] = bits;
        r
    };
    assert_eq!(keyboard_of(&reply(1, 0)), I2cKeyboard::Driven);
    assert_eq!(keyboard_of(&reply(2, 0)), I2cKeyboard::Unread);
    assert_eq!(keyboard_of(&reply(0, 0)), I2cKeyboard::None);
    assert_eq!(keyboard_of(&reply(2, -22)), I2cKeyboard::None, "a refusal names nothing");
    let mut wrong = reply(2, 0);
    wrong[0] ^= 1;
    assert_eq!(keyboard_of(&wrong), I2cKeyboard::None, "another wire names nothing");
    assert_eq!(keyboard_of(&reply(2, 0)[..26]), I2cKeyboard::None, "cut short");
    assert_eq!(keyboard_of(&[]), I2cKeyboard::None);
}

#[test]
fn of_the_two_i2c_drivers_the_answer_that_names_a_keyboard_wins() {
    use setup_screen_proofs::keyless::found::{strongest, I2cKeyboard as K};
    for (a, b, want) in [
        (K::None, K::None, K::None),
        (K::None, K::Driven, K::Driven),
        (K::Driven, K::None, K::Driven),
        (K::Unread, K::Driven, K::Driven),
        (K::Driven, K::Unread, K::Driven),
        (K::None, K::Unread, K::Unread),
        (K::Unread, K::None, K::Unread),
    ] {
        assert_eq!(strongest(a, b), want, "{a:?} and {b:?}");
    }
}

/// The health answer an I2C driver gives setup: the magic, an OK status,
/// then the found flag and the keyboard byte, every other byte zero.
fn told_setup(found: u8, keyboard: u8) -> Vec<u8> {
    let mut r = vec![0u8; 24 + 56];
    r[0..4].copy_from_slice(b"DIHN");
    r[24] = found;
    r[26] = keyboard;
    r
}

fn hid0_driven_hid1_unread(name: &str, _: &[u8]) -> Option<Vec<u8>> {
    match name {
        "driver.i2c_hid0" => Some(told_setup(1, 1)),
        "driver.i2c_hid1" => Some(told_setup(0, 2)),
        _ => None,
    }
}

fn hid1_driven(name: &str, _: &[u8]) -> Option<Vec<u8>> {
    (name == "driver.i2c_hid1").then(|| told_setup(1, 1))
}

fn hid1_unread(name: &str, _: &[u8]) -> Option<Vec<u8>> {
    (name == "driver.i2c_hid1").then(|| told_setup(0, 2))
}

fn both_without(name: &str, _: &[u8]) -> Option<Vec<u8>> {
    name.starts_with("driver.i2c_hid").then(|| told_setup(1, 0))
}

/// What setup's screen 1 says of I2C keyboards with the drivers `up` running
/// and answering as `answer` does.
fn i2c_line(up: &[&'static str], answer: nonos_libc::scene::Answer) -> Option<Vec<u8>> {
    use nonos_libc::scene::{set, Scene};
    let procs = up.iter().enumerate().map(|(i, n)| (40 + i as u32, *n, 0, None)).collect();
    set(Scene { procs, answer, ..Scene::default() });
    let found = setup_screen_proofs::keyless::found::look();
    set(Scene::default());
    found.lines().get(2).map(|l| l.to_vec())
}

#[test]
fn setup_reads_both_i2c_drivers_and_one_not_up_is_no_answer() {
    const DRIVEN: &[u8] = b"I2C keyboard: it is driven, but no key came from it.";
    const H0: &str = "driver.i2c_hid0";
    const H1: &str = "driver.i2c_hid1";
    let unread =
        |l: Option<Vec<u8>>| l.is_some_and(|l| l.starts_with(b"I2C keyboard: one was found"));
    assert_eq!(i2c_line(&[H0, H1], hid0_driven_hid1_unread).as_deref(), Some(DRIVEN));
    assert_eq!(i2c_line(&[H1], hid1_driven).as_deref(), Some(DRIVEN), "the second alone");
    assert_eq!(i2c_line(&[H0, H1], hid1_driven).as_deref(), Some(DRIVEN), "the first silent");
    assert!(unread(i2c_line(&[H1], hid1_unread)), "the second's unread keyboard");
    assert!(unread(i2c_line(&[H0, H1], hid1_unread)), "beside a silent first");
    assert_eq!(i2c_line(&[H0, H1], both_without), None, "a touchpad and no keyboard");
    assert_eq!(i2c_line(&["driver.ps2_kbd0"], hid0_driven_hid1_unread), None, "neither is up");
    assert_eq!(i2c_line(&[H0], hid1_driven), None, "the first up and silent");
}

#[test]
fn install_is_not_offered_until_a_keyboard_has_sent_a_key() {
    use setup_screen_proofs::render::screens::mode::{keeps, keyboard_works, on_key, INSTALL};
    use setup_screen_proofs::server::order::MODE;
    let mut px = Vec::new();
    let mut ctx = offered(MODE, (1920, 1080), &mut px);
    assert!(!keyboard_works(&ctx));
    ctx.mode_sel = INSTALL;
    let _ = on_key(&mut ctx, 0x0D);
    assert_ne!(ctx.mode_confirmed, INSTALL, "Install is shut with no keyboard");
    // Chosen at boot, an Install with no keyboard falls back to Amnesic.
    ctx.mode_confirmed = INSTALL;
    assert!(!keeps(&ctx), "no installer opens for the pointer alone");
    ctx.keyless.key();
    assert!(keyboard_works(&ctx) && keeps(&ctx), "a key came: Install is offered");
    ctx.mode_confirmed = 0;
    ctx.mode_sel = INSTALL;
    let _ = on_key(&mut ctx, 0x0D);
    assert_eq!(ctx.mode_confirmed, INSTALL);
}

#[test]
fn the_mode_screen_says_why_install_is_shut_in_one_line() {
    let mode = include_str!("../../../capsule_setup_wizard/src/render/screens/mode.rs");
    let help = "The installer is worked with keys alone, and no keyboard here has sent a key.";
    assert!(mode.contains(help) && !help.contains('\n'));
    assert!(mode.contains("} else if !keyboard_works(ctx) {\n        MODES_NO_KEYS"));
}

#[test]
fn the_passphrase_field_drops_the_chords_the_lock_drops() {
    use setup_screen_proofs::server::order::LOCK as STEP;
    let mut px = vec![0u32; 1920 * 1080];
    let mut ctx = crate::state::context(px.as_mut_ptr() as u64, 1920, 1080, STEP);
    let key = |code: u8, flags: u16| InputEvent {
        kind: INPUT_KIND_KEY_DOWN,
        flags,
        code: u32::from(code),
        x: 0,
        y: 0,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    };
    let (shift, ctrl, alt, meta, altgr) = (1, 1 << 1, 1 << 2, 1 << 3, 1 << 6);
    for flags in [ctrl, alt, meta, alt | shift] {
        let _ = outcome(&mut ctx, &key(b'q', flags));
        assert!(ctx.lock.new.is_empty(), "{flags:#x}: a chord is no character");
    }
    for (code, flags) in [(b'Q', shift), (b'@', altgr), (b'q', 0)] {
        let _ = outcome(&mut ctx, &key(code, flags));
    }
    assert_eq!(ctx.lock.new.bytes(), b"Q@q", "Shift and AltGr type");
    let press = include_str!("../../../capsule_setup_wizard/src/server/press.rs");
    assert!(press.contains("if ctx.step == LOCK && nonos_lock::rules::chord(ev.flags) {"));
}
