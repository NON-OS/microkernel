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

//! The Spec ID bank table bounds, at their edges, and every BootError code
//! (NKA-2026-060): a mutant that moved a bound or an offset now fails here.

use super::log_build::{header, SHA256};
use crate::authenticode::PeError;
use crate::gate::BootError;
use crate::record::RecordError;
use crate::tcg::{replay, LogError, MAX_ALGS, MAX_DIGEST};

/// `count` banks, SHA-256 among them, every other a distinct algorithm.
fn banks(count: usize, other_size: u16) -> Vec<(u16, u16)> {
    let mut out = vec![(SHA256, 32)];
    out.extend((0..count - 1).map(|i| (0x0100 + i as u16, other_size)));
    out
}

#[test]
fn exactly_max_algs_banks_are_read_and_one_more_is_refused() {
    assert!(replay(&header(&banks(MAX_ALGS, 32))).is_ok());
    assert_eq!(replay(&header(&banks(MAX_ALGS + 1, 32))).err(), Some(LogError::TooManyBanks));
}

#[test]
fn a_digest_of_max_digest_bytes_is_read_and_one_byte_more_is_refused() {
    let size = MAX_DIGEST as u16;
    assert!(replay(&header(&banks(2, size))).is_ok());
    assert_eq!(replay(&header(&banks(2, size + 1))).err(), Some(LogError::UnknownBank));
}

#[test]
fn every_boot_error_has_its_own_code_and_each_family_its_offset() {
    assert_eq!(BootError::PcrMismatch.code(), 1);
    assert_eq!(BootError::NoApplication.code(), 2);
    assert_eq!(BootError::Trailer.code(), 3);
    assert_eq!(BootError::Path.code(), 4);
    assert_eq!(BootError::Root.code(), 5);
    assert_eq!(BootError::Log(LogError::TooManyBanks).code(), 100 + LogError::TooManyBanks.code());
    assert_eq!(BootError::Record(RecordError::Length).code(), 200 + RecordError::Length.code());
    assert_eq!(BootError::Image(PeError::Truncated).code(), 300 + PeError::Truncated.code());
    assert_eq!(BootError::Proof(7).code(), 407);
    let logs = [
        LogError::Truncated,
        LogError::NotCryptoAgile,
        LogError::NoSha256Bank,
        LogError::TooManyBanks,
        LogError::UnknownBank,
        LogError::MissingSha256,
        LogError::EventTooLarge,
        LogError::TooManyEvents,
        LogError::TooLarge,
    ];
    for (i, e) in logs.iter().enumerate() {
        assert_eq!(e.code(), i as u32 + 1, "{e:?}");
    }
}
