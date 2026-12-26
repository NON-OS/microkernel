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

//! A small deterministic mutator for feeding parsers untrusted octets on
//! the host. From each corpus input it makes every truncation, then
//! variants cut short, grown past their end, with an octet set to 0, to
//! 0xff or to the octets left after it (a length field claiming exactly
//! the rest, one less or one more), with a span repeated or dropped, and
//! with a span copied over another. The stream is seeded, so every run
//! meets the same inputs and a failure names the one that broke.
//! Mounted by path in wifi_panel_proofs and bt_usb_proofs.

/// The most octets a variant grows to.
pub const MAX_LEN: usize = 4096;

pub struct Mutator(u64);

impl Mutator {
    pub fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    fn next(&mut self) -> u64 {
        // xorshift64*.
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next() % n as u64) as usize
        }
    }

    /// One to four mutations of `seed`, each of the kinds above.
    pub fn variant(&mut self, seed: &[u8]) -> Vec<u8> {
        let mut v = seed.to_vec();
        for _ in 0..1 + self.below(4) {
            let len = v.len();
            match self.below(7) {
                0 => v.truncate(self.below(len + 1)),
                1 => {
                    let n = 1 + self.below(64);
                    (0..n).for_each(|_| v.push(self.next() as u8));
                }
                2 if len > 0 => {
                    let at = self.below(len);
                    v[at] = [0x00, 0xff, self.next() as u8][self.below(3)];
                }
                3 if len > 0 => {
                    let at = self.below(len);
                    let rest = (len - at - 1) as i64 + self.below(3) as i64 - 1;
                    v[at] = rest.clamp(0, 255) as u8;
                }
                4 if len > 0 => {
                    let a = self.below(len);
                    let b = (a + 1 + self.below(8)).min(len);
                    let span = v[a..b].to_vec();
                    for _ in 0..1 + self.below(40) {
                        v.splice(b..b, span.iter().copied());
                    }
                }
                5 if len > 0 => {
                    let a = self.below(len);
                    let b = (a + 1 + self.below(16)).min(len);
                    v.drain(a..b);
                }
                6 if len > 1 => {
                    let (a, b) = (self.below(len), self.below(len));
                    let n = (1 + self.below(16)).min(len - a).min(len - b);
                    let span = v[a..a + n].to_vec();
                    v[b..b + n].copy_from_slice(&span);
                }
                _ => {}
            }
            v.truncate(MAX_LEN);
        }
        v
    }
}

/// The octets of a corpus file: pairs of hex digits, with whitespace
/// between them ignored and a `#` starting a comment to the line's end.
pub fn unhex(text: &str) -> Vec<u8> {
    let digits: Vec<u8> = text
        .lines()
        .map(|l| l.split('#').next().unwrap_or(""))
        .flat_map(|l| l.bytes().filter(|b| b.is_ascii_hexdigit()))
        .collect();
    assert!(digits.len().is_multiple_of(2), "an odd number of hex digits");
    let val = |d: u8| (d as char).to_digit(16).unwrap() as u8;
    digits.chunks(2).map(|p| val(p[0]) << 4 | val(p[1])).collect()
}

/// Every input a parser is fed from `corpus`: each seed, each of its
/// truncations, and `per_seed` variants of it.
pub fn inputs(corpus: &[&str], seed: u64, per_seed: usize) -> Vec<Vec<u8>> {
    let mut m = Mutator::new(seed);
    let mut out = Vec::new();
    for text in corpus {
        let s = unhex(text);
        out.extend((0..=s.len()).map(|n| s[..n].to_vec()));
        out.extend((0..per_seed).map(|_| m.variant(&s)));
    }
    out
}

/// The input's octets as hex, to name a failing one.
pub fn hex(v: &[u8]) -> String {
    v.iter().map(|b| format!("{b:02x}")).collect()
}

/// Runs `check` on every input, catching a panic, and fails naming the
/// first inputs that panicked or broke a rule.
pub fn each(inputs: &[Vec<u8>], check: impl Fn(&[u8]) + std::panic::RefUnwindSafe) {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let bad: Vec<String> = inputs
        .iter()
        .filter(|v| std::panic::catch_unwind(|| check(v)).is_err())
        .take(4)
        .map(|v| hex(v))
        .collect();
    std::panic::set_hook(hook);
    assert!(bad.is_empty(), "{} inputs failed, the first:\n{}", bad.len(), bad.join("\n"));
}
