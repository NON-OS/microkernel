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
//! A request is read whole by its length; an answer carries its length.

use crate::http::{read, write, Request};

#[test]
fn reads_and_writes() {
    let raw =
        b"POST /v1/chat/completions HTTP/1.1\r\nHost: x\r\ncontent-length: 4\r\n\r\nbodyEXTRA";
    let want = Request {
        method: "POST".into(),
        path: "/v1/chat/completions".into(),
        body: b"body".to_vec(),
    };
    assert_eq!(read(&raw[..]).unwrap(), want);
    let get = read(&b"GET /health HTTP/1.1\r\n\r\n"[..]).unwrap();
    assert_eq!((get.method.as_str(), get.body.len()), ("GET", 0));
    assert!(read(&b"POST / HTTP/1.1\r\nContent-Length: 9\r\n\r\nshort"[..]).is_err());
    assert!(read(&b"GET / HTTP/1.1\r\nHost: x\r\n"[..]).is_err(), "no blank line");
    assert!(read(&b"\r\n"[..]).is_err());
    let mut out = Vec::new();
    write(&mut out, 200, b"{}").unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.starts_with("HTTP/1.1 200 OK\r\n") && text.contains("Content-Length: 2\r\n"));
    assert!(text.ends_with("\r\n\r\n{}"));
}
