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
//! The frame and the model and session bodies at the offsets abi/engine.toml pins.

use super::layout_check::{check, check_bytes, V::*};
use super::samples::*;
use tide_abi::{Frame, Handle, Op, Prefix, PutPrefix, PutSource, Writer};

#[test]
fn frame() {
    let mut buf = [0u8; Frame::SIZE];
    Frame::reply(Op::Poll, -16).put(&mut Writer::new(&mut buf)).unwrap();
    check_bytes(
        "frame_v1",
        &buf,
        &[
            ("magic", N(0x4544_4954)),
            ("version", N(1)),
            ("op", N(6)),
            ("flags", N(1)),
            ("reserved", N(0)),
            ("status", N((-16i32) as u32 as u64)),
        ],
    );
}

#[test]
fn model_calls() {
    let m = open_model();
    check(
        "open_model_v1",
        &m,
        &[
            ("model_sha256", D(d(1))),
            ("fitted_sha256", D(d(2))),
            ("adapter_sha256", D(d(3))),
            ("flags", N(1)),
            ("reserved", N(0)),
        ],
    );
    let i = model_info();
    check(
        "model_info_v1",
        &i,
        &[
            ("handle", N(7)),
            ("n_layers", N(64)),
            ("n_vocab", N(151_936)),
            ("n_ctx_max", N(32_768)),
            ("n_experts", N(128)),
            ("n_experts_used", N(8)),
            ("layer_bytes_max", N(0x1_2345_6789)),
            ("resident_bytes", N(0x2_0000_0001)),
            ("streamed", N(1)),
            ("cpu_class", N(2)),
        ],
    );
    check("handle_v1", &Handle { id: 0xABCD }, &[("id", N(0xABCD))]);
}

#[test]
fn session_calls() {
    check(
        "put_prefix_v1",
        &PutPrefix { model: 3, n_tokens: 9 },
        &[("model", N(3)), ("n_tokens", N(9))],
    );
    check(
        "put_source_v1",
        &PutSource { session: 5, n_tokens: 40 },
        &[("session", N(5)), ("n_tokens", N(40)), ("reserved", N(0))],
    );
    check("prefix_v1", &Prefix { id: d(4), kv_bytes: 77 }, &[("id", D(d(4))), ("kv_bytes", N(77))]);
    check(
        "open_session_v1",
        &open_session(),
        &[
            ("model", N(7)),
            ("draft", N(9)),
            ("priority", N(2)),
            ("mode", N(1)),
            ("seed", N(0xDEAD_BEEF_0BAD_F00D)),
            ("kv_bits", N(4)),
            ("draft_k", N(4)),
            ("prefix", D(d(5))),
        ],
    );
}
