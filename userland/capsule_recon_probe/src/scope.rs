//! The scope file and the target check, for IPv4 targets.
//!
//! The file format is the one nonos_recon_core.scope reads (TOML with [engagement] and [scope]),
//! so one signed scope serves both implementations. The checks follow the same rules:
//!
//! - every include and exclude entry is a strict network (no host bits set), an address, or a
//!   host name pattern; anything else makes the whole scope invalid;
//! - include networks are no wider than /8 (IPv4) or /32 (IPv6), and the IPv4 includes cover at
//!   most 2^24 addresses, overlaps counted once (NRT-2026-009);
//! - a target is admitted only if no exclusion contains it and an included network contains it.
//!
//! Host name entries are validated but never match: this probe takes addresses only.

use std::net::{Ipv4Addr, Ipv6Addr};

use crate::data::Data;
use crate::errors::{Errore, Esito};

pub const PREFISSO_MINIMO_V4: u8 = 8;
pub const PREFISSO_MINIMO_V6: u8 = 32;
pub const INDIRIZZI_MASSIMI_V4: u64 = 1 << 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rete4 {
    pub base: u32,
    pub prefisso: u8,
}

impl Rete4 {
    fn maschera(&self) -> u32 {
        if self.prefisso == 0 {
            0
        } else {
            u32::MAX << (32 - self.prefisso)
        }
    }

    pub fn contiene(&self, a: Ipv4Addr) -> bool {
        u32::from(a) & self.maschera() == self.base
    }

    fn primo_ultimo(&self) -> (u64, u64) {
        let primo = u64::from(self.base);
        (primo, primo + (1u64 << (32 - self.prefisso)) - 1)
    }
}

impl std::fmt::Display for Rete4 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", Ipv4Addr::from(self.base), self.prefisso)
    }
}

enum Voce {
    Rete4(Rete4),
    Rete6 { prefisso: u8 },
}

#[derive(Debug)]
pub struct Scope {
    pub nome: String,
    pub autorizzato_da: String,
    pub riferimento: String,
    pub valido_dal: Data,
    pub valido_fino: Data,
    pub incluse: Vec<Rete4>,
    pub escluse: Vec<Rete4>,
}

fn invalido(m: impl Into<String>) -> Errore {
    Errore::ScopeInvalido(m.into())
}

fn stringa(sezione: &toml::Table, chiave: &str) -> Esito<String> {
    match sezione.get(chiave).and_then(|v| v.as_str()).map(str::trim) {
        Some(s) if !s.is_empty() => Ok(s.to_string()),
        _ => Err(invalido(format!(
            "missing or empty required field: engagement.{chiave}"
        ))),
    }
}

fn data(sezione: &toml::Table, chiave: &str) -> Esito<Data> {
    let errore = || {
        invalido(format!(
            "'engagement.{chiave}' must be a TOML date (YYYY-MM-DD)"
        ))
    };
    let dt = sezione
        .get(chiave)
        .and_then(|v| v.as_datetime())
        .ok_or_else(errore)?;
    if dt.time.is_some() || dt.offset.is_some() {
        return Err(errore());
    }
    let d = dt.date.ok_or_else(errore)?;
    Data::nuova(i32::from(d.year), d.month, d.day).ok_or_else(errore)
}

fn come_rete(voce: &str) -> Option<Voce> {
    let (indirizzo, prefisso) = match voce.split_once('/') {
        Some((a, p)) => {
            if p.is_empty()
                || !p.bytes().all(|b| b.is_ascii_digit())
                || (p.len() > 1 && p.starts_with('0'))
            {
                return None;
            }
            (a, Some(p.parse::<u8>().ok()?))
        }
        None => (voce, None),
    };
    if let Some(a) = crate::bersaglio::ipv4_rigoroso(indirizzo) {
        let prefisso = prefisso.unwrap_or(32);
        if prefisso > 32 {
            return None;
        }
        let r = Rete4 {
            base: u32::from(a),
            prefisso,
        };
        // Strict: "10.0.0.5/24" has host bits set and is refused, as in the Python core.
        return (r.base & r.maschera() == r.base).then_some(Voce::Rete4(r));
    }
    if indirizzo.contains(':') {
        let a: Ipv6Addr = indirizzo.parse().ok()?;
        let prefisso = prefisso.unwrap_or(128);
        if prefisso > 128 {
            return None;
        }
        let bits = u128::from(a);
        let maschera = if prefisso == 0 {
            0
        } else {
            u128::MAX << (128 - prefisso)
        };
        return (bits & maschera == bits).then_some(Voce::Rete6 { prefisso });
    }
    None
}

