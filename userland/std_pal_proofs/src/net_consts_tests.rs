// NONOS Operating System (AGPL-3.0-or-later)
//! The net.sockets and net.dns constants of std (toolchain/nonos-std
//! transport/consts.rs) are those abi/services.toml gives, so the status
//! table the net_status tests hold reads the ops the service sends.

use crate::net_status::consts::*;
use std::io::ErrorKind;

const ABI: &str = include_str!("../../../abi/services.toml");

/// The lines of `[name]`, up to the next table.
pub(crate) fn section(name: &str) -> &'static str {
    let head = format!("\n[{name}]\n");
    ABI.split(head.as_str()).nth(1).expect("section").split("\n[").next().expect("body")
}

/// The number `key = N` or `key = { code = N, .. }` names in `body`.
fn number(body: &str, key: &str) -> i64 {
    let line = body.lines().find(|l| l.split('=').next().is_some_and(|k| k.trim() == key));
    let rest = line.expect(key).splitn(2, '=').nth(1).expect(key).trim();
    let rest = rest.strip_prefix("{ code =").unwrap_or(rest).trim();
    let word: String =
        rest.chars().take_while(|c| c.is_ascii_hexdigit() || "x_".contains(*c)).collect();
    let word = word.replace('_', "");
    match word.strip_prefix("0x") {
        Some(hex) => i64::from_str_radix(hex, 16).expect(key),
        None => word.parse().expect(key),
    }
}

/// The quoted string `key = "..."` names in `body`.
fn text(body: &str, key: &str) -> String {
    let at = body.split(&format!("{key} = \"")).nth(1).expect(key);
    at.split('"').next().expect(key).to_string()
}

/// The `ErrorKind` std gives each errno `abi/services.toml` names
/// (`toolchain/nonos-std` `transport/status.rs`).
pub(crate) fn kind_of(errno: &str) -> ErrorKind {
    match errno {
        "EPROTO" | "EIO" => ErrorKind::Other,
        "EINVAL" | "EBADF" => ErrorKind::InvalidInput,
        "ENFILE" => ErrorKind::QuotaExceeded,
        "EAFNOSUPPORT" | "EPROTONOSUPPORT" => ErrorKind::Unsupported,
        "ENOTCONN" => ErrorKind::NotConnected,
        "EADDRINUSE" => ErrorKind::AddrInUse,
        "ECONNABORTED" => ErrorKind::ConnectionAborted,
        "EPIPE" => ErrorKind::BrokenPipe,
        "ECONNRESET" => ErrorKind::ConnectionReset,
        "EADDRNOTAVAIL" => ErrorKind::AddrNotAvailable,
        "EACCES" => ErrorKind::PermissionDenied,
        "EHOSTUNREACH" => ErrorKind::HostUnreachable,
        "EAGAIN" => ErrorKind::WouldBlock,
        "ECONNREFUSED" => ErrorKind::ConnectionRefused,
        other => panic!("no ErrorKind for {other}"),
    }
}

#[test]
fn std_sends_the_ops_the_abi_names() {
    let ops = section("sockets.ops");
    for (name, op) in [
        ("SOCKET", OP_SOCKET),
        ("BIND", OP_BIND),
        ("LISTEN", OP_LISTEN),
        ("ACCEPT", OP_ACCEPT),
        ("CONNECT", OP_CONNECT),
        ("SEND", OP_SEND),
        ("RECV", OP_RECV),
        ("CLOSE", OP_CLOSE),
        ("CONNECT_HOST", OP_CONNECT_HOST),
        ("POLL", OP_POLL),
        ("PEEK", OP_PEEK),
        ("SHUTDOWN", OP_SHUTDOWN),
    ] {
        assert_eq!(number(ops, name), i64::from(op), "{name}");
    }
}

#[test]
fn std_frames_and_names_the_services_as_the_abi_does() {
    let (sockets, frame) = (section("sockets"), section("sockets.frame"));
    assert_eq!(text(sockets, "service").as_bytes(), SK_NAME);
    assert_eq!(number(sockets, "magic"), i64::from(SK_MAGIC));
    assert_eq!(number(frame, "body_offset"), BODY as i64);
    assert_eq!(number(frame, "max_send"), MAX_PAYLOAD as i64);
    assert_eq!(number(section("sockets.status"), "RX_EMPTY"), i64::from(E_RX_EMPTY));
    let dns = section("dns");
    assert_eq!(text(dns, "service").as_bytes(), DNS_NAME);
    assert_eq!(number(dns, "magic"), i64::from(DNS_MAGIC));
    assert_eq!(number(section("dns.status"), "NOT_DIRECT"), i64::from(DNS_NOT_DIRECT));
    assert_eq!(ERRNO_TIMEDOUT, -110, "ETIMEDOUT of the kernel");
}
