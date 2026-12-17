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

//! The beacon API paths settle asks a beacon host for.

use alloc::string::String;

/// Updates asked for at once; each is about 57 KiB.
const UPDATES_ASKED: u64 = 16;

pub const FINALITY: &str = "/eth/v1/beacon/light_client/finality_update";

pub fn bootstrap(checkpoint: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut path = String::from("/eth/v1/beacon/light_client/bootstrap/0x");
    for b in checkpoint {
        for n in [b >> 4, b & 15] {
            path.push(char::from(HEX.get(usize::from(n)).copied().unwrap_or(b'0')));
        }
    }
    path
}

pub fn updates(from_period: u64) -> String {
    alloc::format!(
        "/eth/v1/beacon/light_client/updates?start_period={from_period}&count={UPDATES_ASKED}"
    )
}
