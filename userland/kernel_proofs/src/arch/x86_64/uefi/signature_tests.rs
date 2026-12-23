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

//! `parse_signature_lists` (signature/parse_core.rs, as it ships) on lists
//! whose header data runs to their end, past it, or past the buffer: a list
//! is taken only when its header data lies inside it.

use super::signature::parse_signature_lists;
use super::UefiError;

/// One list: a type GUID, then its size, header size and signature size,
/// the header data, and each entry as an owner GUID and its bytes.
fn list(header: &[u8], sig_size: u32, entries: &[&[u8]], size: Option<u32>) -> Vec<u8> {
    let body: usize = entries.iter().map(|e| 16 + e.len()).sum();
    let size = size.unwrap_or((28 + header.len() + body) as u32);
    let mut out = vec![0x11u8; 16];
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&(header.len() as u32).to_le_bytes());
    out.extend_from_slice(&sig_size.to_le_bytes());
    out.extend_from_slice(header);
    for e in entries {
        out.extend_from_slice(&[0x22u8; 16]);
        out.extend_from_slice(e);
    }
    out
}

fn refused_at(r: Result<Vec<super::signature::SignatureList>, UefiError>, at: usize) -> bool {
    matches!(r, Err(UefiError::SignatureListParseError { offset }) if offset == at)
}

#[test]
fn header_data_to_the_end_of_the_list_is_taken() {
    let got = parse_signature_lists(&list(&[7; 12], 48, &[], None)).expect("a list of header data");
    assert_eq!(
        (got.len(), got[0].header_data.as_slice(), got[0].entries.len()),
        (1, &[7u8; 12][..], 0)
    );
}

#[test]
fn header_data_past_the_list_is_refused() {
    // The header claims 40 bytes in a list of 28 + 12: past the list, and
    // past the buffer too.
    let mut b = list(&[7; 12], 48, &[], None);
    b[20..24].copy_from_slice(&40u32.to_le_bytes());
    assert!(refused_at(parse_signature_lists(&b), 0));
}

#[test]
fn header_data_past_the_list_but_inside_the_buffer_is_refused() {
    // A second list follows; the first's header data would run into it.
    let mut b = list(&[7; 4], 48, &[], None);
    b[20..24].copy_from_slice(&8u32.to_le_bytes());
    b.extend_from_slice(&list(&[], 48, &[&[3; 32]], None));
    assert!(refused_at(parse_signature_lists(&b), 0));
}

#[test]
fn entries_after_header_data_are_read_in_place() {
    let b =
        [list(&[9; 4], 48, &[&[1; 32], &[2; 32]], None), list(&[], 20, &[&[5; 4]], None)].concat();
    let got = parse_signature_lists(&b).expect("two lists");
    let data: Vec<Vec<Vec<u8>>> =
        got.iter().map(|l| l.entries.iter().map(|e| e.data.clone()).collect()).collect();
    assert_eq!(data, vec![vec![vec![1; 32], vec![2; 32]], vec![vec![5; 4]]]);
    assert_eq!(got[0].header_data, vec![9; 4]);
}
