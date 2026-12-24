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

//! A stdout or stderr write the kernel heap could not hold, said in plain
//! words without the heap: the first refusal and each power of ten after,
//! with the count so far, so a long run of them adds a line only when the
//! count grows tenfold. Pure, so a host proof runs it as the kernel does.

/// The most bytes the words take.
pub(super) const WORDS_MAX: usize = 160;

const HEAD: &[u8] = b"stdout: ";
const TAIL: &[u8] = b" program writes refused so far: the kernel heap could not hold them, and each writer was told ENOMEM to write again";

/// Whether the `n`th refusal is said: the first, and each power of ten.
pub(super) const fn said_at(n: u64) -> bool {
    if n == 0 {
        return false;
    }
    let mut m = n;
    while m % 10 == 0 {
        m /= 10;
    }
    m == 1
}

/// The words for `n` refusals so far, in `out`; how many bytes they take.
pub(super) fn words(n: u64, out: &mut [u8; WORDS_MAX]) -> usize {
    let mut digits = [0u8; 20];
    let mut d = 0;
    let mut v = n;
    loop {
        digits[d] = b'0' + (v % 10) as u8;
        d += 1;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    let mut len = 0;
    for &b in HEAD.iter().chain(digits[..d].iter().rev()).chain(TAIL) {
        if len < WORDS_MAX {
            out[len] = b;
            len += 1;
        }
    }
    len
}
