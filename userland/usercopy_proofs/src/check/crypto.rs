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

//! Any bytes as a window of user pages, a capsule's answer, and the crypto
//! calls of src/syscall/dispatch/crypto as they ship, with words drawn near
//! the window, at the top of user space, in the kernel half, wrapping, null,
//! misaligned, and of lengths past every bound: each answer is the one an
//! independent reading of the call's checks, the policy, the page states
//! and the capsule's answer gives, a call that answers writes exactly the
//! capsule's bytes where it says, and a refused one writes no byte.

use super::{
    at, expected, lay, snapshot, start, state_at, Draw, Laid, Page, PAGE, USER_END, WINDOW,
};
use crate::services::lifecycle::transport::{answer, refuse};
use crate::syscall::dispatch::crypto::{aead, primitives};
use crate::syscall::dispatch::grant;

const MAX_PT: usize = 1024 * 1024;
const TAG: usize = 16;
const MAX_AAD: usize = 256;

/// The bytes a reader of the calls takes at `ptr`: null is EINVAL, a range
/// the policy or the pages refuse EFAULT.
fn read(laid: &[Laid], ptr: u64, len: usize) -> Result<Vec<u8>, i64> {
    if ptr == 0 {
        return Err(-22);
    }
    expected(|va| state_at(laid, va), ptr, len, false).map_err(|_| -14)?;
    Ok((0..len).map(|i| at(laid, ptr + i as u64).expect("a mapped byte")).collect())
}

/// A vector reader: null, empty or past `max` is EINVAL first.
fn read_vec(laid: &[Laid], ptr: u64, len: u64, max: usize) -> Result<Vec<u8>, i64> {
    if ptr == 0 || len == 0 || len as usize > max {
        return Err(-22);
    }
    read(laid, ptr, len as usize)
}

/// A reader that takes an empty length as no bytes, whatever the pointer.
fn optional(laid: &[Laid], ptr: u64, len: u64, max: usize) -> Result<Vec<u8>, i64> {
    if len == 0 {
        return Ok(Vec::new());
    }
    read_vec(laid, ptr, len, max)
}

/// A writer of `n` bytes at `ptr`: the count, or EINVAL for null and
/// EFAULT for a range not writable.
fn write(laid: &[Laid], ptr: u64, n: usize) -> Result<i64, i64> {
    if ptr == 0 {
        return Err(-22);
    }
    expected(|va| state_at(laid, va), ptr, n, true).map_err(|_| -14)?;
    Ok(n as i64)
}

/// What the capsule does with a request: gone, or a status and a reply.
struct Capsule {
    gone: bool,
    status: i32,
    body: Vec<u8>,
}

impl Capsule {
    /// A capsule drawn for a call whose reply is `right` bytes: mostly a
    /// whole answer, now and then a refusal or a reply a byte off.
    fn draw(d: &mut Draw, right: usize) -> Capsule {
        let gone = d.below(12) == 0;
        let status = match d.below(10) {
            0 => -13,
            1 => -22,
            2 => -74,
            3 => -90,
            4 => -5,
            _ => 0,
        };
        let len = match d.below(8) {
            0 => right + 1,
            1 => right.saturating_sub(1),
            _ => right,
        };
        let body = (0..len).map(|_| d.byte()).collect();
        Capsule { gone, status, body }
    }

    /// Sets the round trip to answer as drawn.
    fn arm(&self) {
        answer(self.status, &self.body);
        if self.gone {
            refuse();
        }
    }

    /// The reply of a keyed primitive of `len` bytes, or the call's errno.
    fn prf(&self, len: usize) -> Result<Vec<u8>, i64> {
        if self.gone {
            return Err(-19);
        }
        match self.status {
            0 if self.body.len() == len => Ok(self.body.clone()),
            0 => Err(-71),
            -13 => Err(-13),
            -22 => Err(-22),
            -90 => Err(-90),
            _ => Err(-5),
        }
    }

