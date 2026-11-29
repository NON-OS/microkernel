//! The hash-chained audit log, in the format nonos_recon_core.audit writes and verifies.
//!
//! Each line is the canonical JSON (sorted keys, no spaces, UTF-8) of
//! {"prec": <previous hash>, "corpo": <record>, "hash": sha256(prec + "\n" + canonical(corpo))}.
//! The anchor `<log>.ancora` holds "<lines> <last hash>". Before every append the whole log is
//! verified against its anchor; a log that fails stops the run (NRT-2026-005).
//!
//! Locking. On Unix the log is held with an exclusive file lock for the read and the append. The
//! NONOS VFS has no locks (toolchain/nonos-std: "locks unsupported"), so there the probe takes a
//! lock file `<log>.blocco` created with create_new instead. vfs checks and creates that file in
//! one request (O_EXCL), so of two runs started at the same instant exactly one gets the lock. A
//! lock file left by a run that died stops later runs until someone removes it; the message names
//! the file.
//!
//! Durability. A sync the platform reports as unsupported is not an error; any other failure is.

use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::data::Data;
use crate::errors::{Errore, Esito};

pub const GENESI: &str = "0000000000000000000000000000000000000000000000000000000000000000";
const MASSIMO_REGISTRO: u64 = 64 << 20;

fn guasto(m: impl Into<String>) -> Errore {
    Errore::Fallito(m.into())
}

pub fn canonico(v: &Value) -> Vec<u8> {
    // serde_json's map is ordered by key bytes, the order Python's sort_keys gives for these keys.
    serde_json::to_vec(v).expect("a JSON value always serialises")
}

fn hash(prec: &str, corpo: &Value) -> String {
    let mut h = Sha256::new();
    h.update(prec.as_bytes());
    h.update(b"\n");
    h.update(canonico(corpo));
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn percorso_con(registro: &Path, suffisso: &str) -> PathBuf {
    let mut s = registro.as_os_str().to_os_string();
    s.push(suffisso);
    PathBuf::from(s)
}

/// (lines, last hash) of a log whose chain is intact, or the reason it is not.
fn catena(contenuto: &[u8]) -> Result<(u64, String), String> {
    let mut prec = GENESI.to_string();
    let mut n = 0u64;
    for grezza in contenuto.split(|b| *b == b'\n') {
        if grezza.is_empty() {
            continue;
        }
        n += 1;
        let riga: Value =
            serde_json::from_slice(grezza).map_err(|_| format!("line {n}: unreadable"))?;
        let (corpo, h, p) = match (riga.get("corpo"), riga.get("hash"), riga.get("prec")) {
            (Some(c @ Value::Object(_)), Some(Value::String(h)), Some(Value::String(p))) => {
                (c, h, p)
            }
            _ => return Err(format!("line {n}: unreadable")),
        };
        if *p != prec {
            return Err(format!("line {n}: the chain breaks here"));
        }
        if hash(&prec, corpo) != *h {
            return Err(format!("line {n}: content altered"));
        }
        prec = h.clone();
    }
    Ok((n, prec))
}

fn leggi_ancora(registro: &Path) -> Esito<Option<(u64, String)>> {
    let p = percorso_con(registro, ".ancora");
    let testo = match std::fs::read_to_string(&p) {
        Ok(t) => t,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(guasto(format!("audit anchor unreadable: {e}"))),
    };
    let parti: Vec<&str> = testo.split_whitespace().collect();
    match parti.as_slice() {
        [n, h] if n.bytes().all(|b| b.is_ascii_digit()) && h.len() == 64 => {
            let n = n
                .parse()
                .map_err(|_| guasto(format!("audit anchor malformed: {}", p.display())))?;
            Ok(Some((n, h.to_string())))
        }
        _ => Err(guasto(format!("audit anchor malformed: {}", p.display()))),
    }
}

/// Ok(lines, last hash) if the log matches its anchor.
fn confronta(registro: &Path, contenuto: &[u8]) -> Esito<(u64, String)> {
    let (n, ultimo) = catena(contenuto).map_err(|m| {
        guasto(format!(
            "audit log {} is not intact: {m}",
            registro.display()
        ))
    })?;
    match leggi_ancora(registro)? {
        None if n == 0 => Ok((0, GENESI.to_string())),
        None => Err(guasto(format!(
            "audit log {}: anchor missing, the log cannot be verified to its end",
            registro.display()
        ))),
        Some((an, ah)) if an == n && ah == ultimo => Ok((n, ultimo)),
        Some((an, _)) => Err(guasto(format!(
            "audit log {}: the anchor says {an} lines, the log has {n}: it was shortened, rewritten or extended \
             outside this program",
            registro.display()
        ))),
    }
}

fn sincronizza(f: &File) -> Esito<()> {
    match f.sync_all() {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::Unsupported => Ok(()),
        Err(e) => Err(guasto(format!("audit sync failed: {e}"))),
    }
}

fn scrivi_ancora(registro: &Path, n: u64, ultimo: &str) -> Esito<()> {
    let ancora = percorso_con(registro, ".ancora");
    let sale = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = percorso_con(registro, &format!(".ancora.{}.{sale}", std::process::id()));
    let scrivi = || -> std::io::Result<()> {
        let mut f = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(format!("{n} {ultimo}\n").as_bytes())?;
        sincronizza(&f).map_err(|e| std::io::Error::other(e.to_string()))?;
        std::fs::rename(&tmp, &ancora)
    };
    scrivi().map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        guasto(format!("audit anchor not written: {e}"))
    })
}

