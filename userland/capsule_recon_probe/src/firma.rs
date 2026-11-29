//! The scope's SSH signature, verified in-process (no ssh-keygen).
//!
//! The format is OpenSSH's SSHSIG (PROTOCOL.sshsig): an armored blob holding the signer's public
//! key, the namespace, the hash algorithm and the signature over
//! "SSHSIG" || string(namespace) || string(reserved) || string(hash_algorithm) || string(H(data)).
//! A signature made with `ssh-keygen -Y sign -n httpx-cli` verifies here, so the scopes that the
//! Python httpx-cli accepts are the scopes this probe accepts.
//!
//! What is accepted, and nothing else:
//! - Ed25519 keys only. A signer line with another key type is never trusted;
//! - hash sha512 or sha256;
//! - an allowed_signers line with no options, or with only `namespaces="..."`, which is honoured.
//!   A line with any other option (cert-authority, valid-after, valid-before, ...) is never trusted.
//!   That is stricter than ssh-keygen, never looser.
//!
//! The trust root is fixed at /etc/nonos-recon/allowed_signers. On Unix the file and every
//! directory above it must be owned by root and not writable by group or others, the check
//! nonos_recon_core.signing makes (NRT-2026-006). On NONOS the VFS has no owners: the box mounts
//! the file read-only, and that mount is what protects it.

use std::path::{Path, PathBuf};

use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD};
use base64::Engine;
use ed25519_dalek::{Signature, VerifyingKey};
use sha2::{Digest, Sha256, Sha512};

use crate::errors::{Errore, Esito};

pub const NAMESPACE: &str = "httpx-cli";

/// The trust root. A build with the `radice-di-prova` feature, made only for the end-to-end
/// tests, reads another path from NONOS_RECON_PROBE_TEST_TRUST_ROOT and says so on every run
/// (main.rs). A default build, which is what nonos-pack.sh produces, has no way to change it.
pub fn radice() -> PathBuf {
    #[cfg(feature = "radice-di-prova")]
    if let Some(p) = std::env::var_os("NONOS_RECON_PROBE_TEST_TRUST_ROOT") {
        return PathBuf::from(p);
    }
    PathBuf::from("/etc/nonos-recon/allowed_signers")
}

pub fn radice_di_prova() -> bool {
    cfg!(feature = "radice-di-prova")
}

#[derive(Debug)]
pub struct Firmatario {
    pub principale: String,
    pub impronta: String,
}

fn invalida(m: impl Into<String>) -> Errore {
    Errore::ScopeInvalido(format!("signature: {}", m.into()))
}

struct Lettore<'a> {
    dati: &'a [u8],
}

impl<'a> Lettore<'a> {
    fn byte(&mut self, n: usize) -> Esito<&'a [u8]> {
        if self.dati.len() < n {
            return Err(invalida("truncated"));
        }
        let (a, b) = self.dati.split_at(n);
        self.dati = b;
        Ok(a)
    }

    fn u32(&mut self) -> Esito<u32> {
        let b = self.byte(4)?;
        Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn stringa(&mut self) -> Esito<&'a [u8]> {
        let n = self.u32()? as usize;
        self.byte(n)
    }

    fn fine(&self) -> Esito<()> {
        if self.dati.is_empty() {
            Ok(())
        } else {
            Err(invalida("trailing data"))
        }
    }
}

fn scrivi_stringa(fuori: &mut Vec<u8>, s: &[u8]) {
    fuori.extend_from_slice(&(s.len() as u32).to_be_bytes());
    fuori.extend_from_slice(s);
}

/// The 32-byte key of an ssh-ed25519 public key blob.
fn chiave_ed25519(blob: &[u8]) -> Esito<[u8; 32]> {
    let mut l = Lettore { dati: blob };
    if l.stringa()? != b"ssh-ed25519" {
        return Err(invalida("only ssh-ed25519 keys are accepted"));
    }
    let k = l.stringa()?;
    l.fine()?;
    k.try_into()
        .map_err(|_| invalida("an Ed25519 key is 32 bytes"))
}

fn impronta(blob: &[u8]) -> String {
    format!("SHA256:{}", STANDARD_NO_PAD.encode(Sha256::digest(blob)))
}

struct Sshsig {
    chiave: Vec<u8>,
    namespace: Vec<u8>,
    riservato: Vec<u8>,
    hash: Vec<u8>,
    firma: Vec<u8>,
}