fn etichetta_valida(e: &str) -> bool {
    !e.is_empty()
        && e.len() <= 63
        && !e.starts_with('-')
        && !e.ends_with('-')
        && e.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The same rule as nonos_recon_core.scope._normalizza_host, applied to an entry.
fn host_valido(voce: &str, incluso: bool) -> bool {
    let mut nome = voce.to_ascii_lowercase();
    if nome.ends_with('.') {
        nome.pop();
    }
    let jolly = nome.starts_with("*.");
    let base = if jolly { &nome[2..] } else { nome.as_str() };
    if base.is_empty() || base.len() > 253 || !base.is_ascii() {
        return false;
    }
    let etichette: Vec<&str> = base.split('.').collect();
    if !etichette.iter().all(|e| etichetta_valida(e)) {
        return false;
    }
    if !etichette
        .last()
        .is_some_and(|e| e.bytes().any(|b| b.is_ascii_lowercase()))
    {
        return false;
    }
    // A wildcard on a top-level domain would include a whole TLD.
    !(incluso && jolly && etichette.len() < 2)
}

fn voci(scope: &toml::Table, campo: &str, obbligatorio: bool) -> Esito<Vec<String>> {
    let valore = match scope.get(campo) {
        Some(v) => v,
        None if !obbligatorio => return Ok(Vec::new()),
        None => return Err(invalido(format!("scope.{campo} must be a list of strings"))),
    };
    let lista = valore
        .as_array()
        .ok_or_else(|| invalido(format!("scope.{campo} must be a list of strings")))?;
    lista
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_string)
                .ok_or_else(|| invalido(format!("scope.{campo} must be a list of strings")))
        })
        .collect()
}

pub fn leggi(grezzo: &[u8]) -> Esito<Scope> {
    let testo = std::str::from_utf8(grezzo).map_err(|_| invalido("the scope file is not UTF-8"))?;
    let dati: toml::Table = testo
        .parse()
        .map_err(|e| invalido(format!("invalid TOML: {e}")))?;
    let eng = dati
        .get("engagement")
        .and_then(|v| v.as_table())
        .ok_or_else(|| invalido("the [engagement] and [scope] sections are required"))?;
    let sco = dati
        .get("scope")
        .and_then(|v| v.as_table())
        .ok_or_else(|| invalido("the [engagement] and [scope] sections are required"))?;

    let mut scope = Scope {
        nome: stringa(eng, "nome")?,
        autorizzato_da: stringa(eng, "autorizzato_da")?,
        riferimento: stringa(eng, "riferimento")?,
        valido_dal: data(eng, "valido_dal")?,
        valido_fino: data(eng, "valido_fino")?,
        incluse: Vec::new(),
        escluse: Vec::new(),
    };
    if scope.valido_fino < scope.valido_dal {
        return Err(invalido("valido_fino is before valido_dal"));
    }

    let mut quante_incluse = 0usize;
    for (campo, incluso) in [("include", true), ("esclude", false)] {
        for voce in voci(sco, campo, incluso)? {
            if crate::bersaglio::testo_non_valido(&voce).is_some() {
                return Err(invalido(format!(
                    "invalid entry in scope.{campo}: {voce:?}"
                )));
            }
            match come_rete(&voce) {
                Some(Voce::Rete4(r)) => {
                    if incluso && r.prefisso < PREFISSO_MINIMO_V4 {
                        return Err(invalido(format!(
                            "scope.include contains {voce}: wider than /{PREFISSO_MINIMO_V4}, the minimum for IPv4"
                        )));
                    }
                    if incluso {
                        scope.incluse.push(r);
                    } else {
                        scope.escluse.push(r);
                    }
                }
                Some(Voce::Rete6 { prefisso }) => {
                    if incluso && prefisso < PREFISSO_MINIMO_V6 {
                        return Err(invalido(format!(
                            "scope.include contains {voce}: wider than /{PREFISSO_MINIMO_V6}, the minimum for IPv6"
                        )));
                    }
                }
                None if host_valido(&voce, incluso) => {}
                None => {
                    return Err(invalido(format!(
                        "invalid entry in scope.{campo}: {voce:?}"
                    )))
                }
            }
            if incluso {
                quante_incluse += 1;
            }
        }
    }
    if quante_incluse == 0 {
        return Err(invalido(
            "scope.include is empty: a scope with no targets authorises nothing",
        ));
    }
    let totale = indirizzi_v4(&scope.incluse);
    if totale > INDIRIZZI_MASSIMI_V4 {
        return Err(invalido(format!(
            "scope.include covers {totale} IPv4 addresses, above the limit of {INDIRIZZI_MASSIMI_V4}"
        )));
    }
    Ok(scope)
}

