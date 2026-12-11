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
//! Agents as processes: a session not riding the waves can sleep, its cache

//! A thought moved to the other machine of a pair mid-task. The session
//! leaves the first engine as an image, the image crosses the sealed
//! frames of the pair (`tide_mesh`), and the engine of the other machine
//! goes on from it: the tokens and the receipt are the ones the session
//! would have made had it stayed. A frame changed on the way opens
//! nothing, and no session arrives.

use super::engine::{ask, spec, ID};
use super::forward::{open, Open};
use tide_abi::Receipt;
use tide_engine::engine::{Engine, Resident};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;
use tide_mesh::{carry, Addr, Code, Gather, MeshError, Pair, Seen, Shows, ShowsFresh, HOPS};
use tide_mesh::{Types, TypesFresh};

const LINK: [u8; 16] = [0xfe, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

pub(super) fn seen(last: u8) -> Seen {
    let mut from = LINK;
    from[15] = last;
    Seen { from: Addr::V6(from), hops: HOPS }
}

/// Two machines paired by the code the first shows.
pub(super) fn paired() -> (Pair, Pair) {
    let fresh = ShowsFresh { kem: [11; 32], code: [12; 32], nonces: [13; 32] };
    let (mut a, hello) = Shows::new(fresh).unwrap();
    let code = Code::typed(&a.code().shown()).unwrap();
    let mut b = Types::new(code, TypesFresh { kem: [14; 64], nonces: [15; 32] }).unwrap();
    let (mut to_b, mut pairs) = (Some(hello), (None, None));
    while let Some(msg) = to_b.take() {
        let step = b.hear(&seen(1), &msg).unwrap();
        pairs.1 = step.pair.or(pairs.1);
        let Some(msg) = step.say else { break };
        let step = a.hear(&seen(2), &msg).unwrap();
        (pairs.0, to_b) = (step.pair.or(pairs.0), step.say);
    }
    (pairs.0.unwrap(), pairs.1.unwrap())
}

/// What becomes of an image on its way to the other machine.
type Cross<'a> = &'a dyn Fn(&[u8]) -> Result<Vec<u8>, MeshError>;

/// Ten tokens on [6, 7, 8]. With `cross`, the session leaves after two
/// waves and what `cross` makes of its image arrives in a second engine.
fn told(cross: Option<Cross>) -> Option<(Vec<u32>, Receipt)> {
    let m: Open = open("qwen3");
    let store = Whole { file: &m.file };
    let ctx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut run = Resident::new(ctx);
    let mut e = Engine::new(m.cfg, ID);
    let mut s = e.open_session(spec(21)).unwrap();
    let mut r = e.submit(s, ask(&[6, 7, 8], 10)).unwrap();
    let mut tokens = Vec::new();
    if let Some(cross) = cross {
        (0..2).for_each(|_| assert!(e.step(&mut run, None, 4).unwrap() > 0));
        tokens.extend(e.poll(s, 100).unwrap().0);
        let image = cross(&e.depart(s, usize::MAX).unwrap()).ok()?;
        e = Engine::new(m.cfg, ID);
        let (session, request) = e.arrive(&image).unwrap();
        (s, r) = (session, request.unwrap());
    }
    while e.step(&mut run, None, 4).unwrap() > 0 {}
    tokens.extend(e.poll(s, 100).unwrap().0);
    Some((tokens, e.receipt(r).unwrap()))
}

/// The image carried from the first machine of a pair to the second,
/// with `harm` done to its frames on the way.
fn over(image: &[u8], harm: &dyn Fn(&mut Vec<Vec<u8>>)) -> Result<Vec<u8>, MeshError> {
    let (mut a, mut b) = paired();
    let mut frames = carry(&mut a, image)?;
    harm(&mut frames);
    let mut gather = Gather::default();
    for frame in &frames {
        if let Some(whole) = gather.take(&mut b, &seen(1), frame)? {
            return Ok(whole);
        }
    }
    Err(MeshError::Damaged)
}

#[test]
fn a_thought_moved_over_the_pair_goes_on_as_if_it_had_stayed() {
    let stayed = told(None).unwrap();
    assert_eq!(stayed.0.len(), 10);
    let moved = told(Some(&|image| over(image, &|_| ()))).unwrap();
    assert_eq!(moved, stayed, "the same tokens and the same receipt");
}

#[test]
fn a_frame_changed_or_lost_on_the_way_moves_nothing() {
    assert!(told(Some(&|image| over(image, &|frames| frames[0][40] ^= 1))).is_none());
    assert!(told(Some(&|image| over(image, &|frames| drop(frames.pop())))).is_none());
    let off_link = |image: &[u8]| {
        let (mut a, mut b) = paired();
        let frames = carry(&mut a, image)?;
        let routed = Seen { hops: 254, ..seen(1) };
        Gather::default().take(&mut b, &routed, &frames[0]).map(|_| Vec::new())
    };
    assert!(told(Some(&off_link)).is_none(), "a frame that crossed a router is not opened");
}
