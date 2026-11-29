//! Exit codes, the same contract as the Python wrappers (nonos_recon_core/errors.py), so a
//! script reads the same code for the same outcome whichever implementation it runs.

use std::fmt;

pub const OK: i32 = 0;
pub const USO: i32 = 2;
pub const FUORI_SCOPE: i32 = 3;
pub const SCOPE_INVALIDO: i32 = 4;
pub const ASSENTE: i32 = 5;
pub const RIFIUTATO: i32 = 6;
pub const FALLITO: i32 = 7;

#[derive(Debug)]
pub enum Errore {
    /// Wrong arguments.
    Uso(String),
    /// At least one target is outside the scope.
    FuoriScope(String),
    /// Scope unreadable, malformed, out of its dates, too wide, or not validly signed.
    ScopeInvalido(String),
    /// The trust root or another required file is missing.
    Assente(String),
    /// A run was asked for but not confirmed.
    Rifiutato(String),
    /// The audit log could not be written or verified, or the probe failed.
    Fallito(String),
}

impl Errore {
    pub fn codice(&self) -> i32 {
        match self {
            Errore::Uso(_) => USO,
            Errore::FuoriScope(_) => FUORI_SCOPE,
            Errore::ScopeInvalido(_) => SCOPE_INVALIDO,
            Errore::Assente(_) => ASSENTE,
            Errore::Rifiutato(_) => RIFIUTATO,
            Errore::Fallito(_) => FALLITO,
        }
    }
}

impl fmt::Display for Errore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let m = match self {
            Errore::Uso(m)
            | Errore::FuoriScope(m)
            | Errore::ScopeInvalido(m)
            | Errore::Assente(m)
            | Errore::Rifiutato(m)
            | Errore::Fallito(m) => m,
        };
        f.write_str(m)
    }
}

pub type Esito<T> = Result<T, Errore>;
