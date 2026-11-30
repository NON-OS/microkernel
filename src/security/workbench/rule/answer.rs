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

//! The person's answer to a consent code, typed while the kernel holds the
//! keyboard, and the rules around it.
//!
//! While a code is shown every key press is the kernel's, so nothing typed
//! then reaches a capsule. A release is the kernel's when its press was: the
//! code a release carries is the key's, so letting a digit's release through
//! would hand the answer to whoever reads the input ring. A release whose
//! press went to a capsule before the code appeared still goes to it, so no
//! key is left held there. Codes are what the keyboard drivers post: ASCII
//! for digits (the keypad's included), Enter, Escape and Backspace.
//!
//! Only a trusted poster types the answer: a keyboard driver the kernel
//! spawned. Any other poster's key events are dropped while a code is shown,
//! neither counted nor delivered, so an injected Enter or Escape can neither
//! submit nor decline, and nothing an untrusted poster sends then reaches an
//! application either.

/// How many digits a code has.
pub const DIGITS: u8 = 6;
/// The codes are `0..MODULUS`.
pub const MODULUS: u32 = 1_000_000;

/// `abi/wire.toml [input.event_v1]` kinds.
pub const KIND_KEY_DOWN: u16 = 0;
pub const KIND_KEY_UP: u16 = 1;

pub const BACKSPACE: u32 = 0x08;
pub const ENTER: u32 = 0x0D;
pub const ESCAPE: u32 = 0x1B;

/// The first wait after a wrong answer, and the most any wait reaches.
pub const FIRST_WAIT_MS: u64 = 1_000;
pub const LONGEST_WAIT_MS: u64 = 300_000;

/// How long an approval stands before the asker applies it.
pub const APPROVAL_STANDS_MS: u64 = 10_000;

/// Where a key event goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Route {
    /// On to the input ring, as if nothing were asked.
    Pass,
    /// Kept by the kernel and forgotten.
    Drop,
    /// Kept by the kernel as a press into the answer.
    Answer,
}

/// The digits typed so far, as a number, and how many.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry {
    pub value: u32,
    pub len: u8,
}

pub const EMPTY: Entry = Entry { value: 0, len: 0 };

/// What one key press does to the answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// Still typing; the answer as it now stands.
    Typing(Entry),
    /// Enter: the answer is given, whatever its length.
    Submit(Entry),
    /// Escape: the person declined.
    Cancel,
}

/// The code from a draw of the kernel's RNG. The bias of the remainder is
/// below one part in four thousand: a guess still wins about once in a
/// million.
pub fn code_of(draw: u32) -> u32 {
    draw % MODULUS
}

/// The bit a key keeps in the held mask: 0 to 9 for its digit, 10 to 12
/// for Backspace, Enter and Escape, or `None` for a key the answer ignores.
pub fn answer_bit(code: u32) -> Option<u32> {
    match code {
        0x30..=0x39 => Some(code - 0x30),
        BACKSPACE => Some(10),
        ENTER => Some(11),
        ESCAPE => Some(12),
        _ => None,
    }
}

/// Whether the kernel takes this key event, and the held mask after it.
/// `asking` is whether a code is shown. Every press is taken while asking,
/// and an answer key's press marks it held. Asking or not, a marked key's
/// repeated presses are taken, and its release is taken and clears the
/// mark, so the last digit typed stays the kernel's after the code is gone.
/// Any other event is never taken.
pub fn take(kind: u16, code: u32, asking: bool, held: u16) -> (bool, u16) {
    if kind == KIND_KEY_DOWN {
        return match answer_bit(code) {
            Some(b) => {
                let mark = 1u16 << b;
                if asking {
                    (true, held | mark)
                } else {
                    // A key still held from the answer repeats into the
                    // kernel, not into whatever has the focus next.
                    (held & mark != 0, held)
                }
            }
            None => (asking, held),
        };
    }
    if kind == KIND_KEY_UP {
        return match answer_bit(code) {
            Some(b) => {
                let mark = 1u16 << b;
                if held & mark != 0 {
                    (true, held & !mark)
                } else {
                    (false, held)
                }
            }
            None => (false, held),
        };
    }
    (false, held)
}

/// The answer after the key press `code`. A digit past the sixth is
/// ignored; Backspace on nothing does nothing.
pub fn edit(e: Entry, code: u32) -> Step {
    match code {
        0x30..=0x39 => {
            if e.len < DIGITS {
                Step::Typing(Entry { value: e.value * 10 + (code - 0x30), len: e.len + 1 })
            } else {
                Step::Typing(e)
            }
        }
        BACKSPACE => {
            if e.len > 0 {
                Step::Typing(Entry { value: e.value / 10, len: e.len - 1 })
            } else {
                Step::Typing(e)
            }
        }
        ENTER => Step::Submit(e),
        ESCAPE => Step::Cancel,
        _ => Step::Typing(e),
    }
}

/// Whether the answer given is the code shown: all six digits, and the
/// same number. The number is compared whole, in one exclusive or, so the
/// time taken says nothing about how many digits were right; the length it
/// may say, the strip shows that anyway.
pub fn agrees(e: Entry, code: u32) -> bool {
    let diff = e.value ^ code;
    e.len == DIGITS && diff == 0
}

/// How long the next ask must wait after `misses` wrong answers in a row:
/// nothing after none, then one second, doubling to five minutes.
pub fn wait_ms(misses: u32) -> u64 {
    if misses == 0 {
        return 0;
    }
    if misses > 9 {
        return LONGEST_WAIT_MS;
    }
    let w = FIRST_WAIT_MS << (misses - 1);
    if w > LONGEST_WAIT_MS {
        LONGEST_WAIT_MS
    } else {
        w
    }
}

/// Where the key event `kind`, `code` goes, posted by a trusted keyboard
/// driver or not, and the held mask after it. A trusted poster's event is
/// taken by [`take`], and a taken press while asking is an answer; any other
/// poster's key event is dropped while asking and passed otherwise, and
/// never touches the mask. Events that are not keys always pass.
pub fn route(trusted: bool, kind: u16, code: u32, asking: bool, held: u16) -> (Route, u16) {
    if kind != KIND_KEY_DOWN && kind != KIND_KEY_UP {
        return (Route::Pass, held);
    }
    if !trusted {
        if asking {
            return (Route::Drop, held);
        }
        return (Route::Pass, held);
    }
    let (took, after) = take(kind, code, asking, held);
    if !took {
        return (Route::Pass, after);
    }
    if asking && kind == KIND_KEY_DOWN {
        (Route::Answer, after)
    } else {
        (Route::Drop, after)
    }
}

/// Whether something that stands until `ends` has run out at `now`.
pub fn lapsed(now: u64, ends: u64) -> bool {
    now >= ends
}
