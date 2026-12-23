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

//! The two parsers of kernel setup over any bytes: the saved record
//! (setup/saved.rs) on a machine with and without a TPM, and the record the
//! kernel is handed (handoff/types/setup.rs). Never a panic; whatever is
//! taken encodes back to the bytes it came from and holds only values of the
//! table; with a TPM, nothing is taken that its seal does not cover.

#![no_main]

use boot_proofs::handoff::types::setup::{Choices, LIMITS};
use boot_proofs::setup::saved::{load, Keeper, Loaded, BODY, LEN, SEALED_LEN};
use libfuzzer_sys::fuzz_target;

/// A TPM whose seal is the last byte of the body, repeated, so the fuzzer
/// can reach what lies behind it.
struct Tpm(bool);

impl Keeper for Tpm {
    fn has_tpm(&self) -> bool {
        self.0
    }
    fn seal(&mut self, data: &[u8; SEALED_LEN]) -> Option<[u8; 32]> {
        Some([data[SEALED_LEN - 1]; 32])
    }
    fn counter(&mut self) -> Option<u64> {
        Some(7)
    }
    fn begin(&mut self) -> Option<u64> {
        None
    }
    fn next(&mut self) -> Option<u64> {
        None
    }
    fn marked(&mut self) -> bool {
        true
    }
    fn mark(&mut self) {}
}

fn in_table(c: &Choices) {
    assert!(c.bytes().iter().zip(LIMITS).all(|(v, limit)| *v < limit));
}

fuzz_target!(|data: &[u8]| {
    if let Ok(c) = Choices::decode(data) {
        in_table(&c);
        assert_eq!(c.encode(), data);
    }
    for tpm in [false, true] {
        if let Loaded::Kept { settings, sealed } = load(&mut Tpm(tpm), Some(data)) {
            in_table(&settings.choices);
            assert_eq!(data[9..12], [settings.dma as u8, settings.by_menu as u8, 0]);
            assert_eq!((data.len(), sealed), (LEN, tpm));
            assert_eq!(settings.choices.encode(), data[20..BODY]);
            let number = u64::from_le_bytes(data[12..20].try_into().unwrap());
            assert!(if tpm { number == 7 || number == 8 } else { number == 0 });
        }
    }
});
