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
//! The terminal's side of RELEASE: the request reads back as the keyring
//! parses it, a reply is taken only whole and only with fields that keep
//! to their rules, and the header and request carrying the token are built
//! as RFC 7617 spells them.

use nonos_gitcred::client::{
    authorized, basic, release_request, released, HDR_LEN, RELEASE_REPLY_MAX,
};
use nonos_gitcred::field::{TOKEN_MAX, USER_MAX};
use nonos_gitcred::wire::{self, E_CONSENT, E_INVAL, OP_CRED_RELEASE};

fn reply(seq: u32, status: i32, user: &[u8], token: &[u8]) -> Vec<u8> {
    let mut r = Vec::new();
    r.extend_from_slice(&seq.to_le_bytes());
    r.extend_from_slice(&status.to_le_bytes());
    if status == 0 {
        wire::put_short(&mut r, user).unwrap();
        wire::put_long(&mut r, token).unwrap();
    }
    r
}

fn header_of(user: &[u8], token: &[u8]) -> Vec<u8> {
    let r = released(&reply(7, 0, user, token), 7).expect("released");
    basic(&r).bytes().to_vec()
}

#[test]
fn the_request_reads_back_as_the_keyring_parses_it() {
    let req = release_request(7, 4242, b"https", b"github.com", b"/NON-OS/microkernel.git")
        .expect("fits");
    assert_eq!(&req[..4], &7u32.to_le_bytes());
    assert_eq!(&req[4..6], &OP_CRED_RELEASE.to_le_bytes());
    assert_eq!(&req[6..8], &[0, 0]);
    let (pid, body) = wire::caller(&req[HDR_LEN..]).unwrap();
    assert_eq!(pid, 4242);
    assert_eq!(
        wire::parse_release(body),
        Some((&b"https"[..], &b"github.com"[..], &b"/NON-OS/microkernel.git"[..]))
    );
    // A host past a u8 length, or a path past a u16 one, is not sent cut.
    assert!(release_request(1, 1, b"https", &[b'a'; 256], b"/").is_none());
    assert!(release_request(1, 1, b"https", b"h", &vec![b'p'; 65_536]).is_none());
    assert!(release_request(1, 1, b"https", &[b'a'; 255], &vec![b'p'; 65_535]).is_some());
}

#[test]
fn a_reply_is_taken_whole_for_its_own_request_and_a_refusal_keeps_its_status() {
    let ok = reply(7, 0, b"ada", b"ghp_TESTONLY");
    assert_eq!(released(&ok, 7).ok().map(|r| r.user().to_vec()), Some(b"ada".to_vec()));
    assert_eq!(released(&ok, 8).err(), Some(E_INVAL), "another request's reply");
    for n in 0..ok.len() {
        assert_eq!(released(&ok[..n], 7).err(), Some(E_INVAL), "cut at {n}");
    }
    let mut longer = ok.clone();
    longer.push(0);
    assert_eq!(released(&longer, 7).err(), Some(E_INVAL));
    assert_eq!(released(&reply(7, E_CONSENT, b"", b""), 7).err(), Some(E_CONSENT));
    assert_eq!(released(&reply(7, -13, b"", b""), 7).err(), Some(-13));
}

#[test]
fn a_reply_whose_user_or_token_could_break_the_header_is_refused() {
    for (user, token) in [
        (&b"a:b"[..], &b"tok"[..]),
        (b"ada", b"tok\r\nX-Evil: 1"),
        (b"ada", b"tok en"),
        (b"ada\n", b"tok"),
        (b"", b"tok"),
        (b"ada", b""),
        (b"ada", &[0x80u8, 0x41][..]),
    ] {
        assert_eq!(released(&reply(7, 0, user, token), 7).err(), Some(E_INVAL), "{user:?}");
    }
    let user = vec![b'u'; USER_MAX];
    let token = vec![b't'; TOKEN_MAX];
    let max = reply(7, 0, &user, &token);
    assert_eq!(max.len(), RELEASE_REPLY_MAX);
    assert!(released(&max, 7).is_ok());
    assert!(released(&reply(7, 0, &[b'u'; USER_MAX + 1], &token), 7).is_err());
    assert!(released(&reply(7, 0, &user, &[b't'; TOKEN_MAX + 1]), 7).is_err());
}

#[test]
fn the_header_is_basic_base64_of_user_colon_token_at_each_padding() {
    // Each value from Python's base64.b64encode of the same bytes.
    assert_eq!(header_of(b"ada", b"t"), b"Authorization: Basic YWRhOnQ=\r\n");
    assert_eq!(header_of(b"ada", b"to"), b"Authorization: Basic YWRhOnRv\r\n");
    assert_eq!(header_of(b"ada", b"tok"), b"Authorization: Basic YWRhOnRvaw==\r\n");
    assert_eq!(
        header_of(b"x-access-token", b"ghp_TESTONLY0123456789"),
        &b"Authorization: Basic eC1hY2Nlc3MtdG9rZW46Z2hwX1RFU1RPTkxZMDEyMzQ1Njc4OQ==\r\n"[..]
    );
}

#[test]
fn the_header_goes_after_the_request_line_once_and_never_beside_another() {
    let header = {
        let r = released(&reply(7, 0, b"ada", b"tok"), 7).expect("released");
        basic(&r)
    };
    let get = b"GET /r.git/info/refs?service=git-receive-pack HTTP/1.1\r\nHost: h\r\n\r\n";
    let sent = authorized(get, &header).expect("authorized");
    assert_eq!(
        sent.bytes(),
        &b"GET /r.git/info/refs?service=git-receive-pack HTTP/1.1\r\nAuthorization: Basic YWRhOnRvaw==\r\nHost: h\r\n\r\n"[..]
    );
    // Already named, in any case: refused, so a token is never sent twice.
    for named in [&b"authorization: x\r\n"[..], b"AUTHORIZATION:x\r\n"] {
        let mut req = b"GET / HTTP/1.1\r\n".to_vec();
        req.extend_from_slice(named);
        req.extend_from_slice(b"Host: h\r\n\r\n");
        assert!(authorized(&req, &header).is_none());
    }
    // The word in a body is no header.
    let post = b"POST / HTTP/1.1\r\nHost: h\r\nContent-Length: 15\r\n\r\nAuthorization: x";
    assert!(authorized(post, &header).is_some());
    // No request line: nothing to put it after.
    assert!(authorized(b"GET / HTTP/1.1", &header).is_none());
}
