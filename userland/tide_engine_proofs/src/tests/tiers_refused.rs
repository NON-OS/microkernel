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
//! A set of models that cannot fit the memory of the machine is refused rather
//! than served.

use tide_engine::tiers::{choose, model_mib, Class, Mode, Refusal, CLASSES};

#[test]
fn a_set_that_cannot_fit_is_refused() {
    assert_eq!(choose(1699), Err(Refusal::TooSmall { free_mib: 1699, least_mib: 1700 }));
    assert_eq!(choose(0), Err(Refusal::TooSmall { free_mib: 0, least_mib: 1700 }));
    let big: &Class = &CLASSES[4];
    let need = big.need_mib().unwrap();
    assert_eq!(big.fits(16384), Err(Refusal::NoRoom { need_mib: need, free_mib: 16384 }));
    assert_eq!(big.fits(need - 1), Err(Refusal::NoRoom { need_mib: need, free_mib: need - 1 }));
    assert_eq!(big.fits(need), Ok(()));
    let ghost = Class {
        members: &[tide_engine::tiers::Member { tier: "nope", role: "coder", mode: Mode::Held }],
        ..CLASSES[0]
    };
    assert_eq!(ghost.fits(u64::MAX), Err(Refusal::Unknown("nope")));
    assert_eq!(model_mib("coder-32b"), Some(18932), "a split model is its parts together");
}
