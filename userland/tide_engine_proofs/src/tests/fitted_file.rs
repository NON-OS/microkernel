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
//! The file of a fitted model reads back as the fitted model it was written
//! from, the digest of its bytes is the digest receipts name, and every
//! file that is not a fitted model of the model asked for is refused.

use nonos_hash::Sha256;
use tide_engine::tide::{Fitted, FittedError};

const MODEL: [u8; 32] = [5; 32];

fn fitted() -> Fitted {
    Fitted { keep: vec![vec![0, 3], Vec::new(), vec![7]] }
}

fn words(w: &[u32]) -> Vec<u8> {
    w.iter().flat_map(|x| x.to_le_bytes()).collect()
}

#[test]
fn a_file_reads_back_as_its_fitted_model() {
    let f = fitted();
    let bytes = f.to_bytes();
    assert_eq!(bytes, words(&[2, 0, 3, 0, 1, 7]));
    assert_eq!(Fitted::from_bytes(&bytes, 3, 8), Ok(f.clone()));
    let mut h = Sha256::new();
    h.update(b"tide.fitted.v1");
    h.update(&MODEL);
    h.update(&bytes);
    assert_eq!(f.digest(&MODEL), h.finalize(), "the digest is of the file's bytes");
    assert_eq!(Fitted::named(&bytes, 3, 8, &MODEL, &f.digest(&MODEL)), Ok(f));
}

#[test]
fn a_file_of_another_model_or_another_fit_is_refused() {
    let f = fitted();
    let bytes = f.to_bytes();
    let other = Fitted { keep: vec![vec![0], Vec::new(), vec![7]] };
    let refused = Err(FittedError::Digest);
    assert_eq!(Fitted::named(&bytes, 3, 8, &MODEL, &other.digest(&MODEL)), refused);
    assert_eq!(Fitted::named(&bytes, 3, 8, &[6; 32], &f.digest(&MODEL)), refused);
}

#[test]
fn a_file_that_is_not_a_fitted_model_of_the_shape_is_refused() {
    let bytes = fitted().to_bytes();
    let length = Err(FittedError::Length);
    assert_eq!(Fitted::from_bytes(&bytes, 4, 8), length, "a layer missing");
    assert_eq!(Fitted::from_bytes(&bytes, 2, 8), length, "a layer too many");
    assert_eq!(Fitted::from_bytes(&bytes[..bytes.len() - 1], 3, 8), length, "a word cut");
    assert_eq!(Fitted::from_bytes(&words(&[2, 0]), 1, 8), length, "an expert missing");
    let expert = Err(FittedError::Expert);
    assert_eq!(Fitted::from_bytes(&bytes, 3, 7), expert, "expert 7 of 7");
    assert_eq!(Fitted::from_bytes(&words(&[9]), 1, 8), expert, "more kept than there are");
    let order = Err(FittedError::Order);
    assert_eq!(Fitted::from_bytes(&words(&[2, 3, 0]), 1, 8), order);
    assert_eq!(Fitted::from_bytes(&words(&[2, 3, 3]), 1, 8), order, "an expert twice");
    assert_eq!(Fitted::from_bytes(&[], 0, 8), Ok(Fitted { keep: Vec::new() }));
}
