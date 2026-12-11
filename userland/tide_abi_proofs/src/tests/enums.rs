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
//! Every enumeration and constant the codec knows is the one the TOML pins,
//! and the TOML defines no value the codec lacks.

use crate::spec;
use tide_abi::{CpuClass, EndState, KvBits, Mode, Op, Priority, MAGIC, MAX_FRAME_BYTES, VERSION};

fn same(section: &str, codec: &[u64]) {
    let toml: Vec<u64> = spec::numbers(section).into_iter().map(|(_, v)| v).collect();
    assert_eq!(toml, codec, "[{section}]");
}

#[test]
fn tables_agree() {
    same("ops", &Op::ALL.iter().map(|o| *o as u64).collect::<Vec<_>>());
    same("priority", &Priority::ALL.iter().map(|v| *v as u64).collect::<Vec<_>>());
    same("mode", &Mode::ALL.iter().map(|v| *v as u64).collect::<Vec<_>>());
    same("cpu_class", &CpuClass::ALL.iter().map(|v| *v as u64).collect::<Vec<_>>());
    same("kv_bits", &KvBits::ALL.iter().map(|v| *v as u64).collect::<Vec<_>>());
    same("tokens_v1.state", &EndState::ALL.iter().map(|v| *v as u64).collect::<Vec<_>>());
    same("frame_v1.flags", &[1]);
    same("open_model_v1.flags", &[tide_abi::ALLOW_FITTED as u64]);
}

#[test]
fn top_level_constants() {
    assert_eq!(spec::number("", "version"), VERSION as u64);
    assert_eq!(spec::number("", "max_frame_bytes"), MAX_FRAME_BYTES as u64);
    assert_eq!(spec::number("", "draft_k_max"), 16);
    assert_eq!(spec::number("", "source_tokens_max"), tide_abi::SOURCE_TOKENS_MAX as u64);
    assert_eq!(&MAGIC.to_le_bytes(), b"TIDE");
}

#[test]
fn unknown_values_are_refused() {
    assert!(Priority::from_u32(3).is_err());
    assert!(Mode::from_u32(2).is_err());
    assert!(CpuClass::from_u32(6).is_err());
    assert!(KvBits::from_u32(2).is_err());
    assert!(EndState::from_u32(5).is_err());
    assert_eq!(Op::from_u16(0), None);
    assert_eq!(Op::from_u16(16), None);
}