/// Total IPv4 addresses the networks cover, overlaps counted once.
fn indirizzi_v4(reti: &[Rete4]) -> u64 {
    let mut intervalli: Vec<(u64, u64)> = reti.iter().map(Rete4::primo_ultimo).collect();
    intervalli.sort_unstable();
    let mut totale = 0u64;
    let mut corrente: Option<(u64, u64)> = None;
    for (a, b) in intervalli {
        corrente = match corrente {
            Some((x, y)) if a <= y + 1 => Some((x, y.max(b))),
            Some((x, y)) => {
                totale += y - x + 1;
                Some((a, b))
            }
            None => Some((a, b)),
        };
    }
    if let Some((x, y)) = corrente {
        totale += y - x + 1;
    }
    totale
}

impl Scope {
    pub fn verifica_validita(&self, oggi: Data) -> Esito<()> {
        if oggi < self.valido_dal {
            return Err(invalido(format!(
                "the scope '{}' becomes valid on {}, today is {oggi}",
                self.nome, self.valido_dal
            )));
        }
        if oggi > self.valido_fino {
            return Err(invalido(format!(
                "the scope '{}' expired on {}, today is {oggi}",
                self.nome, self.valido_fino
            )));
        }
        Ok(())
    }

    /// Why an address is outside the scope, or None if it is admitted.
    pub fn motivo_esclusione(&self, a: Ipv4Addr) -> Option<String> {
        if let Some(r) = self.escluse.iter().find(|r| r.contiene(a)) {
            return Some(format!("{a} is inside the exclusion {r}"));
        }
        if self.incluse.iter().any(|r| r.contiene(a)) {
            return None;
        }
        Some(format!("{a} is not inside any included network"))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const BASE: &str =
        "[engagement]\nnome = \"lab\"\nautorizzato_da = \"io\"\nriferimento = \"ENG-1\"\n\
                        valido_dal = 2026-01-01\nvalido_fino = 2026-12-31\n";

    fn con(scope: &str) -> Esito<Scope> {
        leggi(format!("{BASE}[scope]\n{scope}\n").as_bytes())
    }

    #[test]
    fn controllo() {
        let s =
            con("include = [\"127.0.0.0/8\", \"lab.test\"]\nesclude = [\"127.0.0.9\"]").unwrap();
        assert!(s.motivo_esclusione(Ipv4Addr::new(127, 0, 0, 1)).is_none());
        assert!(s.motivo_esclusione(Ipv4Addr::new(127, 0, 0, 9)).is_some());
        assert!(s.motivo_esclusione(Ipv4Addr::new(10, 0, 0, 1)).is_some());
    }

    #[test]
    fn scope_rifiutati() {
        for corpo in [
            "include = []",
            "include = [\"10.0.0.5/24\"]",
            "include = [\"0.0.0.0/1\", \"128.0.0.0/1\"]",
            "include = [\"10.0.0.0/7\"]",
            "include = [\"10.0.0.0/8\", \"11.0.0.0/8\"]",
            "include = [\"2001::/16\"]",
            "include = [\"10.0.0.1-50\"]",
            "include = [\"*.com\"]",
            "include = [\"lab.test\\n\"]",
            "include = [\"010.0.0.1\"]",
            "include = \"127.0.0.1\"",
            "esclude = [\"127.0.0.1\"]",
        ] {
            assert!(con(corpo).is_err(), "{corpo:?} should be refused");
        }
    }

    #[test]
    fn sovrapposizioni_contate_una_volta() {
        assert!(con("include = [\"10.0.0.0/8\", \"10.1.0.0/16\"]").is_ok());
    }

    #[test]
    fn date() {
        let s = con("include = [\"127.0.0.1\"]").unwrap();
        assert!(s
            .verifica_validita(Data::nuova(2026, 6, 1).unwrap())
            .is_ok());
        assert!(s
            .verifica_validita(Data::nuova(2027, 1, 1).unwrap())
            .is_err());
        assert!(s
            .verifica_validita(Data::nuova(2025, 12, 31).unwrap())
            .is_err());
        assert!(leggi(
            b"[engagement]\nnome=\"a\"\nautorizzato_da=\"b\"\nriferimento=\"c\"\nvalido_dal=2026-01-01T00:00:00\n\
              valido_fino=2026-12-31\n[scope]\ninclude=[\"127.0.0.1\"]\n"
        )
        .is_err());
    }
}
