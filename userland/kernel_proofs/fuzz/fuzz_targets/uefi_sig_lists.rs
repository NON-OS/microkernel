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

//! Any bytes as a `db` or `dbx` variable, through `parse_signature_lists`
//! of `src/arch/x86_64/uefi/signature/parse_core.rs` as it ships, against
//! an independent walk of UEFI 2.10 section 32.4.1: no input panics; the
//! lists are taken exactly when every list's header data and entries lie
//! inside it and it inside the buffer, each list's header data and entries
//! then the bytes at their places; a malformed list is refused at its own
//! offset.

#![no_main]

extern crate alloc;

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/arch"]
mod arch {
    pub mod x86_64 {
        pub mod uefi {
            #[path = "constants/signatures.rs"]
            pub mod constants;
            pub mod error {
                #[derive(Debug, PartialEq, Eq)]
                pub enum UefiError {
                    SignatureListParseError { offset: usize },
                }
            }
            pub mod types {
                mod guid;
                pub use guid::Guid;
            }
            pub mod signature {
                mod parse_core;
                mod types;
                pub use parse_core::parse_signature_lists;
            }
        }
    }
}

use arch::x86_64::uefi::error::UefiError;
use arch::x86_64::uefi::signature::parse_signature_lists;

/// Each list as (type, header data, entries of (owner, data)), or the
/// offset of the first list that is malformed.
type Lists = Vec<(Vec<u8>, Vec<u8>, Vec<(Vec<u8>, Vec<u8>)>)>;

fn word(b: &[u8], at: usize) -> usize {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as usize
}

fn walk(b: &[u8]) -> Result<Lists, usize> {
    if !b.is_empty() && b.len() < 28 {
        return Err(0);
    }
    let (mut out, mut at) = (Vec::new(), 0usize);
    while b.len() - at >= 28 {
        let (size, head, sig) = (word(b, at + 16), word(b, at + 20), word(b, at + 24));
        if size < 28 || sig < 16 || size > b.len() - at || head > size - 28 {
            return Err(at);
        }
        let header = b[at + 28..at + 28 + head].to_vec();
        let (start, room) = (at + 28 + head, size - 28 - head);
        let count = if sig > 16 { room / sig } else { 0 };
        let entries = (0..count)
            .map(|i| start + i * sig)
            .map(|e| (b[e..e + 16].to_vec(), b[e + 16..e + sig].to_vec()))
            .collect();
        out.push((b[at..at + 16].to_vec(), header, entries));
        at += size;
    }
    Ok(out)
}

fuzz_target!(|data: &[u8]| {
    let got = parse_signature_lists(data).map(|lists| {
        let lists = lists.into_iter().map(|l| {
            let entries = l.entries.into_iter().map(|e| (e.owner.to_bytes().to_vec(), e.data));
            (l.signature_type.to_bytes().to_vec(), l.header_data, entries.collect())
        });
        lists.collect::<Lists>()
    });
    let want = walk(data).map_err(|offset| UefiError::SignatureListParseError { offset });
    assert_eq!(got, want, "the lists of {} bytes", data.len());
});
