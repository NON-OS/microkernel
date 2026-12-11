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
//! A body of each kind whose fields all differ, so a field read from the
//! wrong offset cannot pass for the right one.

use tide_abi::{
    CpuClass, EndState, KvBits, Mode, ModelInfo, OpenModel, OpenSession, Poll, Priority, Receipt,
    Status, Submit, TokensReply, ALLOW_FITTED,
};

pub fn d(seed: u8) -> [u8; 32] {
    core::array::from_fn(|i| seed.wrapping_add(i as u8 * 7))
}

pub fn open_model() -> OpenModel {
    OpenModel { model_sha256: d(1), fitted_sha256: d(2), adapter_sha256: d(3), flags: ALLOW_FITTED }
}

pub fn model_info() -> ModelInfo {
    ModelInfo {
        handle: 7,
        n_layers: 64,
        n_vocab: 151_936,
        n_ctx_max: 32_768,
        n_experts: 128,
        n_experts_used: 8,
        layer_bytes_max: 0x1_2345_6789,
        resident_bytes: 0x2_0000_0001,
        streamed: true,
        cpu_class: CpuClass::X86V3,
    }
}

pub fn open_session() -> OpenSession {
    OpenSession {
        model: 7,
        draft: 9,
        priority: Priority::Background,
        mode: Mode::Deterministic,
        seed: 0xDEAD_BEEF_0BAD_F00D,
        kv_bits: KvBits::Q4,
        draft_k: 4,
        prefix: d(5),
    }
}

pub fn submit() -> Submit {
    Submit {
        session: 0x1_0000_0002,
        max_new: 512,
        n_input: 3,
        n_stop: 2,
        temperature_16: 45_875,
        top_k: 40,
        top_p_16: 62_259,
    }
}

pub fn poll() -> Poll {
    Poll { session: 0x1_0000_0002, max_tokens: 64, timeout_ms: 250 }
}

pub fn tokens_reply() -> TokensReply {
    TokensReply {
        request: 0x33,
        wave: 0x4_0000_0044,
        state: EndState::Stop,
        n_tokens: 2,
        position: 0x5_0000_0055,
    }
}

pub fn status() -> Status {
    Status {
        waves: 1,
        tokens: 2,
        drafted_accepted: 3,
        bytes_streamed: 4,
        sessions_alive: 5,
        sessions_active: 6,
        sessions_asleep: 7,
        models_open: 8,
        resident_bytes: 9,
        kv_bytes: 10,
    }
}

pub fn receipt() -> Receipt {
    Receipt {
        mode: Mode::Deterministic,
        cpu_class: CpuClass::ArmDot,
        engine_version: 3,
        model_sha256: d(10),
        fitted_sha256: d(11),
        adapter_sha256: d(12),
        draft_sha256: d(13),
        prefix: d(14),
        input_sha256: d(15),
        output_sha256: d(16),
        seed: 0x0102_0304_0506_0708,
        temperature_16: 1,
        top_k: 2,
        top_p_16: 65_536,
        kv_bits: KvBits::Q8,
        n_input: 5,
        n_output: 6,
        start_position: 0x7_0000_0007,
        end_state: EndState::Length,
        draft_k: 4,
    }
}
