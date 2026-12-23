// NONOS Operating System (AGPL-3.0-or-later)
//! The net.sockets statuses of the socket2 of NONOS (vendor/socket2-shim
//! status.rs), which `spawn_proof` and tokio reach sockets through: a bind
//! the chosen network refuses (15) is EACCES, as std reports it, and every
//! other status is the raw OS error of the errno abi/services.toml names.

use crate::net_consts_tests::section;
use crate::net_status::consts::OP_BIND;
use crate::net_status::status::status_error;
use crate::os_error_tests::number;
use crate::socket2_status::error;
use std::io::ErrorKind;

#[test]
fn a_refused_bind_reads_as_std_reads_it() {
    let e = error(15);
    assert_eq!(e.kind(), ErrorKind::PermissionDenied);
    assert_eq!(e.raw_os_error(), status_error(OP_BIND, 15).raw_os_error());
    assert_eq!(e.raw_os_error(), Some(number("EACCES")));
}

#[test]
fn a_bind_of_a_port_in_use_is_never_permission_denied() {
    assert_ne!(error(6).kind(), ErrorKind::PermissionDenied);
    assert_eq!(error(99).kind(), ErrorKind::Other, "an unknown status");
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
        assert_eq!(error(code).raw_os_error(), Some(number(errno)), "{name} ({code}): {errno}");
        seen += 1;
    }
    assert!(seen >= 18, "the ABI names 18 refusals, read {seen}");
    assert_eq!((error(11).kind(), error(11).raw_os_error()), (ErrorKind::Other, None), "11");
}
