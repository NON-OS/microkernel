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

use alloc::vec::Vec;

use nonos_hash::sha512;

use crate::{Addr, MeshError, Pair, Seen, Shows, ShowsFresh, Step, Types, TypesFresh, HOPS};

/// The machine that shows the code and the one it is typed on, as each
/// sees the other: link-local, with the hop limit packets are sent with.
pub const SHOWER: Seen = Seen { from: Addr::V6(local(1)), hops: HOPS };
pub const TYPER: Seen = Seen { from: Addr::V6(local(2)), hops: HOPS };

pub const fn local(last: u8) -> [u8; 16] {
    [0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, last]
}

/// Bytes that stand for fresh randomness: different for each seed and tag.
pub fn bytes<const N: usize>(seed: u16, tag: u8) -> [u8; N] {
    let block = |k: usize| sha512(&[seed as u8, (seed >> 8) as u8, tag, k as u8]);
    core::array::from_fn(|i| block(i / 64)[i % 64])
}

pub fn shower(seed: u16) -> (Shows, Vec<u8>) {
    let fresh = ShowsFresh { kem: bytes(seed, 1), code: bytes(seed, 2), nonces: bytes(seed, 3) };
    Shows::new(fresh).expect("fresh bytes make a machine")
}

pub fn typer(seed: u16, code: &str) -> Types {
    let code = crate::Code::typed(code).expect("eight digits");
    Types::new(code, TypesFresh { kem: bytes(seed, 4), nonces: bytes(seed, 5) })
        .expect("fresh bytes make a machine")
}

/// Passes messages between the two until one has nothing more to say:
/// the pair each came to, or the refusal that ended it.
pub fn run(
    a: &mut Shows,
    b: &mut Types,
    hello: Vec<u8>,
) -> Result<(Option<Pair>, Option<Pair>), MeshError> {
    let (mut to_b, mut pairs) = (Some(hello), (None, None));
    while let Some(msg) = to_b.take() {
        let Step { say, pair } = b.hear(&SHOWER, &msg)?;
        pairs.1 = pair.or(pairs.1);
        let Some(msg) = say else { break };
        let Step { say, pair } = a.hear(&TYPER, &msg)?;
        (pairs.0, to_b) = (pair.or(pairs.0), say);
    }
    Ok(pairs)
}

/// Two machines paired by the code the first one showed.
pub fn paired(seed: u16) -> (Pair, Pair) {
    let (mut a, hello) = shower(seed);
    let mut b = typer(seed, &a.code().shown());
    match run(&mut a, &mut b, hello) {
        Ok((Some(a), Some(b))) => (a, b),
        _ => panic!("the right code pairs"),
    }
}
