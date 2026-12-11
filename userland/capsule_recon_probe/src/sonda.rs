//! One HTTP/1.1 GET to a checked address, and what came back.
//!
//! The probe sends a single request with `Connection: close` and reads at most 256 KiB. It reports
//! what httpx reports for a probe: the status, the response time, the Server, Content-Type and
//! Location headers, the body length and SHA-256, the page title, and the technologies the
//! headers and the page name (`tecnologie`). A chunked body is decoded; a body longer than the
//! read limit is marked truncated and its hash covers what was read.
//!
//! It never follows a redirect: a Location is reported, not fetched, so the probe never reaches
//! an address the scope check did not see (NRT-2026-007).
//!
//! Time. Each target has TEMPO_MASSIMO for its connect and another for its answer. Reading
//! stops as soon as the answer is complete by its own framing (Content-Length, chunked, or a
//! status that has no body), so a server that keeps the connection open costs nothing; each
//! read waits only for what is left of the time of the target. A target whose answer is not in by
//! then fails on its own and the run goes on, so the audit log still gets its closing record.

use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, SocketAddrV4, TcpStream};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use crate::bersaglio::Bersaglio;
use nonos_user_agent::TOOL;

pub const TEMPO_MASSIMO: Duration = Duration::from_secs(10);
const RISPOSTA_MASSIMA: usize = 256 * 1024;
const VALORE_MASSIMO: usize = 200;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Risposta {
    pub stato: u16,
    pub server: Option<String>,
    pub tipo: Option<String>,
    pub location: Option<String>,
    pub titolo: Option<String>,
    pub tecnologie: Vec<String>,
    /// Length of the body as decoded, of what was read.
    pub lunghezza: usize,
    pub sha256: String,
    /// The response was longer than the read limit.
    pub troncata: bool,
    pub ms: u64,
}

/// Printable text only: control characters, which could forge lines in a terminal or a log,
/// become spaces, and the result is trimmed and cut to `massimo` characters.
fn ripulisci(s: &str, massimo: usize) -> String {
    let pulito: String = s
        .chars()
        .map(|c| {
            if c.is_control() || c == '\u{2028}' || c == '\u{2029}' {
                ' '
            } else {
                c
            }
        })
        .collect();
    pulito
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(massimo)
        .collect()
}

fn connetti(indirizzo: SocketAddr) -> std::io::Result<TcpStream> {
    match TcpStream::connect_timeout(&indirizzo, TEMPO_MASSIMO) {
        Err(e) if e.kind() == std::io::ErrorKind::Unsupported => TcpStream::connect(indirizzo),
        altro => altro,
    }
}

pub fn sonda(b: &Bersaglio) -> Result<Risposta, String> {
    let indirizzo = SocketAddr::V4(SocketAddrV4::new(b.indirizzo, b.porta));
    let inizio = Instant::now();
    let mut s = connetti(indirizzo).map_err(|e| format!("connect {indirizzo}: {e}"))?;
    // The request waits at most this long to be sent; leggi_entro bounds the answer.
    let _ = s.set_write_timeout(Some(TEMPO_MASSIMO));
    let host = if b.porta == 80 {
        b.indirizzo.to_string()
    } else {
        format!("{}:{}", b.indirizzo, b.porta)
    };
    let richiesta = format!(
        "GET {} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: {TOOL}\r\nAccept: */*\r\n\
         Accept-Encoding: identity\r\nConnection: close\r\n\r\n",
        b.percorso
    );
    s.write_all(richiesta.as_bytes())
        .map_err(|e| format!("send to {indirizzo}: {e}"))?;
    let (dati, troncata) = leggi_entro(&mut s, Instant::now() + TEMPO_MASSIMO)
        .map_err(|e| format!("read from {indirizzo}: {e}"))?;
    let mut r = leggi_risposta(&dati)?;
    r.troncata |= troncata;
    r.ms = inizio.elapsed().as_millis() as u64;
    Ok(r)
}

/// Read an answer until it is complete, the peer closes, the read limit is reached or `fine`
/// passes. Returns the bytes and whether the answer may be cut short: past the limit, or out of
/// time with a header but no framing to say where the body ends. Out of time with no complete
/// header is an error.
fn leggi_entro(s: &mut TcpStream, fine: Instant) -> Result<(Vec<u8>, bool), String> {
    let mut dati = Vec::new();
    let mut blocco = [0u8; 16 * 1024];
    loop {
        if completa(&dati) {
            return Ok((dati, false));
        }
        let resto = fine.saturating_duration_since(Instant::now());
        if resto.is_zero() {
            return fuori_tempo(dati);
        }
        let _ = s.set_read_timeout(Some(resto));
        let n = match s.read(&mut blocco) {
            Ok(0) => return Ok((dati, false)),
            Ok(n) => n,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return fuori_tempo(dati);
            }
            Err(e) => return Err(e.to_string()),
        };
        let spazio = RISPOSTA_MASSIMA - dati.len();
        if n >= spazio {
            dati.extend_from_slice(&blocco[..spazio]);
            return Ok((dati, n > spazio || !completa_o_chiusa(s)));
        }
        dati.extend_from_slice(&blocco[..n]);
    }
}

