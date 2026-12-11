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

//! The checks of the derivation for the self-test: the PRF is a function of its
//! key, tag and parts and of nothing else; one key and one input list enroll
//! to the same root and trailers twice; another key gives other blinding,
//! and both proofs verify.

use nonos_attest_path::{parse_v4, verify_v5, Kind, MAGIC_V5, MAX_PROOF_V4};

use crate::context::{capsule_context, kernel_context};
use crate::derive::{EnrollKey, BLIND_TAG, PAD_TAG};
use crate::policy::{enroll, Slot};
use crate::stark::{check_v4, format, prove_v4_with};

pub fn run(check: impl Fn(bool, &str)) {
    let (a, b) = (EnrollKey::from_bytes([1; 32]), EnrollKey::from_bytes([2; 32]));
    check(a.prf(PAD_TAG, &[b"x"]) == a.prf(PAD_TAG, &[b"x"]), "the PRF repeats");
    check(a.prf(PAD_TAG, &[b"x"]) != b.prf(PAD_TAG, &[b"x"]), "another key, another output");
    check(a.prf(PAD_TAG, &[b"x"]) != a.prf(BLIND_TAG, &[b"x"]), "another tag, another output");
    check(a.prf(PAD_TAG, &[b"ab", b"c"]) != a.prf(PAD_TAG, &[b"a", b"bc"]), "parts kept apart");

    let img = *blake3::hash(b"capsule:determinism").as_bytes();
    let cap = [Slot::Capsule(img, 0x18)];
    let seed = crate::derive::pad_seed(&[(Kind::Capsule as u8, capsule_context(&img, 0x18))]);
    let (c1, c2) = (enroll(&cap, &seed), enroll(&cap, &seed));
    let native = matches!((&c1, &c2), (Ok(x), Ok(y)) if x.root == y.root && x.trailers == y.trailers
        && x.trailers[0].starts_with(&MAGIC_V5)
        && verify_v5(&x.root, Kind::Capsule, &capsule_context(&img, 0x18), &x.trailers[0]));
    check(native, "a capsule tree enrolls natively, alike twice, and its path folds");

    let slots = [Slot::Kernel(img)];
    let seed = crate::derive::pad_seed(&[(Kind::Kernel as u8, kernel_context(&img))]);
    let (one, two) = (enroll(&slots, &seed), enroll(&slots, &seed));
    let same =
        matches!((&one, &two), (Ok(x), Ok(y)) if x.root == y.root && x.trailers == y.trailers);
    check(same, "one key and one input list enroll alike twice");

    let Ok(p) = one else { return check(false, "the determinism enrollment") };
    let ctx = kernel_context(&img);
    let Some(path) = parse_v4(&p.trailers[0], Kind::Kernel, MAX_PROOF_V4).map(|t| t.path) else {
        return check(false, "the determinism trailer is not a v4 trailer");
    };
    let blind =
        |k: &EnrollKey, at: u8| k.blinding(&format(), &p.root, Kind::Kernel as u8, &ctx, path, at);
    check(blind(&a, 0) != blind(&b, 0), "another key, other blinding");
    let tries = [blind(&a, 0), blind(&a, 1), blind(&a, 2)];
    check(
        tries[0] != tries[1] && tries[1] != tries[2] && tries[0] != tries[2],
        "each attempt its own blinding",
    );
    let other = a.blinding(b"format7", &p.root, Kind::Kernel as u8, &ctx, path, 0);
    check(other != blind(&a, 0), "another format, other blinding");
    let ta = prove_v4_with(&a, &p.root, Kind::Kernel, &ctx, path);
    let tb = prove_v4_with(&b, &p.root, Kind::Kernel, &ctx, path);
    let ok = |t: &Result<Vec<u8>, String>| {
        t.as_ref().is_ok_and(|t| check_v4(&p.root, Kind::Kernel, &ctx, t).is_ok())
    };
    check(ok(&ta) && ok(&tb), "proofs under two keys both verify");
    check(ta != tb, "proofs under two keys differ");
}
