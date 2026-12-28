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

//! A content tar's reply read as a part (install/http/part.rs): a 200 from
//! its start, a 206 only from the byte held and to the last, and no byte
//! past the whole. resume.rs adds the parts across broken streams.

/* part.rs's own parents, so its `super::super::http_reply` is found. */
mod install;

use install::http::part::part;

fn reply(head: &str, body: &[u8]) -> Vec<u8> {
    [head.as_bytes(), b"\r\n\r\n", body].concat()
}

#[test]
fn a_200_that_stops_short_is_a_part_from_byte_0_of_its_length() {
    let p = part(reply("HTTP/1.1 200 OK\r\nContent-Length: 10", b"abcd"), 0).unwrap();
    assert_eq!((p.from, p.total, &p.bytes[..]), (0, 10, &b"abcd"[..]));
}

#[test]
fn a_206_from_the_byte_held_to_the_last_is_added() {
    let head = "HTTP/1.1 206 Partial Content\r\nContent-Length: 6\r\nContent-Range: bytes 4-9/10";
    let p = part(reply(head, b"efghij"), 4).unwrap();
    assert_eq!((p.from, p.total, &p.bytes[..]), (4, 10, &b"efghij"[..]));
}

#[test]
fn a_206_from_another_byte_or_short_of_the_end_is_nothing() {
    let off = "HTTP/1.1 206 x\r\nContent-Length: 6\r\nContent-Range: bytes 3-8/10";
    assert!(part(reply(off, b"defghi"), 4).is_none());
    assert!(part(reply(off, b"defghi"), 3).is_none());
    let bad = "HTTP/1.1 206 x\r\nContent-Range: bytes 4-9/*";
    assert!(part(reply(bad, b"efghij"), 4).is_none());
}

#[test]
fn any_other_status_or_a_200_with_no_length_is_nothing() {
    assert!(part(reply("HTTP/1.1 404 Not Found\r\nContent-Length: 2", b"no"), 0).is_none());
    assert!(part(reply("HTTP/1.1 200 OK", b"abc"), 0).is_none());
    assert!(part(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n".to_vec(), 0).is_none());
}

#[test]
fn no_byte_past_the_whole_is_kept() {
    let p = part(reply("HTTP/1.1 200 OK\r\nContent-Length: 3", b"abcXYZ"), 0).unwrap();
    assert_eq!(&p.bytes[..], b"abc");
    let head = "HTTP/1.1 206 x\r\nContent-Range: bytes 8-9/10";
    assert_eq!(&part(reply(head, b"ijKL"), 8).unwrap().bytes[..], b"ij");
}

mod asks {
    //! The asks of resume_loop.rs against a scripted mirror: how many go
    //! out, and what comes of them.

    use super::install::http::resume_loop::{whole_by, RESUMES};
    use super::reply;

    /// The whole, the byte each ask started from, and what each ask from
    /// byte 0 was told.
    type Run = (Option<Vec<u8>>, Vec<usize>, Vec<Option<Vec<u8>>>);

    /// Runs the loop over `replies`, one per ask (None past the end).
    fn run(replies: Vec<Option<Vec<u8>>>) -> Run {
        let (mut froms, mut told) = (Vec::new(), Vec::new());
        let mut left = replies.into_iter();
        let got = whole_by(
            1 << 20,
            |from| {
                froms.push(from);
                left.next().flatten()
            },
            |r| told.push(r.map(<[u8]>::to_vec)),
        );
        (got, froms, told)
    }

    #[test]
    fn a_file_the_mirror_does_not_have_is_asked_for_once() {
        for status in ["404 Not Found", "410 Gone"] {
            let gone = reply(&format!("HTTP/1.1 {status}\r\nContent-Length: 9"), b"not here!");
            let (got, froms, told) = run(vec![Some(gone.clone()); RESUMES + 1]);
            assert_eq!((got, froms), (None, vec![0]), "{status}");
            assert_eq!(told, vec![Some(gone)], "the 404 is what gone.rs is told");
        }
    }

    #[test]
    fn absence_said_after_a_broken_first_ask_also_ends_it() {
        let gone = reply("HTTP/1.1 404 Not Found\r\nContent-Length: 0", b"");
        let (got, froms, told) = run(vec![None, Some(gone.clone()), Some(gone)]);
        assert_eq!((got, froms, told.len()), (None, vec![0, 0], 2));
    }

    #[test]
    fn a_mirror_that_gives_nothing_is_asked_again_as_before() {
        let (got, froms, told) = run(vec![None; RESUMES + 1]);
        assert_eq!(got, None);
        assert_eq!(froms, vec![0; RESUMES + 1]);
        assert_eq!(told.len(), RESUMES + 1);
    }

    #[test]
    fn an_error_that_is_not_absence_is_asked_again() {
        let busy = reply("HTTP/1.1 503 Busy\r\nContent-Length: 0", b"");
        let whole = reply("HTTP/1.1 200 OK\r\nContent-Length: 4", b"abcd");
        let (got, froms, _) = run(vec![Some(busy), Some(whole)]);
        assert_eq!((got.as_deref(), froms), (Some(&b"abcd"[..]), vec![0, 0]));
    }

    #[test]
    fn a_reply_that_stops_short_is_finished_from_the_byte_held() {
        let short = reply("HTTP/1.1 200 OK\r\nContent-Length: 6", b"abc");
        let rest =
            reply("HTTP/1.1 206 x\r\nContent-Length: 3\r\nContent-Range: bytes 3-5/6", b"def");
        let (got, froms, told) = run(vec![Some(short), Some(rest)]);
        assert_eq!((got.as_deref(), froms), (Some(&b"abcdef"[..]), vec![0, 3]));
        assert_eq!(told.len(), 1, "only an ask from byte 0 can say a file is not there");
    }

    #[test]
    fn a_reply_larger_than_the_limit_is_refused() {
        let big = reply("HTTP/1.1 200 OK\r\nContent-Length: 2000000", b"ab");
        let (got, froms, _) = run(vec![Some(big)]);
        assert_eq!((got, froms), (None, vec![0]));
    }
}
