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

//! Any bytes as a receipt, and as a receipt bundle, the way a peer or the
//! disk hands them over. Nothing panics. Every link and attachment handed out
//! lies inside the bytes; a receipt read writes back to exactly the bytes it
//! was read from, and a bundle read writes back to one that reads the same.
//! The first byte picks a frame written well formed around the rest, each
//! link body as long as the next input byte says, so mutations reach the
//! body readers behind the header and the link heads.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_receipt::{header_bytes, link_head, split, split_attachments, Bundle, Receipt, LINKS};

fn inside(outer: &[u8], inner: &[u8]) -> bool {
    let (lo, at) = (outer.as_ptr() as usize, inner.as_ptr() as usize);
    inner.is_empty() || (at >= lo && at + inner.len() <= lo + outer.len())
}

fn framed(rest: &[u8]) -> Vec<u8> {
    let mut out = header_bytes().to_vec();
    let (mut lens, mut body) = rest.split_at(rest.len().min(LINKS.len()));
    for link in LINKS {
        let want = usize::from(lens.first().copied().unwrap_or(0)).min(body.len());
        lens = lens.get(1..).unwrap_or_default();
        let Ok(head) = link_head(link, want) else { return out };
        out.extend_from_slice(&head);
        out.extend_from_slice(&body[..want]);
        body = &body[want..];
    }
    out.extend_from_slice(body);
    out
}

fn read(bytes: &[u8]) {
    if let Ok(f) = split(bytes) {
        assert!(inside(bytes, f.header) && inside(bytes, f.rest));
        assert!(f.links.iter().all(|l| inside(bytes, l.head) && inside(bytes, l.body)));
        if let Ok(raws) = split_attachments(f.rest) {
            assert!(raws.iter().all(|r| inside(f.rest, r.body)));
        }
    }
    if let Ok(r) = Receipt::decode(bytes) {
        let again = r.encode().expect("a receipt read does not write");
        assert_eq!(again, bytes, "a receipt that writes back other bytes");
    }
    if let Ok((b, chain)) = Bundle::decode(bytes) {
        let again = b.encode().expect("a bundle read does not write");
        let (b2, chain2) = Bundle::decode(&again).expect("a bundle written does not read");
        assert_eq!(b, b2, "a bundle that reads back other than it was");
        assert_eq!(chain, chain2, "a bundle whose receipt chains other bytes");
    }
}

fuzz_target!(|data: &[u8]| {
    read(data);
    if let Some((&mode, rest)) = data.split_first() {
        if mode & 1 != 0 {
            read(&framed(rest));
        }
    }
});
