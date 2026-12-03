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

//! The answer to a consent code: which key events the kernel keeps, how the
//! answer is typed, and when it agrees.

use super::rule::answer::{
    agrees, answer_bit, code_of, edit, lapsed, route, take, wait_ms, Entry, Route, Step, BACKSPACE,
    DIGITS, EMPTY, ENTER, ESCAPE, KIND_KEY_DOWN, KIND_KEY_UP, LONGEST_WAIT_MS, MODULUS,
};

const POINTER_REL: u16 = 2;
const BUTTON_DOWN: u16 = 5;

/// Type `keys` from nothing, stopping at the first submit or cancel.
fn typed(keys: &[u32]) -> Step {
    let mut e = EMPTY;
    for &k in keys {
        match edit(e, k) {
            Step::Typing(n) => e = n,
            done => return done,
        }
    }
    Step::Typing(e)
}

fn digits(s: &str) -> Vec<u32> {
    s.bytes().map(u32::from).collect()
}

#[test]
fn six_digits_and_enter_give_the_number_typed() {
    let mut keys = digits("042917");
    keys.push(ENTER);
    assert_eq!(typed(&keys), Step::Submit(Entry { value: 42_917, len: 6 }));
}

#[test]
fn backspace_takes_back_the_last_digit_and_nothing_before_the_first() {
    let mut keys = vec![BACKSPACE];
    keys.extend(digits("123"));
    keys.push(BACKSPACE);
    keys.extend(digits("9"));
    assert_eq!(typed(&keys), Step::Typing(Entry { value: 129, len: 3 }));
}

#[test]
fn a_seventh_digit_is_ignored() {
    assert_eq!(typed(&digits("1234567")), Step::Typing(Entry { value: 123_456, len: 6 }));
}

#[test]
fn escape_declines_whatever_was_typed() {
    let mut keys = digits("12345");
    keys.push(ESCAPE);
    assert_eq!(typed(&keys), Step::Cancel);
}

#[test]
fn other_keys_leave_the_answer_alone() {
    let mut keys = digits("12");
    keys.extend([u32::from(b'a'), 0x09, 0xE100, 0x20]);
    assert_eq!(typed(&keys), Step::Typing(Entry { value: 12, len: 2 }));
}

#[test]
fn only_all_six_digits_of_the_code_agree() {
    let code = 7;
    assert!(agrees(Entry { value: 7, len: DIGITS }, code));
    // "7" typed alone is the same number, but not the six digits shown.
    assert!(!agrees(Entry { value: 7, len: 1 }, code));
    assert!(!agrees(Entry { value: 8, len: DIGITS }, code));
    assert!(!agrees(EMPTY, 0));
    assert!(agrees(Entry { value: 0, len: DIGITS }, 0));
}

#[test]
fn every_code_is_six_digits_or_fewer() {
    for draw in [0, 1, MODULUS - 1, MODULUS, u32::MAX, 0xDEAD_BEEF] {
        assert!(code_of(draw) < MODULUS);
    }
    // Leading zeros are typed: 000042 is six key presses.
    let mut keys = digits("000042");
    keys.push(ENTER);
    match typed(&keys) {
        Step::Submit(e) => assert!(agrees(e, code_of(42))),
        other => panic!("{other:?}"),
    }
}

#[test]
fn only_digits_and_the_three_control_keys_have_a_bit() {
    for c in 0u32..0x200 {
        let want = match c {
            0x30..=0x39 => Some(c - 0x30),
            0x08 => Some(10),
            0x0D => Some(11),
            0x1B => Some(12),
            _ => None,
        };
        assert_eq!(answer_bit(c), want, "code {c:#x}");
    }
    assert_eq!(answer_bit(0xE100), None);
}

#[test]
fn while_asking_every_press_is_taken() {
    for c in [u32::from(b'5'), u32::from(b'a'), ENTER, 0xE100] {
        assert!(take(KIND_KEY_DOWN, c, true, 0).0, "code {c:#x}");
    }
}

#[test]
fn pointer_events_are_never_taken() {
    for kind in [POINTER_REL, BUTTON_DOWN, 3, 4, 6, 7, 8, 9, 10] {
        assert_eq!(take(kind, u32::from(b'5'), true, 0x1FFF), (false, 0x1FFF));
    }
}

#[test]
fn a_digit_typed_into_the_answer_is_the_kernels_until_it_is_let_go() {
    let five = u32::from(b'5');
    let (took, held) = take(KIND_KEY_DOWN, five, true, 0);
    assert!(took);
    // The code is gone before the key is: its repeats and its release
    // still never reach a capsule.
    let (took, held) = take(KIND_KEY_DOWN, five, false, held);
    assert!(took);
    let (took, held) = take(KIND_KEY_UP, five, false, held);
    assert!(took);
    assert_eq!(held, 0);
    // Once let go, the key is anyone's again.
    assert_eq!(take(KIND_KEY_DOWN, five, false, held), (false, 0));
}

#[test]
fn a_key_pressed_before_the_code_is_released_where_it_was_pressed() {
    let five = u32::from(b'5');
    // Pressed with nothing asked: a capsule's.
    let (took, held) = take(KIND_KEY_DOWN, five, false, 0);
    assert!(!took);
    // Released while asking: still the capsule's, so no key stays held there.
    assert_eq!(take(KIND_KEY_UP, five, true, held), (false, 0));
}

#[test]
fn nothing_is_taken_when_nothing_is_asked_or_held() {
    for kind in [KIND_KEY_DOWN, KIND_KEY_UP] {
        for c in 0u32..0x200 {
            assert_eq!(take(kind, c, false, 0), (false, 0), "kind {kind} code {c:#x}");
        }
    }
}