/// At the read limit: whether the answer ended exactly there.
fn completa_o_chiusa(s: &mut TcpStream) -> bool {
    let _ = s.set_read_timeout(Some(Duration::from_millis(200)));
    matches!(s.read(&mut [0u8; 1]), Ok(0))
}

fn fuori_tempo(dati: Vec<u8>) -> Result<(Vec<u8>, bool), String> {
    if testa(&dati).is_some() {
        Ok((dati, true))
    } else {
        Err(format!(
            "no complete answer within {}s",
            TEMPO_MASSIMO.as_secs()
        ))
    }
}

/// The answer without the interim 1xx answers before it (103 Early Hints, for one), which a
/// server may send ahead of the final answer. Each is a status line and headers, no body.
fn finale(mut dati: &[u8]) -> &[u8] {
    while dati.starts_with(b"HTTP/1.") && dati.get(9) == Some(&b'1') {
        match testa(dati) {
            Some(fine) => dati = &dati[fine + 4..],
            None => break,
        }
    }
    dati
}

/// The end of the header block, if it has arrived.
fn testa(dati: &[u8]) -> Option<usize> {
    dati.windows(4).position(|w| w == b"\r\n\r\n")
}

/// Whether `dati` holds a whole answer by its own framing. An answer framed by the close of the
/// connection is never complete here: only the close ends it.
fn completa(dati: &[u8]) -> bool {
    let dati = finale(dati);
    let Some(fine) = testa(dati) else {
        return false;
    };
    let testo = String::from_utf8_lossy(&dati[..fine]);
    let mut righe = testo.split("\r\n");
    let stato = righe
        .next()
        .and_then(|r| r.split(' ').nth(1))
        .and_then(|c| c.parse::<u16>().ok())
        .unwrap_or(0);
    if (100..200).contains(&stato) {
        // An interim answer still being read: the final one comes after it.
        return false;
    }
    if stato == 204 || stato == 304 {
        return true;
    }
    let mut lunghezza = None;
    for r in righe {
        let Some((nome, valore)) = r.split_once(':') else {
            continue;
        };
        let nome = nome.trim().to_ascii_lowercase();
        let valore = valore.trim();
        if nome == "transfer-encoding" && valore.to_ascii_lowercase().contains("chunked") {
            return dechunk(&dati[fine + 4..]).1;
        }
        if nome == "content-length" {
            lunghezza = valore.parse::<usize>().ok();
        }
    }
    lunghezza.is_some_and(|n| dati.len() - (fine + 4) >= n)
}

/// A chunked body, decoded as far as the bytes go. Returns the body and whether it was complete.
fn dechunk(mut dati: &[u8]) -> (Vec<u8>, bool) {
    let mut corpo = Vec::new();
    loop {
        let Some(fine) = dati.windows(2).position(|w| w == b"\r\n") else {
            return (corpo, false);
        };
        let riga = String::from_utf8_lossy(&dati[..fine]);
        let esadecimale = riga.split(';').next().unwrap_or("").trim();
        let Ok(n) = usize::from_str_radix(esadecimale, 16) else {
            return (corpo, false);
        };
        dati = &dati[fine + 2..];
        if n == 0 {
            return (corpo, true);
        }
        if dati.len() < n {
            corpo.extend_from_slice(dati);
            return (corpo, false);
        }
        corpo.extend_from_slice(&dati[..n]);
        dati = dati.get(n + 2..).unwrap_or(&[]);
    }
}

/// The content of the page `<meta name="generator">`, if it has one.
fn generatore(basso: &str, html: &str) -> Option<String> {
    let mut da = 0;
    while let Some(i) = basso[da..].find("<meta") {
        let inizio = da + i;
        let fine = basso[inizio..]
            .find('>')
            .map_or(basso.len(), |f| inizio + f);
        let tag = &basso[inizio..fine];
        if tag.contains("name=\"generator\"") || tag.contains("name='generator'") {
            let k = tag.find("content=")? + "content=".len();
            let virgoletta = tag[k..].chars().next()?;
            if virgoletta != '"' && virgoletta != '\'' {
                return None;
            }
            let resto = &html[inizio + k + 1..fine];
            let chiusa = resto.find(virgoletta).unwrap_or(resto.len());
            return Some(ripulisci(&resto[..chiusa], VALORE_MASSIMO));
        }
        da = fine;
    }
    None
}

