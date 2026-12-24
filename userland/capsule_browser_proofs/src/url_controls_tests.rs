// NONOS Operating System (AGPL-3.0-or-later)
//! Control bytes in an address (NKA-2026-101): for every byte from 0 to
//! 0xFF placed in the address of a page, in the path or the query, the request
//! the browser builds has exactly one request line, of three fields, and
//! the same header lines; tabs and newlines are removed as the URL
//! Standard removes them, other controls are percent-encoded, and a
//! control in the host refuses the address.

use crate::browser::http::request::{build, build_keep_alive, Dest};
use crate::browser::url::{parse, request_target};

/// The lines of a request up to its blank line.
fn head_lines(req: &str) -> Vec<&str> {
    req.split("\r\n").take_while(|l| !l.is_empty()).collect()
}

#[test]
fn every_byte_in_a_path_or_query_leaves_one_request_line() {
    let plain_req = build(
        &parse("http://example.com/a?b=c").expect("an address"),
        None,
        Some("sid=1"),
        Dest::Document,
    );
    let plain = head_lines(&plain_req);
    for b in 0u8..=0xFF {
        let c = char::from(b);
        for at in [
            format!("http://example.com/a{c}b?q=1"),
            format!("http://example.com/a?b={c}GET /x HTTP/1.1"),
        ] {
            let Some(url) = parse(&at) else { continue };
            let target = request_target(&url);
            assert!(!target.bytes().any(|x| x <= b' ' || x == 0x7F), "{b:#x}: {target:?}");
            for req in [
                build(&url, None, Some("sid=1"), Dest::Image),
                build_keep_alive(&url, Some("sid=1"), Dest::Font),
            ] {
                let lines = head_lines(&req);
                let crlf = req.matches("\r\n").count();
                assert_eq!(
                    (req.matches('\r').count(), req.matches('\n').count()),
                    (crlf, crlf),
                    "{b:#x}"
                );
                assert_eq!(lines[0].split(' ').count(), 3, "{b:#x}: {:?}", lines[0]);
                assert_eq!(lines.len(), plain.len(), "{b:#x}: {lines:?}");
                assert_eq!(req.matches("HTTP/1.1\r\n").count(), 1, "{b:#x}");
            }
        }
    }
}

#[test]
fn tabs_and_newlines_are_removed_and_other_controls_encoded() {
    let path = |s: &str| parse(s).map(|u| u.path);
    assert_eq!(path("http://h/a\nb\r\tc").as_deref(), Some("/abc"));
    assert_eq!(path("http://h/a\u{1}b c\u{7f}").as_deref(), Some("/a%01b%20c%7F"));
    assert_eq!(path("http://h/?q=x\r\nHost: evil").as_deref(), Some("/?q=xHost:%20evil"));
    assert_eq!(path("http://h/caf\u{e9}").as_deref(), Some("/caf\u{e9}"), "non-ASCII is kept");
}

#[test]
fn a_control_in_the_host_refuses_the_address() {
    for b in (0u8..=b' ').chain([0x7F]) {
        if !matches!(b, b'\t' | b'\n' | b'\r') {
            assert!(parse(&format!("http://exa{}mple.com/", char::from(b))).is_none(), "{b:#x}");
        }
    }
    assert_eq!(parse("http://exa\nmple.com/").map(|u| u.host).as_deref(), Some("example.com"));
}