fn disarma(testo: &str) -> Esito<Vec<u8>> {
    let mut righe = testo.lines().map(str::trim).filter(|r| !r.is_empty());
    if righe.next() != Some("-----BEGIN SSH SIGNATURE-----") {
        return Err(invalida("not an SSH signature (missing BEGIN line)"));
    }
    let mut corpo = String::new();
    let mut chiusa = false;
    for r in righe.by_ref() {
        if r == "-----END SSH SIGNATURE-----" {
            chiusa = true;
            break;
        }
        corpo.push_str(r);
    }
    if !chiusa || righe.next().is_some() {
        return Err(invalida(
            "not an SSH signature (END line missing or followed by data)",
        ));
    }
    STANDARD
        .decode(corpo)
        .map_err(|_| invalida("the armored body is not base64"))
}

fn leggi_sshsig(blob: &[u8]) -> Esito<Sshsig> {
    let mut l = Lettore { dati: blob };
    if l.byte(6)? != b"SSHSIG" {
        return Err(invalida("bad magic"));
    }
    if l.u32()? != 1 {
        return Err(invalida("unsupported SSHSIG version"));
    }
    let s = Sshsig {
        chiave: l.stringa()?.to_vec(),
        namespace: l.stringa()?.to_vec(),
        riservato: l.stringa()?.to_vec(),
        hash: l.stringa()?.to_vec(),
        firma: l.stringa()?.to_vec(),
    };
    l.fine()?;
    Ok(s)
}

/// Split a line into fields, keeping quoted text (an options value) in one field.
fn campi(riga: &str) -> Option<Vec<String>> {
    let mut fuori = Vec::new();
    let mut corrente = String::new();
    let mut tra_virgolette = false;
    for c in riga.chars() {
        match c {
            '"' => {
                tra_virgolette = !tra_virgolette;
                corrente.push(c);
            }
            ' ' | '\t' if !tra_virgolette => {
                if !corrente.is_empty() {
                    fuori.push(std::mem::take(&mut corrente));
                }
            }
            _ => corrente.push(c),
        }
    }
    if tra_virgolette {
        return None;
    }
    if !corrente.is_empty() {
        fuori.push(corrente);
    }
    Some(fuori)
}

fn tipo_di_chiave(s: &str) -> bool {
    s.starts_with("ssh-") || s.starts_with("ecdsa-") || s.starts_with("sk-")
}

struct Riga {
    principali: Vec<String>,
    namespaces: Option<Vec<String>>,
    chiave: Vec<u8>,
}

/// The trusted lines of an allowed_signers file. A line this module cannot honour completely is
/// left out, never trusted in part.
fn righe_fidate(testo: &str) -> Vec<Riga> {
    let mut fuori = Vec::new();
    for riga in testo.lines() {
        let riga = riga.trim();
        if riga.is_empty() || riga.starts_with('#') {
            continue;
        }
        let Some(c) = campi(riga) else { continue };
        if c.len() < 3 {
            continue;
        }
        let (opzioni, tipo, chiave) = if tipo_di_chiave(&c[1]) {
            (None, &c[1], &c[2])
        } else if c.len() >= 4 && tipo_di_chiave(&c[2]) {
            (Some(c[1].as_str()), &c[2], &c[3])
        } else {
            continue;
        };
        if tipo != "ssh-ed25519" {
            continue;
        }
        let namespaces = match opzioni {
            None => None,
            Some(o) => match o
                .strip_prefix("namespaces=\"")
                .and_then(|r| r.strip_suffix('"'))
            {
                Some(lista) if !lista.contains('"') => {
                    Some(lista.split(',').map(str::to_string).collect())
                }
                _ => continue,
            },
        };
        let Ok(blob) = STANDARD.decode(chiave) else {
            continue;
        };
        if chiave_ed25519(&blob).is_err() {
            continue;
        }
        fuori.push(Riga {
            principali: c[0].split(',').map(str::to_string).collect(),
            namespaces,
            chiave: blob,
        });
    }
    fuori
}

#[cfg(unix)]
fn controlla_radice(file: &Path) -> Esito<()> {
    use std::os::unix::fs::MetadataExt;
    let reale = std::fs::canonicalize(file)
        .map_err(|e| Errore::Assente(format!("trust root {}: {e}", file.display())))?;
    if !std::fs::metadata(&reale)
        .map(|m| m.is_file())
        .unwrap_or(false)
    {
        return Err(invalida(format!(
            "{} is not a regular file",
            reale.display()
        )));
    }
    let mut corrente = Some(reale.as_path());
    while let Some(p) = corrente {
        let m = std::fs::metadata(p)
            .map_err(|e| invalida(format!("cannot check {}: {e}", p.display())))?;
        if m.uid() != 0 {
            return Err(invalida(format!(
                "{} is not owned by root, so the user who scans could add a key",
                p.display()
            )));
        }
        if m.mode() & 0o022 != 0 {
            return Err(invalida(format!(
                "{} is writable by group or others",
                p.display()
            )));
        }
        corrente = p.parent().filter(|q| !q.as_os_str().is_empty());
    }
    Ok(())
}