/// Name and version of each product token in a Server-style header, skipping the comments in
/// parentheses: "nginx/1.24.0 (Ubuntu)" -> ["nginx 1.24.0"], "SimpleHTTP/0.6 Python/3.13.18" ->
/// ["SimpleHTTP 0.6", "Python 3.13.18"].
fn prodotti(valore: &str) -> Vec<String> {
    let mut fuori = Vec::new();
    let mut profondita = 0usize;
    for parola in valore.split_whitespace() {
        let aperte = parola.matches('(').count();
        let chiuse = parola.matches(')').count();
        if profondita == 0 && aperte == 0 {
            fuori.push(match parola.split_once('/') {
                Some((n, v)) if !n.is_empty() && !v.is_empty() => format!("{n} {v}"),
                _ => parola.to_string(),
            });
        }
        profondita = (profondita + aperte).saturating_sub(chiuse);
    }
    fuori
}

/// Technologies named by the headers and the page. Each rule reads a fact the server sends;
/// nothing is guessed from timing or from probing other paths.
fn tecnologie(intestazioni: &[(String, String)], basso: &str, html: &str) -> Vec<String> {
    let mut t: Vec<String> = Vec::new();
    for (nome, valore) in intestazioni {
        match nome.as_str() {
            "server" | "x-powered-by" => t.extend(prodotti(valore)),
            "x-aspnet-version" => t.push(format!("ASP.NET {valore}")),
            "x-generator" if !valore.is_empty() => t.push(valore.clone()),
            "set-cookie" => {
                let cookie = valore
                    .split('=')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_ascii_lowercase();
                let da_cookie = match cookie.as_str() {
                    "phpsessid" => Some("PHP"),
                    "jsessionid" => Some("Java"),
                    "asp.net_sessionid" => Some("ASP.NET"),
                    "laravel_session" => Some("Laravel"),
                    "csrftoken" | "sessionid" => Some("Django"),
                    "connect.sid" => Some("Express"),
                    "_rails_session" => Some("Ruby on Rails"),
                    _ => None,
                };
                if let Some(x) = da_cookie {
                    t.push(x.to_string());
                }
            }
            _ => {}
        }
    }
    if let Some(g) = generatore(basso, html) {
        if !g.is_empty() {
            t.push(g);
        }
    }
    for (segno, nome) in [
        ("/wp-content/", "WordPress"),
        ("/wp-includes/", "WordPress"),
        ("__next_data__", "Next.js"),
        ("ng-version=", "Angular"),
        ("data-reactroot", "React"),
        ("/_nuxt/", "Nuxt.js"),
        ("drupal-settings-json", "Drupal"),
    ] {
        if basso.contains(segno) {
            t.push(nome.to_string());
        }
    }
    let mut visti = std::collections::BTreeSet::new();
    t.retain(|x| visti.insert(x.to_ascii_lowercase()));
    // A bare name is dropped when the same product is also named with its version.
    let con_versione: Vec<String> = t
        .iter()
        .filter(|x| x.contains(' '))
        .map(|x| x.to_ascii_lowercase())
        .collect();
    t.retain(|x| {
        x.contains(' ')
            || !con_versione
                .iter()
                .any(|v| v.starts_with(&format!("{} ", x.to_ascii_lowercase())))
    });
    t
}

