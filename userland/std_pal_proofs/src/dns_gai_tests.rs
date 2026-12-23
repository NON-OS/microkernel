// NONOS Operating System (AGPL-3.0-or-later)
//! A net.dns status is the error std on Linux makes of the getaddrinfo
//! failure the C library reads it as (toolchain/nonos-std transport/gai.rs):
//! Uncategorized, in the words `gai_strerror` of the host gives the EAI
//! code `abi/services.toml` names for the status in either table, and
//! `EAI_FAIL` for a code neither names. A lookup net.dns never answered is
//! `EAI_AGAIN`.

use crate::net_consts_tests::section;
use crate::net_status::gai::reached;
// The path std reaches it by, through status.rs.
use crate::net_status::status::dns_error;
use std::ffi::{c_char, c_int, CStr};
use std::io::{self, ErrorKind};

extern "C" {
    fn gai_strerror(code: c_int) -> *const c_char;
}

/// The EAI codes of glibc on the host.
const EAI: [(&str, c_int); 3] = [("EAI_NONAME", -2), ("EAI_AGAIN", -3), ("EAI_FAIL", -4)];

/// What std on Linux says of a getaddrinfo failure `name` (`cvt_gai`).
fn linux_says(name: &str) -> String {
    let code = EAI.iter().find(|(n, _)| *n == name).expect(name).1;
    // SAFETY: gai_strerror returns a static NUL-terminated string for any code.
    let words = unsafe { CStr::from_ptr(gai_strerror(code)) }.to_string_lossy();
    format!("failed to lookup address information: {words}")
}

/// The EAI name each code of `[table]` names.
fn eai(table: &str) -> Vec<(u16, String)> {
    let codes = section(table).lines().filter_map(|l| {
        let rest = l.split_once("{ code =")?.1;
        let code = rest.trim().split([',', ' ', '}']).next()?.parse().ok()?;
        let name = rest.split("eai = \"").nth(1)?.split('"').next()?;
        Some((code, name.to_string()))
    });
    codes.collect()
}

#[test]
fn every_status_is_the_getaddrinfo_failure_the_abi_names() {
    let (legacy, core) = (eai("dns.status"), eai("dns.core_status"));
    assert!(legacy.len() >= 9 && core.len() >= 9, "read {} and {}", legacy.len(), core.len());
    for code in 1..=40u16 {
        let named: Vec<&String> =
            legacy.iter().chain(&core).filter(|(c, _)| *c == code).map(|(_, n)| n).collect();
        let name = named.first().map_or("EAI_FAIL", |n| n.as_str());
        assert!(named.iter().all(|n| *n == name), "{code} differs between the tables");
        let e = dns_error(code);
        assert_eq!((e.kind(), e.raw_os_error()), (ErrorKind::Uncategorized, None), "{code}");
        assert_eq!(e.to_string(), linux_says(name), "{code} is {name}");
    }
}

#[test]
fn a_lookup_never_answered_is_eai_again() {
    let asked: io::Result<u16> = Err(io::Error::other("net service unavailable"));
    let e = reached(asked).expect_err("unanswered");
    assert_eq!((e.kind(), e.to_string()), (ErrorKind::Uncategorized, linux_says("EAI_AGAIN")));
    assert_eq!(reached::<u16>(Ok(7)).ok(), Some(7), "an answer is kept");
}
