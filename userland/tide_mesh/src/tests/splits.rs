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

//! The faster machine takes as many layers as it holds, a model the pair
//! cannot hold has no split, and hidden states cross the pair as the bits
//! they are.

use alloc::vec::Vec;

use super::fixtures::{paired, SHOWER};
use crate::{gather_states, send_states, split, states, Gather, Machine, MeshError, CHUNK};

fn machine(layer_ns: u64, room: usize) -> Machine {
    Machine { layer_ns, room }
}

#[test]
fn the_faster_machine_takes_as_many_layers_as_it_holds() {
    assert_eq!(split(28, &machine(900, 20), &machine(300, 12)), Some(16), "12 on the faster");
    assert_eq!(split(28, &machine(300, 20), &machine(900, 12)), Some(20), "20 on the faster");
    assert_eq!(split(28, &machine(300, 28), &machine(900, 28)), Some(28), "whole on the first");
    assert_eq!(split(28, &machine(900, 28), &machine(300, 28)), Some(0), "whole on the second");
    assert_eq!(split(28, &machine(500, 20), &machine(500, 20)), Some(8), "as fast: fewer first");
    assert_eq!(split(28, &machine(1, 14), &machine(u64::MAX, 14)), Some(14), "only one split fits");
}

#[test]
fn a_model_the_pair_cannot_hold_has_no_split() {
    assert_eq!(split(28, &machine(300, 13), &machine(300, 14)), None);
    assert_eq!(split(28, &machine(300, 0), &machine(300, 27)), None);
    assert_eq!(split(0, &machine(300, 0), &machine(300, 0)), Some(0), "nothing to hold");
}

#[test]
fn hidden_states_cross_as_the_bits_they_are() {
    let (mut a, mut b) = paired(41);
    let mut h: Vec<f32> = (0..CHUNK / 2 + 3).map(|i| (i as f32 - 900.5) * 1.000_123).collect();
    h.extend([0.0, -0.0, f32::MIN_POSITIVE / 2.0, f32::INFINITY, f32::NAN, -f32::NAN]);
    let frames = send_states(&mut a, &h).expect("sends");
    assert_eq!(frames.len(), 3, "{} bytes in parts of {CHUNK}", h.len() * 4);
    let mut gather = gather_states();
    let mut got = None;
    for frame in &frames {
        got = gather.take(&mut b, &SHOWER, frame).expect("opens");
    }
    let got = states(&got.expect("the last part ends it")).expect("whole values");
    let bits = |h: &[f32]| h.iter().map(|x| x.to_bits()).collect::<Vec<u32>>();
    assert_eq!(bits(&got), bits(&h));
}

#[test]
fn states_are_not_taken_for_an_image_nor_cut_values_for_states() {
    let (mut a, mut b) = paired(42);
    let frames = send_states(&mut a, &[1.5, 2.5]).expect("sends");
    assert_eq!(Gather::default().take(&mut b, &SHOWER, &frames[0]), Err(MeshError::Damaged));
    assert_eq!(states(&[0, 0, 0x80, 0x3f, 7]), Err(MeshError::Damaged));
    assert_eq!(states(&[0, 0, 0x80, 0x3f]), Ok(alloc::vec![1.0]));
}
