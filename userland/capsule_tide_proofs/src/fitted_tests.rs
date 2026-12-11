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
//! Which requests engine.tide serves a fitted model: only one that names
//! it and allows it, for a mixture, from a file that is the fitted model
//! named, whose experts fit the memory left. Every other request is the
//! those of full model, and the fitted file has the volume name of its digest.

use crate::fitted_rule::{choose, most_bytes, Asked, Why};
use crate::text::fitted_name;
use tide_engine::tide::{Fitted, FittedError};

const MODEL: [u8; 32] = [5; 32];

fn fit() -> Fitted {
    Fitted { keep: vec![vec![1, 2], vec![0]] }
}

fn asked(fitted: &[u8; 32], allowed: bool, experts: usize) -> Asked<'_> {
    Asked { model: &MODEL, fitted, allowed, layers: 2, experts }
}

#[test]
fn a_fitted_model_named_allowed_and_fitting_is_served() {
    let name = fit().digest(&MODEL);
    let bytes = fit().to_bytes();
    let got = choose(&asked(&name, true, 4), Some(&bytes), |f| f.experts() as u64 * 10, 30);
    assert_eq!(got, Ok(fit()));
    let full = choose(&asked(&name, true, 4), Some(&bytes), |f| f.experts() as u64 * 10, 29);
    assert_eq!(full, Err(Why::Room), "one byte short of its experts");
}

#[test]
fn every_other_request_is_served_the_full_model() {
    let name = fit().digest(&MODEL);
    let bytes = fit().to_bytes();
    let any = |_: &Fitted| 0;
    assert_eq!(choose(&asked(&[0; 32], true, 4), Some(&bytes), any, 1), Err(Why::NotNamed));
    assert_eq!(choose(&asked(&name, false, 4), Some(&bytes), any, 1), Err(Why::NotAllowed));
    assert_eq!(choose(&asked(&name, true, 0), Some(&bytes), any, 1), Err(Why::NoExperts));
    assert_eq!(choose(&asked(&name, true, 4), None, any, 1), Err(Why::NoFile));
    let other = Fitted { keep: vec![vec![1], vec![0]] }.digest(&MODEL);
    let digest = Err(Why::Refused(FittedError::Digest));
    assert_eq!(choose(&asked(&other, true, 4), Some(&bytes), any, 1), digest);
    let shape = Err(Why::Refused(FittedError::Expert));
    assert_eq!(choose(&asked(&name, true, 2), Some(&bytes), any, 1), shape, "expert 2 of 2");
}

#[test]
fn the_longest_file_keeps_every_expert_of_every_layer() {
    let all = Fitted { keep: vec![(0..4).collect(); 2] };
    assert_eq!(all.to_bytes().len() as u64, most_bytes(2, 4));
    assert_eq!(most_bytes(usize::MAX, usize::MAX), u64::MAX, "saturates");
}

#[test]
fn a_fitted_file_is_named_by_its_digest() {
    let mut sha = [0u8; 32];
    sha[0] = 0xab;
    sha[31] = 0x01;
    let n = fitted_name(&sha);
    assert!(n.starts_with(b"/tide-fitted-ab00"));
    assert!(n.ends_with(b"0001"));
    assert_eq!(n.len(), 13 + 64);
}
