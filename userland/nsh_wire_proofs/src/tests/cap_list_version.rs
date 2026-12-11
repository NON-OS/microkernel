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

//! The version byte of the capability list, one test per direction: a version 1
//! list is refused by the reader of this crate, and a version 2 list, up to 64
//! names, is refused by the version 1 reader reproduced here.

use super::auth_ok::list;
use nsh_wire::{names, AuthOk, CapNames, Reader, WireError, CAP_LIST_VERSION, MAX_CAP_NAME};

/// The version 1 list reader: a count of at most 48, then names in shape
/// and in ascending byte order.
fn read_v1(r: &mut Reader<'_>) -> Result<usize, WireError> {
    let count = r.u8()?;
    if usize::from(count) > 48 {
        return Err(WireError::Oversize);
    }
    let mut before: Option<&[u8]> = None;
    for _ in 0..count {
        let name = r.bytes8(1, MAX_CAP_NAME)?;
        names::cap(name)?;
        if before.is_some_and(|b| name <= b) {
            return Err(WireError::Value);
        }
        before = Some(name);
    }
    Ok(usize::from(count))
}

/// The version 1 `AUTH_OK` reader: the id, the timeout, a version 1 list.
fn auth_ok_v1(body: &[u8]) -> Result<usize, WireError> {
    let mut r = Reader::new(body);
    r.array::<16>()?;
    r.u32()?;
    let n = read_v1(&mut r)?;
    r.finish().map(|_| n)
}

fn named(n: usize) -> Vec<Vec<u8>> {
    (0..n).map(|i| format!("C{i:031}").into_bytes()).collect()
}

#[test]
fn a_version_1_list_is_refused_never_misread() {
    for n in 0..=48 {
        let names = named(n);
        let refs: Vec<&[u8]> = names.iter().map(Vec::as_slice).collect();
        let v1 = list(&refs)[1..].to_vec();
        assert_eq!(read_v1(&mut Reader::new(&v1)), Ok(n), "{n}");
        assert_eq!(CapNames::read(&mut Reader::new(&v1)), Err(WireError::BodyVersion), "{n}");
        let body = [&[7u8; 16][..], &600u32.to_le_bytes(), &v1].concat();
        assert_eq!(auth_ok_v1(&body), Ok(n), "{n}");
        assert_eq!(AuthOk::parse(&body), Err(WireError::BodyVersion), "{n}");
    }
}

#[test]
fn a_version_2_list_is_refused_by_a_version_1_reader() {
    for n in 0..=nsh_wire::MAX_CAPS {
        let names = named(n);
        let refs: Vec<&[u8]> = names.iter().map(Vec::as_slice).collect();
        let mut body = vec![0u8; nsh_wire::MAX_AUTH_OK];
        let len = AuthOk::encode(&[7; 16], 600, &refs, &mut body).expect("a version 2 AUTH_OK");
        assert_eq!(body[20], CAP_LIST_VERSION, "{n}");
        assert_eq!(AuthOk::parse(&body[..len]).map(|ok| ok.caps.len()), Ok(n), "{n}");
        assert_eq!(auth_ok_v1(&body[..len]), Err(WireError::Oversize), "{n}");
        let v2 = list(&refs);
        assert_eq!(read_v1(&mut Reader::new(&v2)), Err(WireError::Oversize), "{n}");
    }
}