pub fn leggi_risposta(dati: &[u8]) -> Result<Risposta, String> {
    let dati = finale(dati);
    let fine_testa = testa(dati).ok_or("no complete HTTP header in the response")?;
    let testa = String::from_utf8_lossy(&dati[..fine_testa]);
    let grezzo = &dati[fine_testa + 4..];
    let mut righe = testa.split("\r\n");
    let prima = righe.next().unwrap_or_default();
    let mut parti = prima.splitn(3, ' ');
    let versione = parti.next().unwrap_or_default();
    if !versione.starts_with("HTTP/1.") {
        return Err(format!(
            "not an HTTP/1.x status line: {:?}",
            ripulisci(prima, 80)
        ));
    }
    let stato = parti
        .next()
        .filter(|c| c.len() == 3 && c.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|c| c.parse::<u16>().ok())
        .ok_or_else(|| format!("bad status code in {:?}", ripulisci(prima, 80)))?;

    let intestazioni: Vec<(String, String)> = righe
        .filter_map(|r| r.split_once(':'))
        .map(|(n, v)| (n.trim().to_ascii_lowercase(), ripulisci(v, VALORE_MASSIMO)))
        .collect();
    let valore = |n: &str| {
        intestazioni
            .iter()
            .find(|(k, _)| k == n)
            .map(|(_, v)| v.clone())
    };

    let chunked =
        valore("transfer-encoding").is_some_and(|v| v.to_ascii_lowercase().contains("chunked"));
    let (corpo, troncata) = if chunked {
        let (c, completo) = dechunk(grezzo);
        (c, !completo)
    } else if let Some(n) = valore("content-length").and_then(|v| v.parse::<usize>().ok()) {
        (grezzo[..grezzo.len().min(n)].to_vec(), grezzo.len() < n)
    } else {
        (grezzo.to_vec(), false)
    };

    let html = String::from_utf8_lossy(&corpo);
    let basso = html.to_ascii_lowercase();
    let mut titolo = None;
    if let Some(i) = basso.find("<title") {
        if let Some(apertura) = basso[i..].find('>') {
            let inizio = i + apertura + 1;
            let fine = basso[inizio..]
                .find("</title")
                .map_or(html.len(), |f| inizio + f);
            let t = ripulisci(&html[inizio..fine], VALORE_MASSIMO);
            if !t.is_empty() {
                titolo = Some(t);
            }
        }
    }
    Ok(Risposta {
        stato,
        server: valore("server"),
        tipo: valore("content-type"),
        location: valore("location"),
        titolo,
        tecnologie: tecnologie(&intestazioni, &basso, &html),
        lunghezza: corpo.len(),
        sha256: Sha256::digest(&corpo)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
        troncata,
        ms: 0,
    })
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn completa_secondo_la_cornice() {
        assert!(!completa(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n"));
        assert!(!completa(
            b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nabcd"
        ));
        assert!(completa(
            b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nabcde"
        ));
        assert!(completa(b"HTTP/1.1 200 OK\r\ncontent-length:0\r\n\r\n"));
        assert!(!completa(
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n"
        ));
        assert!(completa(
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n0\r\n\r\n"
        ));
        assert!(completa(
            b"HTTP/1.1 304 Not Modified\r\nContent-Length: 99\r\n\r\n"
        ));
        assert!(completa(b"HTTP/1.1 204 No Content\r\n\r\n"));
        // Framed only by the close of the connection: never complete before it.
        assert!(!completa(b"HTTP/1.0 200 OK\r\nServer: x\r\n\r\nbody"));
    }

    #[test]
    fn risposte_provvisorie_saltate() {
        let interim = b"HTTP/1.1 103 Early Hints\r\nLink: </s.css>\r\n\r\n";
        assert!(
            !completa(interim),
            "an interim answer alone is not the answer"
        );
        let mut tutto = interim.to_vec();
        tutto.extend_from_slice(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
        assert!(completa(&tutto));
        let r = leggi_risposta(&tutto).unwrap();
        assert_eq!(r.stato, 200);
        assert_eq!(r.lunghezza, 2);
    }

    #[test]
    fn risposta_letta() {
        let r = leggi_risposta(
            b"HTTP/1.1 301 Moved\r\nServer: lab\r\nLocation: http://10.9.9.9/\r\nContent-Type: text/html\r\n\r\n\
              <html><head><TITLE>Una\npagina\x1b[31m</title></head></html>",
        )
        .unwrap();
        assert_eq!(r.stato, 301);
        assert_eq!(r.server.as_deref(), Some("lab"));
        assert_eq!(r.location.as_deref(), Some("http://10.9.9.9/"));
        assert_eq!(r.titolo.as_deref(), Some("Una pagina [31m"));
    }

    #[test]
    fn corpo_chunked_e_lunghezza() {
        let r = leggi_risposta(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\n<tit\r\n10;x=1\r\nle>A</title>xyzw\r\n0\r\n\r\n")
            .unwrap();
        assert_eq!(r.titolo.as_deref(), Some("A"));
        assert_eq!(r.lunghezza, 20);
        assert!(!r.troncata);
        let r = leggi_risposta(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nabcdef").unwrap();
        assert_eq!(r.lunghezza, 3);
        assert_eq!(
            r.sha256,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let r = leggi_risposta(b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nabc").unwrap();
        assert!(r.troncata);
    }

    #[test]
    fn tecnologie_dai_fatti() {
        let r = leggi_risposta(
            b"HTTP/1.1 200 OK\r\nServer: nginx/1.24.0 (Ubuntu)\r\nX-Powered-By: PHP/8.3.1\r\n\
              Set-Cookie: PHPSESSID=abc; path=/\r\n\r\n\
              <meta name=\"generator\" content=\"WordPress 6.6\"><link href=\"/wp-content/x.css\">",
        )
        .unwrap();
        assert_eq!(
            r.tecnologie,
            vec!["nginx 1.24.0", "PHP 8.3.1", "WordPress 6.6"]
        );
    }

    #[test]
    fn risposte_rifiutate() {
        assert!(leggi_risposta(b"HTTP/1.1 200 OK\r\n").is_err());
        assert!(leggi_risposta(b"SSH-2.0-OpenSSH\r\n\r\n").is_err());
        assert!(leggi_risposta(b"HTTP/1.1 2000 OK\r\n\r\n").is_err());
    }
}
