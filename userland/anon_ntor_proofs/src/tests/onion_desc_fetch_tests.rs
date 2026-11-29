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

//! The HSDir request for a descriptor, and how its answer is read.

use super::{blinded, DESC};

#[test]
fn the_hsdir_request_names_the_blinded_key_unpadded() {
    use crate::onion::fetch::request;
    assert_eq!(
        request(&blinded()),
        b"GET /tor/hs/3/A6EHv/POEL4dcN0Y50vAmWfk1jCbpQ1fHdyGZBJVMbg HTTP/1.0\r\n\r\n".to_vec()
    );
}

#[test]
fn the_hsdir_answer_is_read_by_status() {
    use crate::onion::fetch::{body, Answer};
    let mut ok = b"HTTP/1.0 200 OK\r\nContent-Type: text/plain\r\n\r\n".to_vec();
    ok.extend_from_slice(DESC);
    assert_eq!(body(&ok), Ok(DESC));
    assert_eq!(body(b"HTTP/1.0 404 Not found\r\n\r\n"), Err(Answer::NotFound));
    assert_eq!(body(b"HTTP/1.0 400 Bad request\r\n\r\n"), Err(Answer::Refused));
    assert_eq!(body(b"HTTP/1.0 200 OK\r\n"), Err(Answer::Partial));
    assert_eq!(body(b"HTTP/1.0 200 OK\r\n\r\n"), Err(Answer::Refused), "an empty body");
    let mut huge = b"HTTP/1.0 200 OK\r\n\r\n".to_vec();
    huge.resize(huge.len() + 50_001, b'x');
    assert_eq!(body(&huge), Err(Answer::Refused));
    assert_eq!(body(&[b'x'; 5000]), Err(Answer::Refused), "headers that never end");
}
