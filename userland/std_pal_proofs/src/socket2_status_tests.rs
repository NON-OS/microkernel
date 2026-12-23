// NONOS Operating System (AGPL-3.0-or-later)
//! The net.sockets statuses of the socket2 of NONOS (vendor/socket2-shim
//! status.rs), which spawn_proof and tokio reach sockets through: a bind
//! the chosen network refuses (15) is PermissionDenied, as std reports it,
//! with a word that fits a bind as well as a name, and every other status
//! reads as the errno abi/services.toml names for it.

use crate::net_consts_tests::section;
use crate::net_status::consts::OP_BIND;
use crate::net_status::status::status_error;
use crate::socket2_status::error;
use std::io::ErrorKind;

#[test]
fn a_refused_bind_reads_as_std_reads_it() {
    let e = error(15);
    assert_eq!(e.kind(), ErrorKind::PermissionDenied);
    assert_eq!(e.kind(), status_error(OP_BIND, 15).kind());
    assert!(e.to_string().contains("chosen network refuses"), "{e}");
}

#[test]
fn a_bind_of_a_port_in_use_is_never_permission_denied() {
    assert_ne!(error(6).kind(), ErrorKind::PermissionDenied);
    assert_eq!(error(99).kind(), ErrorKind::Other, "an unknown status");
}

/// The `ErrorKind` std gives each errno `abi/services.toml` names
/// (`toolchain/nonos-std` `transport/status.rs`).
fn kind_of(errno: &str) -> ErrorKind {
    match errno {
        "EPROTO" => ErrorKind::Other,
        "EINVAL" | "EBADF" => ErrorKind::InvalidInput,
        "ENFILE" => ErrorKind::QuotaExceeded,
        "EAFNOSUPPORT" | "EPROTONOSUPPORT" => ErrorKind::Unsupported,
        "ENOTCONN" => ErrorKind::NotConnected,
        "EADDRNOTAVAIL" => ErrorKind::AddrNotAvailable,
        "EACCES" => ErrorKind::PermissionDenied,
        "EHOSTUNREACH" => ErrorKind::HostUnreachable,
        "EAGAIN" => ErrorKind::WouldBlock,
        "ECONNREFUSED" => ErrorKind::ConnectionRefused,
        other => panic!("no ErrorKind for {other}"),
    }
}

/// Every status the ABI names reads as its errno does; `NO_TRANSPORT`, which
/// the table meets without its op, reads as a connect does.
#[test]
fn every_status_reads_as_the_abi_names_it() {
    let mut seen = 0;
    for line in section("sockets.status").lines() {
        let Some((name, rest)) = line.split_once("= { code =") else { continue };
        let name = name.trim();
        let digits: String = rest.trim().chars().take_while(char::is_ascii_digit).collect();
        let code: u16 = digits.parse().expect(name);
        let Some(at) =
            rest.split("errno = \"").nth(1).or_else(|| rest.split("CONNECT = \"").nth(1))
        else {
            continue;
        };
        let errno = at.split('"').next().expect(name);
        assert_eq!(error(code).kind(), kind_of(errno), "{name} ({code}): {errno}");
        seen += 1;
    }
    assert!(seen >= 18, "the ABI names 18 refusals, read {seen}");
    assert_eq!(error(11).kind(), ErrorKind::Other, "11 is unassigned: EPROTO");
}
