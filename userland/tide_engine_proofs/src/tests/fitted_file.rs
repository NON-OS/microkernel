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
//! from, its length follows from the shape of the model, its digest is SHA-256
//! of its bytes, and every file that is not a fit of the model asked for
//! is refused.

use nonos_hash::sha256;
use tide_engine::tide::{Fitted, FittedError};

const MODEL: [u8; 32] = [5; 32];

fn fitted() -> Fitted {
    Fitted { keep: vec![vec![0, 3, 9], Vec::new(), vec![7]] }
}

#[test]
fn a_file_reads_back_as_its_fitted_model() {
    let f = fitted();
    let bytes = f.file(&MODEL, 10).unwrap();
    assert_eq!(bytes.len(), Fitted::file_len(3, 10));
    assert_eq!(bytes.len(), 14 + 32 + 3 * 2, "two bytes a layer for ten experts");
    assert_eq!(&bytes[..14], b"tide.fitted.v1");
    assert_eq!(&bytes[14..46], &MODEL);
    assert_eq!(&bytes[46..], &[0b0000_1001, 0b10, 0, 0, 0b1000_0000, 0]);
    assert_eq!(Fitted::from_file(&bytes, 3, 10, &MODEL), Ok(f.clone()));
    assert_eq!(f.digest(&MODEL, 10), Ok(sha256(&bytes)), "the digest is the file's");
    assert_eq!(Fitted::named(&bytes, 3, 10, &MODEL, &sha256(&bytes)), Ok(f));
}

#[test]
fn a_file_of_another_model_or_another_fit_is_refused() {
    let f = fitted();
    let bytes = f.file(&MODEL, 10).unwrap();
    let other = Fitted { keep: vec![vec![0], Vec::new(), vec![7]] };
    let digest = Err(FittedError::Digest);
    assert_eq!(Fitted::named(&bytes, 3, 10, &MODEL, &other.digest(&MODEL, 10).unwrap()), digest);
    let theirs = f.file(&[6; 32], 10).unwrap();
    assert_eq!(Fitted::named(&theirs, 3, 10, &MODEL, &sha256(&theirs)), Err(FittedError::Model));
    let mut not = bytes.clone();
    not[0] = b'T';
    assert_eq!(Fitted::from_file(&not, 3, 10, &MODEL), Err(FittedError::Model));
    assert_ne!(f.digest(&MODEL, 10), f.digest(&[6; 32], 10), "the full model is in the name");
}

#[test]
fn a_file_that_is_not_a_fit_of_the_shape_is_refused() {
    let bytes = fitted().file(&MODEL, 10).unwrap();
    let length = Err(FittedError::Length);
    assert_eq!(Fitted::from_file(&bytes, 4, 10, &MODEL), length, "a layer missing");
    assert_eq!(Fitted::from_file(&bytes, 2, 10, &MODEL), length, "a layer too many");
    assert_eq!(Fitted::from_file(&bytes[..bytes.len() - 1], 3, 10, &MODEL), length);
    assert_eq!(Fitted::from_file(&bytes, 3, 9, &MODEL), Err(FittedError::Expert), "9 of 9");
    assert_eq!(fitted().file(&MODEL, 9), Err(FittedError::Expert), "never written");
    let none = Fitted { keep: vec![Vec::new(); 2] };
    let empty = none.file(&MODEL, 0).unwrap();
    assert_eq!(Fitted::from_file(&empty, 2, 0, &MODEL), Ok(none));
}