/// On NONOS the trust root lives under /etc/nonos-recon, which vfs seeds at
/// boot and refuses to let any client create, change, rename or remove. That
/// rule does here what ownership and mode do on Unix.
#[cfg(all(not(unix), target_vendor = "nonos"))]
fn controlla_radice(file: &Path) -> Esito<()> {
    if file.starts_with("/etc/nonos-recon") || radice_di_prova() {
        return Ok(());
    }
    Err(invalida(format!(
        "{}: on NONOS the trust root must be under /etc/nonos-recon, which no program can write",
        file.display()
    )))
}

/// Anywhere else there is no way to tell who can change the trust root.
#[cfg(all(not(unix), not(target_vendor = "nonos")))]
fn controlla_radice(file: &Path) -> Esito<()> {
    Err(invalida(format!(
        "{}: this platform cannot show who may change the trust root",
        file.display()
    )))
}

/// Verify `firma_armata` over `dati` against the trust root.
pub fn verifica(dati: &[u8], firma_armata: &str, radice: &Path) -> Esito<Firmatario> {
    let radice = if radice.is_absolute() {
        radice.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| Errore::Assente(format!("trust root: {e}")))?
            .join(radice)
    };
    controlla_radice(&radice)?;
    let fidati = std::fs::read_to_string(&radice)
        .map_err(|e| Errore::Assente(format!("trust root {}: {e}", radice.display())))?;

    let s = leggi_sshsig(&disarma(firma_armata)?)?;
    if s.namespace != NAMESPACE.as_bytes() {
        return Err(invalida(format!(
            "made for namespace {:?}, this program accepts {NAMESPACE:?} only",
            String::from_utf8_lossy(&s.namespace)
        )));
    }
    let digest: Vec<u8> = match s.hash.as_slice() {
        b"sha512" => Sha512::digest(dati).to_vec(),
        b"sha256" => Sha256::digest(dati).to_vec(),
        _ => return Err(invalida("hash algorithm not accepted (sha512 or sha256)")),
    };
    let chiave = chiave_ed25519(&s.chiave)?;

    let mut firmato = b"SSHSIG".to_vec();
    scrivi_stringa(&mut firmato, &s.namespace);
    scrivi_stringa(&mut firmato, &s.riservato);
    scrivi_stringa(&mut firmato, &s.hash);
    scrivi_stringa(&mut firmato, &digest);

    let mut l = Lettore { dati: &s.firma };
    if l.stringa()? != b"ssh-ed25519" {
        return Err(invalida("the signature is not ssh-ed25519"));
    }
    let grezza: [u8; 64] = l
        .stringa()?
        .try_into()
        .map_err(|_| invalida("an Ed25519 signature is 64 bytes"))?;
    l.fine()?;
    VerifyingKey::from_bytes(&chiave)
        .map_err(|_| invalida("the public key is not a valid Ed25519 point"))?
        .verify_strict(&firmato, &Signature::from_bytes(&grezza))
        .map_err(|_| invalida("does not verify over this scope file"))?;

    let riga = righe_fidate(&fidati)
        .into_iter()
        .find(|r| {
            r.chiave == s.chiave
                && r.namespaces
                    .as_ref()
                    .is_none_or(|n| n.iter().any(|x| x == NAMESPACE))
        })
        .ok_or_else(|| {
            invalida(format!(
                "the signing key is not trusted in {}",
                radice.display()
            ))
        })?;
    Ok(Firmatario {
        principale: riga.principali.join(","),
        impronta: impronta(&s.chiave),
    })
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn righe() {
        let k = "AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl";
        let testo = format!(
            "# commento\nio@lab ssh-ed25519 {k}\nlui namespaces=\"httpx-cli,x\" ssh-ed25519 {k}\n\
             noi cert-authority ssh-ed25519 {k}\nloro ssh-rsa {k}\nrotta \"ssh-ed25519 {k}\n"
        );
        let r = righe_fidate(&testo);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].principali, vec!["io@lab"]);
        assert_eq!(
            r[1].namespaces.as_deref(),
            Some(&["httpx-cli".to_string(), "x".to_string()][..])
        );
    }

    #[test]
    fn armatura() {
        assert!(disarma("niente").is_err());
        assert!(disarma("-----BEGIN SSH SIGNATURE-----\nAAAA\n").is_err());
        assert!(
            disarma("-----BEGIN SSH SIGNATURE-----\nAAAA\n-----END SSH SIGNATURE-----\nx\n")
                .is_err()
        );
    }
}
