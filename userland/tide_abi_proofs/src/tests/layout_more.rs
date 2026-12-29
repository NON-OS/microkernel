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
//! The request, status and receipt bodies at the offsets abi/engine.toml pins.

use super::layout_check::{check, V::*};
use super::samples::*;
use tide_abi::Receipt;

#[test]
fn request_calls() {
    check(
        "submit_v1",
        &submit(),
        &[
            ("session", N(0x1_0000_0002)),
            ("max_new", N(512)),
            ("n_input", N(3)),
            ("n_stop", N(2)),
            ("temperature_16", N(45_875)),
            ("top_k", N(40)),
            ("top_p_16", N(62_259)),
        ],
    );
    check(
        "poll_v1",
        &poll(),
        &[("session", N(0x1_0000_0002)), ("max_tokens", N(64)), ("timeout_ms", N(250))],
    );
    check(
        "tokens_v1",
        &tokens_reply(),
        &[
            ("request", N(0x33)),
            ("wave", N(0x4_0000_0044)),
            ("state", N(2)),
            ("n_tokens", N(2)),
            ("position", N(0x5_0000_0055)),
        ],
    );
}

#[test]
fn status_counters() {
    let names = [
        "waves",
        "tokens",
        "drafted_accepted",
        "bytes_streamed",
        "sessions_alive",
        "sessions_active",
        "sessions_asleep",
        "models_open",
        "resident_bytes",
        "kv_bytes",
    ];
    let expect: Vec<_> = names.iter().enumerate().map(|(i, n)| (*n, N(i as u64 + 1))).collect();
    check("status_v1", &status(), &expect);
}

#[test]
fn receipt_fields() {
    let r = receipt();
    check(
        "receipt_v1",
        &r,
        &[
            ("format", N(1)),
            ("mode", N(1)),
            ("cpu_class", N(17)),
            ("engine_version", N(3)),
            ("model_sha256", D(d(10))),
            ("fitted_sha256", D(d(11))),
            ("adapter_sha256", D(d(12))),
            ("draft_sha256", D(d(13))),
            ("prefix", D(d(14))),
            ("input_sha256", D(d(15))),
            ("output_sha256", D(d(16))),
            ("seed", N(0x0102_0304_0506_0708)),
            ("temperature_16", N(1)),
            ("top_k", N(2)),
            ("top_p_16", N(65_536)),
            ("kv_bits", N(8)),
            ("n_input", N(5)),
            ("n_output", N(6)),
            ("start_position", N(0x7_0000_0007)),
            ("end_state", N(1)),
            ("draft_k", N(4)),
            ("digest", D(r.digest())),
        ],
    );
    assert_eq!(Receipt::SEALED, 288);
}

#[test]
fn text_calls() {
    use tide_abi::{Ids, Text, TextTokens};
    check(
        "text_v1",
        &Text { model: 3, chat: 1, n_bytes: 11 },
        &[("model", N(3)), ("chat", N(1)), ("n_bytes", N(11)), ("reserved", N(0))],
    );
    check(
        "text_tokens_v1",
        &TextTokens { n_tokens: 9, n_stop: 2 },
        &[("n_tokens", N(9)), ("n_stop", N(2))],
    );
    check("ids_v1", &Ids { model: 3, n_tokens: 9 }, &[("model", N(3)), ("n_tokens", N(9))]);
}

#[test]
fn a_text_call_with_another_chat_value_or_reserved_word_is_refused() {
    use tide_abi::{Body, Reader, Text};
    let mut bytes = super::layout_check::encoded(&Text { model: 3, chat: 1, n_bytes: 0 });
    assert!(Text::get(&mut Reader::new(&bytes)).is_ok());
    bytes[4] = 2;
    assert!(Text::get(&mut Reader::new(&bytes)).is_err(), "chat is 0 or 1");
    bytes[4] = 1;
    bytes[12] = 1;
    assert!(Text::get(&mut Reader::new(&bytes)).is_err(), "reserved is 0");
}
