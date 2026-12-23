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

use crate::crypto::asymmetric::ed25519::field::ct_eq_32;
use crate::crypto::asymmetric::ed25519::point::{
    ge_add, ge_has_large_order, ge_p1p1_to_p3, ge_pack, ge_scalarmult_base_ct, ge_to_cached,
    ge_unpack, scalarmult_vartime,
};
use crate::crypto::asymmetric::ed25519::scalar::{sc_ge, L};

// Apart from the hash so the extraction takes it whole: given the challenge
// k = H(R || A || M) mod L, this is the rule of NKA-2026-169.
pub(super) fn verify_equation(public: &[u8; 32], r: &[u8; 32], s: &[u8; 32], k: &[u8; 32]) -> bool {
    if sc_ge(s, &L) {
        return false;
    }

    let a_point = match ge_unpack(public) {
        Some(p) => p,
        None => return false,
    };
    let r_point = match ge_unpack(r) {
        Some(p) => p,
        None => return false,
    };

    if !ge_has_large_order(&a_point) {
        return false;
    }
    if !ge_has_large_order(&r_point) {
        return false;
    }

    let sb = ge_scalarmult_base_ct(s);
    let k_a = scalarmult_vartime(&a_point, k);

    let rc = ge_to_cached(&k_a);
    let rp = ge_add(&r_point, &rc);
    let rp3 = ge_p1p1_to_p3(&rp);

    ct_eq_32(&ge_pack(&sb), &ge_pack(&rp3))
}