    /// The reply of a seal or an open of `len` bytes, or the call's errno.
    fn aead(&self, len: usize) -> Result<Vec<u8>, i64> {
        if self.gone {
            return Err(-19);
        }
        match self.status {
            0 if self.body.len() == len => Ok(self.body.clone()),
            0 => Err(-71),
            -13 => Err(-13),
            -22 => Err(-22),
            -74 => Err(-74),
            -90 => Err(-90),
            _ => Err(-5),
        }
    }
}

/// A word that names a pointer for `len` bytes: anywhere start draws,
/// anywhere in the window, or, most often, at any byte of a page the
/// program may read, or write when `write`, where `len` bytes fit.
fn pointer(laid: &[Laid], base: u64, d: &mut Draw, len: u64, write: bool) -> u64 {
    let usable: Vec<u64> = laid
        .iter()
        .filter(|p| p.state == Page::Write || (!write && p.state == Page::Read))
        .map(|p| p.va)
        .collect();
    match d.below(4) {
        0 => start(base, d),
        1 => base + d.below(WINDOW * PAGE),
        _ if usable.is_empty() => base + d.below(WINDOW * PAGE),
        _ => {
            let page = usable[d.below(usable.len() as u64) as usize];
            page + d.below(PAGE.saturating_sub(len).max(1))
        }
    }
}

/// A length word: most often one between `lo` and `hi`, now and then one
/// a byte either side of `lo`, else any that `length` draws.
fn sized(d: &mut Draw, lo: u64, hi: u64, bounds: &[usize]) -> u64 {
    match d.below(4) {
        0 => length(d, bounds),
        1 => lo.saturating_sub(1) + d.below(3),
        _ => lo + d.below(hi - lo + 1),
    }
}

/// A length word: small, at a bound or one past it, or one that overflows.
fn length(d: &mut Draw, bounds: &[usize]) -> u64 {
    match d.below(10) {
        0 => u64::MAX - d.below(PAGE),
        1 => (usize::MAX as u64) / 2 + d.below(4),
        2 => 0,
        3 | 4 => {
            let b = bounds[d.below(bounds.len() as u64) as usize] as u64;
            b.wrapping_sub(1).wrapping_add(d.below(3))
        }
        _ => d.below(2 * PAGE),
    }
}

/// The answer of a seal or an open and what reaches the program: the
/// errno, or the count after the capsule's bytes are written at `out`.
fn finish(laid: &[Laid], reply: Result<Vec<u8>, i64>, out: u64) -> (i64, Option<Vec<u8>>) {
    match reply {
        Err(e) => (e, None),
        Ok(body) => match write(laid, out, body.len()) {
            Ok(n) => (n, Some(body)),
            Err(e) => (e, None),
        },
    }
}

/// What one call came to: the value the checks give and the one the call
/// gave, where it writes and what, and the user bytes before it.
struct Made {
    want: i64,
    got: i64,
    out: u64,
    written: Option<Vec<u8>>,
    before: Vec<Vec<u8>>,
    said: String,
}

/// The lengths each call takes, in order, by their bounds as they ship.
fn lengths(call: u64, d: &mut Draw) -> Vec<u64> {
    let bounds = [MAX_PT, MAX_PT + TAG, MAX_PT + 260, MAX_AAD, 512, 784, 65536];
    match call {
        0 => vec![sized(d, 1, 3000, &bounds)],
        1 | 3 => vec![sized(d, 4, 3000, &bounds)],
        2 => vec![sized(d, TAG as u64, 3000, &bounds)],
        4 => vec![sized(d, 0, 300, &bounds), sized(d, 0, 3000, &bounds)],
        5 => vec![sized(d, 1, 800, &bounds), sized(d, 0, 520, &bounds)],
        _ => Vec::new(),
    }
}

