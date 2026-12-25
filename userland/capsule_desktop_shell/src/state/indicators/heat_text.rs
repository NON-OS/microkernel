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

//! The machine's heat in words, from the word the ACPI service keeps in the
//! kernel (MkBatteryStatus's state form; capsule_acpi power/heat.rs): bit
//! 15 once any thermal zone is at or past the mark firmware set for slowing
//! it (_PSV), its hot mark (_HOT) or its critical one (_CRT), and the
//! hottest such zone's degrees Celsius in bits 32-39, 0 when none was read.
//! "Running hot", with the degrees when given. NONOS does not slow the
//! processor for heat, so nothing here says it does. Pure, and no number
//! the word does not hold or no machine runs at. Held in desktop_proofs.

/// What the bar says: nothing while every zone is under its marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heat {
    Cool,
    /// A zone is at or past a mark: its temperature in whole degrees
    /// Celsius, when firmware gave one.
    Hot(Option<u16>),
}

const HOT_BIT: i64 = 1 << 15;
const DEGREES_SHIFT: u32 = 32;
/// The most a temperature said is believed: past it, no number is shown.
pub const HOTTEST_C: u16 = 150;

/// The words for each, "Running hot, 150 °C" the longest, and the word
/// a bar with no room for them says.
pub const HOT: &[u8] = b"Running hot";
pub const SHORT: &[u8] = b"Hot";
pub const LABEL_MAX: usize = 20;

/// The notice when the machine turns hot: what is true and what helps.
/// NONOS does not slow the processor for heat, so it says nothing of that.
pub const NOTICE: &[u8] = b"Running hot. Close heavy programs or let it cool";

/// Whether the reading `hot` that follows `before` puts the notice up: a
/// machine that turns hot, or is hot at its first reading; once, not on
/// every tick it stays hot.
pub fn says_hot(before: Option<bool>, hot: bool) -> bool {
    hot && before != Some(true)
}

impl Heat {
    /// Decode the state form's answer: an errno, or no report, is cool.
    pub fn from_state(rc: i64) -> Self {
        if rc < 0 || rc & HOT_BIT == 0 {
            return Self::Cool;
        }
        let c = ((rc >> DEGREES_SHIFT) & 0xFF) as u16;
        Self::Hot((1..=HOTTEST_C).contains(&c).then_some(c))
    }
}

/// The label for `h`: empty while cool.
pub fn label(h: Heat, buf: &mut [u8; LABEL_MAX]) -> usize {
    let Heat::Hot(c) = h else { return 0 };
    buf[..HOT.len()].copy_from_slice(HOT);
    let mut n = HOT.len();
    if let Some(c) = c {
        buf[n..n + 2].copy_from_slice(b", ");
        n += 2;
        let digits = [c / 100, c / 10 % 10, c % 10];
        let skip = if c >= 100 {
            0
        } else if c >= 10 {
            1
        } else {
            2
        };
        for d in &digits[skip..] {
            buf[n] = b'0' + *d as u8;
            n += 1;
        }
        let unit = " °C".as_bytes();
        buf[n..n + unit.len()].copy_from_slice(unit);
        n += unit.len();
    }
    n
}

/// The longest of the label, the label without its degrees, and "Hot" that
/// `fits`: the warning gives up words before it gives up the bar. Empty
/// while cool, or when not even "Hot" fits.
pub fn fitted(h: Heat, fits: impl Fn(&[u8]) -> bool, buf: &mut [u8; LABEL_MAX]) -> usize {
    let Heat::Hot(c) = h else { return 0 };
    let n = label(h, buf);
    if fits(&buf[..n]) {
        return n;
    }
    for words in [if c.is_some() { HOT } else { &[][..] }, SHORT] {
        if !words.is_empty() && fits(words) {
            buf[..words.len()].copy_from_slice(words);
            return words.len();
        }
    }
    0
}
