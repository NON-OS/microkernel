//! The text of a target and the forms it may take.
//!
//! Accepted: `http://A.B.C.D[:porta][/percorso]`, `A.B.C.D:porta`, `A.B.C.D`. The address is a
//! strict dotted-decimal IPv4 address: no leading zeros, no octal, hex or single-number forms.
//!
//! Refused, each for a stated reason:
//! - whitespace or control characters anywhere, a leading '-', '%', '@' and '\' (NRT-2026-013 and
//!   the URL forms that parsers disagree on);
//! - `https`: this probe has no TLS;
//! - host names: on NONOS a name lookup goes to net.dns in the clear (toolchain/nonos-std, N-8), so
//!   this probe takes addresses only and never resolves a name;
//! - IPv6: the NONOS userland stack is IPv4 only.

use std::net::Ipv4Addr;

use crate::errors::{Errore, Esito};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bersaglio {
    pub testo: String,
    pub indirizzo: Ipv4Addr,
    pub porta: u16,
    pub percorso: String,
}

/// None if the raw text is acceptable, otherwise the reason. The same rules as
/// nonos_recon_core.scope.testo_target_valido.
pub fn testo_non_valido(t: &str) -> Option<&'static str> {
    if t.is_empty() {
        return Some("empty target");
    }
    if t.chars()
        .any(|c| c.is_whitespace() || c.is_control() || c == '\u{2028}' || c == '\u{2029}')
    {
        return Some("contains whitespace or a control character");
    }
    if t.starts_with('-') {
        return Some("a target cannot start with '-': it looks like an option");
    }
    if t.contains('%') {
        return Some("'%' is not allowed in a target (IPv6 zone or percent-encoding)");
    }
    None
}

pub fn ipv4_rigoroso(s: &str) -> Option<Ipv4Addr> {
    let parti: Vec<&str> = s.split('.').collect();
    if parti.len() != 4 {
        return None;
    }
    let mut ottetti = [0u8; 4];
    for (i, p) in parti.iter().enumerate() {
        if p.is_empty() || p.len() > 3 || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        if p.len() > 1 && p.starts_with('0') {
            return None;
        }
        ottetti[i] = p.parse::<u8>().ok()?;
    }
    Some(Ipv4Addr::from(ottetti))
}

fn porta(s: &str) -> Option<u16> {
    if s.is_empty() || s.len() > 5 || !s.bytes().all(|b| b.is_ascii_digit()) || s.starts_with('0') {
        return None;
    }
    match s.parse::<u32>() {
        Ok(n) if (1..=65_535).contains(&n) => Some(n as u16),
        _ => None,
    }
}

pub fn leggi(testo: &str) -> Esito<Bersaglio> {
    let rifiuta = |m: &str| Errore::Uso(format!("target {testo:?} refused: {m}"));
    if let Some(m) = testo_non_valido(testo) {
        return Err(rifiuta(m));
    }
    if testo.contains('@') || testo.contains('\\') {
        return Err(rifiuta("'@' and '\\' are not allowed in a target"));
    }
    let minuscolo = testo.to_ascii_lowercase();
    if minuscolo.starts_with("https://") {
        return Err(rifiuta("https is not supported: this probe has no TLS"));
    }
    let resto = match minuscolo.find("://") {
        Some(_) if !minuscolo.starts_with("http://") => {
            return Err(rifiuta("only the http scheme is accepted"));
        }
        Some(_) => &testo["http://".len()..],
        None => testo,
    };
    let (autorita, percorso) = match resto.find('/') {
        Some(i) => (&resto[..i], &resto[i..]),
        None => (resto, "/"),
    };
    if percorso.contains('#') {
        return Err(rifiuta("a fragment is not sent to a server"));
    }
    if autorita.starts_with('[') {
        return Err(rifiuta(
            "IPv6 is not supported: the NONOS userland stack is IPv4 only",
        ));
    }
    let (host, porta_testo) = match autorita.rsplit_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (autorita, None),
    };
    let indirizzo = match ipv4_rigoroso(host) {
        Some(a) => a,
        None if host.bytes().any(|b| b.is_ascii_alphabetic()) => {
            return Err(rifiuta(
                "host names are not resolved by this probe: give the address (on NONOS a lookup goes out in the clear)",
            ));
        }
        None => return Err(rifiuta("the host is not a dotted-decimal IPv4 address")),
    };
    let porta = match porta_testo {
        Some(p) => {
            porta(p).ok_or_else(|| rifiuta("the port must be a decimal number from 1 to 65535"))?
        }
        None => 80,
    };
    Ok(Bersaglio {
        testo: testo.to_string(),
        indirizzo,
        porta,
        percorso: percorso.to_string(),
    })
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn forme_ammesse() {
        let b = leggi("http://127.0.0.1:8080/a/b?x=1").unwrap();
        assert_eq!(
            (b.indirizzo, b.porta, b.percorso.as_str()),
            (Ipv4Addr::LOCALHOST, 8080, "/a/b?x=1")
        );
        let b = leggi("127.0.0.1:81").unwrap();
        assert_eq!((b.porta, b.percorso.as_str()), (81, "/"));
        assert_eq!(leggi("127.0.0.1").unwrap().porta, 80);
        assert_eq!(leggi("HTTP://127.0.0.1").unwrap().porta, 80);
    }

    #[test]
    fn forme_rifiutate() {
        for t in [
            "",
            "127.0.0.1\nexample.com",
            "127.0.0.1 ",
            "-127.0.0.1",
            "http://127.0.0.1%2f",
            "http://user@127.0.0.1/",
            "http://127.0.0.1\\@evil",
            "https://127.0.0.1/",
            "ftp://127.0.0.1/",
            "http://[::1]:80/",
            "localhost",
            "http://example.com/",
            "127.000.0.1",
            "0x7f.0.0.1",
            "2130706433",
            "127.1",
            "127.0.0.1:0",
            "127.0.0.1:65536",
            "127.0.0.1:080",
            "127.0.0.1:+80",
            "http://127.0.0.1/#frammento",
            "127.0.0.1\u{2028}",
        ] {
            assert!(leggi(t).is_err(), "{t:?} should be refused");
        }
    }
}