/// The value and the bytes the program is given, as the checks say, for
/// a call drawn from `d`; the call is made with the same words.
fn one(laid: &[Laid], base: u64, d: &mut Draw) -> Made {
    let call = d.below(8);
    let held = d.below(16) != 0;
    grant(held);
    let algo = match d.below(8) {
        0 => 2 + d.below(3),
        1 => u64::MAX - d.below(2),
        n => n % 2,
    };
    let mut lens = lengths(call, d);
    lens.resize(3, 0);
    let fixed = [32, if call >= 6 { 32 } else { 12 }];
    let words: Vec<u64> = vec![
        pointer(laid, base, d, if (4..6).contains(&call) { lens[0] } else { fixed[0] }, false),
        pointer(laid, base, d, if call == 4 { lens[1] } else { fixed[1] }, false),
        pointer(laid, base, d, lens[0], false),
        0,
        pointer(laid, base, d, 3000, true),
    ];
    // A frame with AAD now and then leads with a length it can hold.
    let frame = if call == 1 || call == 3 { words[2] } else { 0 };
    if frame != 0 && lens[0] >= 4 && lens[0] <= 3000 && d.below(4) != 0 {
        let room = lens[0] - 4;
        // Any length it holds, the bound or one past it, or one that leaves
        // a text of a tag's length or a byte more.
        let lead = match d.below(4) {
            0 => MAX_AAD as u64 + d.below(2),
            1 => room.saturating_sub(TAG as u64 + d.below(2)),
            _ => d.below(room.min(MAX_AAD as u64 + 2) + 1),
        };
        let lead = (lead as u32).to_le_bytes();
        for (i, b) in lead.iter().enumerate() {
            let va = frame.wrapping_add(i as u64);
            if let Some(p) = laid.iter().find(|p| p.va == va & !(PAGE - 1) && p.frame != 0) {
                crate::model::bytes(p.frame, PAGE)[(va & (PAGE - 1)) as usize] = *b;
            }
        }
    }
    let before = snapshot(laid);
    let out = words[4];
    let right = |want: usize| want;
    let mut capsule = Capsule::draw(d, 32);
    let deny = |want: Result<(i64, Option<Vec<u8>>), i64>| match want {
        Ok(w) => w,
        Err(e) => (e, None),
    };
    macro_rules! need {
        ($e:expr) => {
            match $e {
                Ok(v) => v,
                Err(e) => return Err(e),
            }
        };
    }
    let (want, got) = match call {
        // MkCryptoEncrypt and its AAD form.
        0 | 1 => {
            let aad = call == 1;
            let want = (|| {
                if !held {
                    return Err(-1);
                }
                if algo > 1 {
                    return Err(-22);
                }
                need!(read(laid, words[0], 32));
                need!(read(laid, words[1], 12));
                let (aad_len, pt_len) = if aad {
                    let raw = need!(read_vec(laid, words[2], lens[0], MAX_PT + 260));
                    if raw.len() < 4 {
                        return Err(-22);
                    }
                    let a = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]) as usize;
                    if a > MAX_AAD || 4 + a > raw.len() {
                        return Err(-22);
                    }
                    (a, raw.len() - 4 - a)
                } else {
                    (0, need!(read_vec(laid, words[2], lens[0], MAX_PT)).len())
                };
                if aad_len > MAX_AAD || pt_len > MAX_PT {
                    return Ok((-90, None));
                }
                capsule = Capsule::draw(d, pt_len + TAG);
                Ok(finish(laid, capsule.aead(pt_len + TAG), out))
            })();
            capsule.arm();
            let got = match aad {
                false => {
                    aead::handle_crypto_encrypt(algo, words[0], words[1], words[2], lens[0], out)
                }
                true => aead::handle_crypto_encrypt_aad(
                    algo, words[0], words[1], words[2], lens[0], out,
                ),
            };
            (deny(want), got.value)
        }
        // MkCryptoDecrypt and its AAD form.
        2 | 3 => {
            let aad = call == 3;
            let want = (|| {
                if !held {
                    return Err(-1);
                }
                if algo > 1 {
                    return Err(-22);
                }
                // Without AAD, a text no longer than its tag is refused first.
                if !aad && lens[0] as usize <= TAG {
                    return Err(-22);
                }
                need!(read(laid, words[0], 32));
                need!(read(laid, words[1], 12));
                let (aad_len, ct_len) = if aad {
                    let raw = need!(read_vec(laid, words[2], lens[0], MAX_PT + TAG + 260));
                    if raw.len() < 4 {
                        return Err(-22);
                    }
                    let a = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]) as usize;
                    if a > MAX_AAD || 4 + a > raw.len() {
                        return Err(-22);
                    }
                    if raw.len() - 4 - a <= TAG {
                        return Err(-22);
                    }
                    (a, raw.len() - 4 - a)
                } else {
                    (0, need!(read_vec(laid, words[2], lens[0], MAX_PT + TAG)).len())
                };
                if aad_len > MAX_AAD || !(TAG..=MAX_PT + TAG).contains(&ct_len) {
                    return Ok((-90, None));
                }
                capsule = Capsule::draw(d, ct_len - TAG);
                Ok(finish(laid, capsule.aead(ct_len - TAG), out))
            })();
            capsule.arm();
            let got = match aad {
                false => {
                    aead::handle_crypto_decrypt(algo, words[0], words[1], words[2], lens[0], out)
                }
                true => aead::handle_crypto_decrypt_aad(
                    algo, words[0], words[1], words[2], lens[0], out,
                ),
            };
            (deny(want), got.value)
        }
        // MkHmacSha256: an empty key or data is no bytes, whatever its pointer.
        4 => {
            let want = (|| {
                if !held {
                    return Err(-1);
                }
                need!(optional(laid, words[0], lens[0], 256));
                need!(optional(laid, words[1], lens[1], 65536));
                Ok(finish(laid, capsule.prf(right(32)), out))
            })();
            capsule.arm();
            let got = primitives::handle_hmac_sha256(words[0], lens[0], words[1], lens[1], out);
            (deny(want), got.value)
        }
        // MkHkdfSha256: the length asked for is checked before the frame.
        5 => {
            let want = (|| {
                if !held {
                    return Err(-1);
                }
                if lens[1] == 0 || lens[1] > 512 {
                    return Err(-22);
                }
                need!(read_vec(laid, words[0], lens[0], 784));
                capsule = Capsule::draw(d, lens[1] as usize);
                Ok(finish(laid, capsule.prf(lens[1] as usize), out))
            })();
            capsule.arm();
            let got = primitives::handle_hkdf_sha256(words[0], lens[0], out, lens[1]);
            (deny(want), got.value)
        }
        // MkX25519Public and MkX25519Shared.
        _ => {
            let shared = call == 7;
            let want = (|| {
                if !held {
                    return Err(-1);
                }
                need!(read(laid, words[0], 32));
                if shared {
                    need!(read(laid, words[1], 32));
                }
                Ok(finish(laid, capsule.prf(32), out))
            })();
            capsule.arm();
            let got = match shared {
                false => primitives::handle_x25519_public(words[0], out),
                true => primitives::handle_x25519_shared(words[0], words[1], out),
            };
            (deny(want), got.value)
        }
    };
    let said = format!("call {call} algo {algo} words {words:x?} lengths {lens:x?} held {held}");
    Made { want: want.0, got, out, written: want.1, before, said }
}

/// One drawn window and capsule, and calls on them.
pub fn crypto_calls(data: &[u8]) {
    // The calls draw from the head and the window from the rest, so a
    // short input still makes calls of every kind.
    let (head, rest) = data.split_at(data.len().min(2048));
    let mut d = Draw(head);
    let space = crate::model::Space::fresh();
    let base = match d.below(3) {
        0 => 0x40_0000,
        1 => (USER_END + 1) - WINDOW * PAGE,
        _ => 0x7_0000_0000,
    };
    let laid = lay(&space, base, &mut Draw(rest));
    for _ in 0..4 {
        let Made { want, got, out, written, before, said } = one(&laid, base, &mut d);
        assert_eq!(got, want, "{said}");
        for (p, was) in laid.iter().zip(&before).filter(|(p, _)| p.frame != 0) {
            for (o, b) in was.iter().enumerate() {
                let va = p.va + o as u64;
                let want = match &written {
                    Some(w) if va.wrapping_sub(out) < w.len() as u64 => w[(va - out) as usize],
                    _ => *b,
                };
                assert_eq!(crate::model::bytes(p.frame, PAGE)[o], want, "byte {va:#x}");
            }
        }
    }
    grant(true);
}
