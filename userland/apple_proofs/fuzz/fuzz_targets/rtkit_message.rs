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

//! Any two mailbox words read as RTKit reads them: the parse never panics,
//! a version is only ever agreed inside both ranges, a buffer reply never
//! names a device address past its field or off a page, an OS log reply
//! reads back as its request,
//! and the endpoint map answers for exactly the endpoints it was given.

#![no_main]

use apple_proofs::apple::rtkit::{from_words, mgmt, negotiate, Mgmt, VERSION_MAX, VERSION_MIN};
use apple_proofs::apple::rtkit_endpoints::Endpoints;
use apple_proofs::apple::rtkit_system::{
    buffer_reply, oslog_reply, system, System, IOVA_LIMIT, PAGE,
};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut map = Endpoints::default();
    let mut given = [0u32; 8];
    for w in data.chunks_exact(12) {
        let payload = u64::from_le_bytes(w[..8].try_into().unwrap());
        let second = u32::from_le_bytes(w[8..].try_into().unwrap());
        let Some(m) = from_words(payload, second) else {
            assert!(second > 0xff);
            continue;
        };
        match mgmt(m.payload) {
            Mgmt::Hello { min, max } => {
                if let Some(v) = negotiate(min, max) {
                    assert!(min <= v && v <= max && (VERSION_MIN..=VERSION_MAX).contains(&v));
                }
            }
            Mgmt::EpMap { base, bitmap, .. } => {
                map.add(base, bitmap);
                if let Some(g) = given.get_mut(usize::from(base)) {
                    *g |= bitmap;
                }
            }
            _ => {}
        }
        match system(m) {
            Some(System::BufferRequest { pages, iova }) => {
                if let Some(r) = buffer_reply(m.endpoint, pages, iova) {
                    let at = r.payload & (IOVA_LIMIT - 1);
                    assert_eq!(at, iova);
                    assert!(at % PAGE == 0 && at + u64::from(pages) * PAGE <= IOVA_LIMIT);
                    assert_eq!(system(r), Some(System::BufferRequest { pages, iova }));
                }
            }
            Some(System::OslogBufferRequest { bytes, iova }) => {
                let r = oslog_reply(bytes, iova).expect("a request's own fields always fit");
                assert_eq!(system(r), Some(System::OslogBufferRequest { bytes, iova }));
            }
            _ => {}
        }
    }
    for e in 0..=255u8 {
        assert_eq!(map.has(e), given[usize::from(e / 32)] & (1 << (e % 32)) != 0);
    }
});