enum Blocco {
    File,
    Segnaposto(PathBuf),
}

fn blocca(f: &File, registro: &Path) -> Esito<Blocco> {
    match f.lock() {
        Ok(()) => Ok(Blocco::File),
        Err(e) if e.kind() == ErrorKind::Unsupported => {
            let segnaposto = percorso_con(registro, ".blocco");
            match OpenOptions::new().write(true).create_new(true).open(&segnaposto) {
                Ok(_) => Ok(Blocco::Segnaposto(segnaposto)),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => Err(guasto(format!(
                    "audit log is locked by {}: another run holds it, or a run died; remove that file once no run is active",
                    segnaposto.display()
                ))),
                Err(e) => Err(guasto(format!("audit lock not taken: {e}"))),
            }
        }
        Err(e) => Err(guasto(format!("audit lock not taken: {e}"))),
    }
}

/// Seconds since the epoch as Python's datetime.isoformat(timespec="seconds") writes it in UTC.
fn istante() -> String {
    let s = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let oggi = Data::da_secondi(s);
    let r = s % 86_400;
    format!(
        "{oggi}T{:02}:{:02}:{:02}+00:00",
        r / 3600,
        r / 60 % 60,
        r % 60
    )
}

/// Append one record and return its hash.
pub fn registra(registro: &Path, evento: &str, campi: Map<String, Value>) -> Esito<String> {
    if let Some(dir) = registro.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)
            .map_err(|e| guasto(format!("audit log {}: {e}", registro.display())))?;
    }
    let mut f = OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(registro)
        .map_err(|e| {
            guasto(format!(
                "cannot open the audit log {}: {e}",
                registro.display()
            ))
        })?;
    let blocco = blocca(&f, registro)?;
    let esito = (|| {
        let mut contenuto = Vec::new();
        (&f).take(MASSIMO_REGISTRO + 1)
            .read_to_end(&mut contenuto)
            .map_err(|e| guasto(format!("audit log unreadable: {e}")))?;
        if contenuto.len() as u64 > MASSIMO_REGISTRO {
            return Err(guasto(format!(
                "audit log over {MASSIMO_REGISTRO} bytes: archive it and start a new one"
            )));
        }
        let (n, prec) = confronta(registro, &contenuto)?;
        let mut corpo = campi;
        corpo.insert("ts".into(), Value::String(istante()));
        corpo.insert("evento".into(), Value::String(evento.into()));
        let corpo = Value::Object(corpo);
        let nuovo = hash(&prec, &corpo);
        let mut riga_obj = Map::new();
        riga_obj.insert("prec".into(), Value::String(prec));
        riga_obj.insert("corpo".into(), corpo);
        riga_obj.insert("hash".into(), Value::String(nuovo.clone()));
        let mut riga = canonico(&Value::Object(riga_obj));
        riga.push(b'\n');
        f.write_all(&riga)
            .map_err(|e| guasto(format!("audit log not written: {e}")))?;
        sincronizza(&f)?;
        scrivi_ancora(registro, n + 1, &nuovo)?;
        Ok(nuovo)
    })();
    match blocco {
        Blocco::File => {
            let _ = f.unlock();
        }
        Blocco::Segnaposto(p) => {
            let _ = std::fs::remove_file(p);
        }
    }
    esito
}

#[cfg(test)]
mod test {
    use super::*;

    fn cartella(nome: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("recon-probe-audit-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn catena_e_ancora() {
        let d = cartella("catena");
        let log = d.join("audit.jsonl");
        for i in 0..3 {
            let mut c = Map::new();
            c.insert("i".into(), Value::from(i));
            c.insert("testo".into(), Value::String("àé\u{1}\"".into()));
            registra(&log, "prova", c).unwrap();
        }
        let contenuto = std::fs::read(&log).unwrap();
        assert_eq!(confronta(&log, &contenuto).unwrap().0, 3);

        // Removing the last line no longer matches the anchor: the next append refuses.
        let righe: Vec<&[u8]> = contenuto
            .split(|b| *b == b'\n')
            .filter(|r| !r.is_empty())
            .collect();
        let mut corto = righe[..2].join(&b'\n');
        corto.push(b'\n');
        std::fs::write(&log, &corto).unwrap();
        assert!(registra(&log, "prova", Map::new()).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn alterazione() {
        let d = cartella("alterazione");
        let log = d.join("audit.jsonl");
        registra(&log, "a", Map::new()).unwrap();
        registra(&log, "b", Map::new()).unwrap();
        let t = std::fs::read_to_string(&log)
            .unwrap()
            .replacen("\"a\"", "\"x\"", 1);
        std::fs::write(&log, t).unwrap();
        assert!(registra(&log, "c", Map::new()).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