#[test]
fn a_digits_release_is_taken_exactly_when_its_press_was() {
    // Every mask, every key: a release is taken iff its bit is set, and
    // taking it clears only that bit.
    for held in 0u16..(1 << 13) {
        for c in 0u32..0x80 {
            let (took, after) = take(KIND_KEY_UP, c, false, held);
            match answer_bit(c) {
                Some(b) => {
                    let mark = 1u16 << b;
                    assert_eq!(took, held & mark != 0);
                    assert_eq!(after, held & !mark);
                }
                None => assert_eq!((took, after), (false, held)),
            }
        }
    }
}

#[test]
fn the_wait_doubles_from_a_second_to_five_minutes() {
    assert_eq!(wait_ms(0), 0);
    assert_eq!(wait_ms(1), 1_000);
    assert_eq!(wait_ms(2), 2_000);
    assert_eq!(wait_ms(9), 256_000);
    assert_eq!(wait_ms(10), LONGEST_WAIT_MS);
    assert_eq!(wait_ms(u32::MAX), LONGEST_WAIT_MS);
    for m in 1..64 {
        assert!(wait_ms(m) >= wait_ms(m - 1));
    }
}

#[test]
fn an_untrusted_poster_never_answers_and_is_dropped_while_asking() {
    for kind in [KIND_KEY_DOWN, KIND_KEY_UP] {
        for c in 0u32..0x80 {
            for held in [0u16, 0x1FFF, 0x0800] {
                assert_eq!(route(false, kind, c, true, held), (Route::Drop, held));
                assert_eq!(route(false, kind, c, false, held), (Route::Pass, held));
            }
        }
    }
}

#[test]
fn only_a_trusted_press_while_asking_is_an_answer() {
    for trusted in [false, true] {
        for kind in 0u16..12 {
            for asking in [false, true] {
                for c in [u32::from(b'7'), ENTER, ESCAPE, u32::from(b'q')] {
                    let (r, _) = route(trusted, kind, c, asking, 0);
                    if r == Route::Answer {
                        assert!(trusted && asking && kind == KIND_KEY_DOWN);
                    }
                }
            }
        }
    }
}

#[test]
fn approvals_and_asks_lapse_when_their_time_is_reached() {
    assert!(!lapsed(9_999, 10_000));
    assert!(lapsed(10_000, 10_000));
    assert!(lapsed(u64::MAX, 0));
}

/// One poster's key, as post_stamped hands it to the kernel.
struct Key {
    trusted: bool,
    kind: u16,
    code: u32,
}

fn press(trusted: bool, c: u8) -> [Key; 2] {
    [
        Key { trusted, kind: KIND_KEY_DOWN, code: u32::from(c) },
        Key { trusted, kind: KIND_KEY_UP, code: u32::from(c) },
    ]
}

/// What the kernel's diversion makes of `keys` while the code `code` is
/// shown: the verdict, if one came, and every event let through to the ring.
fn challenge(code: u32, keys: &[Key]) -> (Option<bool>, Vec<(bool, u16, u32)>) {
    let mut asking = true;
    let mut held = 0u16;
    let mut entry = EMPTY;
    let mut verdict = None;
    let mut ring = Vec::new();
    for k in keys {
        let (r, h) = route(k.trusted, k.kind, k.code, asking, held);
        held = h;
        match r {
            Route::Pass => ring.push((k.trusted, k.kind, k.code)),
            Route::Drop => {}
            Route::Answer => match edit(entry, k.code) {
                Step::Typing(e) => entry = e,
                Step::Submit(e) => {
                    verdict = Some(agrees(e, code));
                    asking = false;
                }
                Step::Cancel => {
                    verdict = Some(false);
                    asking = false;
                }
            },
        }
    }
    (verdict, ring)
}

#[test]
fn a_whole_challenge_with_trusted_and_untrusted_posters_mixed() {
    let code = 314_159;
    let mut keys = Vec::new();
    // An injector tries to submit, decline and type before the person does.
    keys.extend(press(false, b'9'));
    keys.extend(press(false, 0x0D));
    keys.extend(press(false, 0x1B));
    for &d in b"314" {
        keys.extend(press(true, d));
    }
    // Interleaved untrusted digits are neither counted nor delivered.
    keys.extend(press(false, b'0'));
    for &d in b"159" {
        keys.extend(press(true, d));
    }
    keys.extend(press(false, 0x0D));
    keys.extend(press(true, 0x0D));
    // After the answer: a trusted key passes again, and so does an untrusted one.
    keys.extend(press(true, b'a'));
    keys.extend(press(false, b'b'));
    let (verdict, ring) = challenge(code, &keys);
    assert_eq!(verdict, Some(true));
    let codes: Vec<u32> = ring.iter().map(|&(_, _, c)| c).collect();
    assert_eq!(codes, vec![u32::from(b'a'), u32::from(b'a'), u32::from(b'b'), u32::from(b'b')]);
}

#[test]
fn an_untrusted_enter_or_escape_decides_nothing() {
    let code = 271_828;
    let mut keys = Vec::new();
    for &d in b"271828" {
        keys.extend(press(true, d));
    }
    keys.extend(press(false, 0x1B));
    keys.extend(press(false, 0x0D));
    let (verdict, ring) = challenge(code, &keys);
    assert_eq!(verdict, None, "an untrusted key decided the challenge");
    assert!(ring.is_empty(), "something reached the ring while asking");
}

#[test]
fn a_wrong_answer_declines_and_no_digit_reaches_the_ring() {
    let mut keys = Vec::new();
    for &d in b"123456" {
        keys.extend(press(true, d));
    }
    keys.extend(press(true, 0x0D));
    let (verdict, ring) = challenge(654_321, &keys);
    assert_eq!(verdict, Some(false));
    assert!(ring.is_empty(), "{ring:?}");
}
