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
//! The replay call of the jury, a record head for a model, and its verdict, at
//! the offsets abi/engine.toml pins; a call for no model and a verdict whose
//! fields disagree are refused.

use super::layout_check::{check_bytes, encoded, V::*};
use super::records::head;
use tide_abi::{Body, Reader, ReplayCall, ReplayVerdict, WireError};

#[test]
fn the_jury_call_and_its_verdict() {
    let call = ReplayCall { model: 3, head: head() };
    let bytes = encoded(&call);
    check_bytes(
        "replay_v1",
        &bytes,
        &[("model", N(3)), ("record", Bytes(head().bytes().to_vec()))],
    );
    assert_eq!(ReplayCall::get(&mut Reader::new(&bytes)), Ok(call));
    assert_eq!(call.tails(), [7, 6]);
    let mut zero = bytes.clone();
    zero[..8].fill(0);
    assert_eq!(ReplayCall::get(&mut Reader::new(&zero)).err(), Some(WireError::BadValue));
    for (matched, first, tokens) in [(true, 6, 6), (false, 2, 6), (false, 0, 6)] {
        let v = ReplayVerdict { matched, first_diverging: first, tokens };
        let b = encoded(&v);
        let fields = [
            ("matched", N(matched as u64)),
            ("first_diverging", N(first as u64)),
            ("tokens", N(tokens as u64)),
            ("reserved", N(0)),
        ];
        check_bytes("replay_verdict_v1", &b, &fields);
        assert_eq!(ReplayVerdict::get(&mut Reader::new(&b)), Ok(v));
    }
    for words in [[1u32, 2, 6, 0], [0, 6, 6, 0], [0, 7, 6, 0], [2, 6, 6, 0], [1, 6, 6, 1]] {
        let b: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        assert_eq!(
            ReplayVerdict::get(&mut Reader::new(&b)).err(),
            Some(WireError::BadValue),
            "{words:?}"
        );
    }
}
