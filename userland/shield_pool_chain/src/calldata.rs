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

//! Reading ABI-encoded words: the arguments of a call after its selector,
//! and the data of a log. Every offset and length is checked before use.

use stark8::keccak::keccak256;

/// The arguments of `input` when its selector is that of one of
/// `signatures`, else None.
pub(crate) fn args_of<'a>(input: &'a [u8], signatures: &[&str]) -> Option<&'a [u8]> {
    let (selector, args) = input.split_at_checked(4)?;
    signatures.iter().any(|s| keccak256(s.as_bytes())[..4] == *selector).then_some(args)
}

/// The word starting at byte `at`.
fn word_from(data: &[u8], at: usize) -> Option<[u8; 32]> {
    data.get(at..at.checked_add(32)?)?.try_into().ok()
}

/// Head word `i`.
pub(crate) fn word_at(data: &[u8], i: usize) -> Option<[u8; 32]> {
    word_from(data, i.checked_mul(32)?)
}

/// A uint256 word that fits 64 bits.
pub(crate) fn u64_of(word: &[u8; 32]) -> Option<u64> {
    let (high, low) = word.split_at(24);
    high.iter().all(|&b| b == 0).then(|| u64::from_be_bytes(low.try_into().unwrap_or([0; 8])))
}

/// An address word: twelve zero bytes, then the address.
pub(crate) fn address_of(word: &[u8; 32]) -> Option<[u8; 20]> {
    let (high, low) = word.split_at(12);
    high.iter().all(|&b| b == 0).then(|| low.try_into().ok()).flatten()
}

/// Where the dynamic argument named by head word `i` starts: a word offset.
fn tail_at(args: &[u8], i: usize) -> Option<usize> {
    let at = usize::try_from(u64_of(&word_at(args, i)?)?).ok()?;
    (at % 32 == 0).then_some(at)
}

/// The `bytes` argument named by head word `i`.
pub(crate) fn bytes_at(args: &[u8], i: usize) -> Option<&[u8]> {
    let at = tail_at(args, i)?;
    let len = usize::try_from(u64_of(&word_from(args, at)?)?).ok()?;
    let start = at.checked_add(32)?;
    args.get(start..start.checked_add(len)?)
}

/// The `uint256[]` argument named by head word `i`, each element in 64 bits.
pub(crate) fn uints_at(args: &[u8], i: usize) -> Option<Vec<u64>> {
    let at = tail_at(args, i)?;
    let len = usize::try_from(u64_of(&word_from(args, at)?)?).ok()?;
    let first = at.checked_add(32)?;
    (0..len)
        .map(|k| word_from(args, first.checked_add(k.checked_mul(32)?)?).and_then(|w| u64_of(&w)))
        .collect()
}

/// The elements of the dynamic array of dynamic tuples named by head word
/// `i`: each element from its own start, where its offsets count from.
pub(crate) fn items_at(args: &[u8], i: usize) -> Option<Vec<&[u8]>> {
    let at = tail_at(args, i)?;
    let len = usize::try_from(u64_of(&word_from(args, at)?)?).ok()?;
    let first = at.checked_add(32)?;
    let elements = args.get(first..)?;
    (0..len).map(|k| elements.get(tail_at(elements, k)?..)).collect()
}
