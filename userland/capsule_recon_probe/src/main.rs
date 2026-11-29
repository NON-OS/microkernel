//! recon_probe: a scope-checked HTTP probe, the first native NONOS form of the toolkit's checks.
//!
//! Usage:
//!     recon_probe --scope FILE [--firma FILE] [--audit FILE] [--esegui] [--conferma] [--json] TARGET...
//!
//! The order of a run is the order of the Python wrappers:
//!  1. read the scope file once, verify its SSH signature against the fixed trust root, and parse
//!     the bytes that were verified;
//!  2. refuse the run if today is outside the scope's dates, or if any target is malformed or
//!     outside the scope (nothing runs when a single target fails);
//!  3. without --esegui, print what would be probed, record a dry run in the audit log, and stop;
//!  4. with --esegui, ask for the engagement reference (or take --conferma), record the start,
//!     probe each address once, record the results.
//!
//! Exit codes are those of nonos_recon_core/errors.py.

mod audit;
mod bersaglio;
mod data;
mod errors;
mod firma;
mod scope;
mod sonda;

use std::io::{BufRead, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use bersaglio::Bersaglio;
use errors::{Errore, Esito};

const SCOPE_MASSIMO: u64 = 1 << 20;
const FIRMA_MASSIMA: u64 = 64 << 10;
const AUDIT_PREDEFINITO: &str = "recon-probe.audit.jsonl";
const USO: &str = "usage: recon_probe --scope FILE [--firma FILE] [--audit FILE] [--esegui] [--conferma] [--json] TARGET...";

/// Stage markers on stderr, compiled in only with the `traccia` feature, which a
/// development image turns on so its serial log shows how far a run got.
macro_rules! traccia {
    ($($arg:tt)*) => {
        #[cfg(feature = "traccia")]
        eprintln!("[recon_probe] {}", format_args!($($arg)*));
    };
}

/// The human part of the output: stdout normally, stderr with --json so stdout stays JSON lines.
macro_rules! dire {
    ($json:expr, $($arg:tt)*) => {
        if $json { eprintln!($($arg)*) } else { println!($($arg)*) }
    };
}

struct Argomenti {
    scope: PathBuf,
    firma: Option<PathBuf>,
    audit: PathBuf,
    esegui: bool,
    conferma: bool,
    json: bool,
    target: Vec<String>,
}

fn argomenti(grezzi: &[String]) -> Esito<Argomenti> {
    let mut scope = None;
    let mut firma = None;
    let mut audit = None;
    let mut esegui = false;
    let mut conferma = false;
    let mut json = false;
    let mut target = Vec::new();
    let mut i = 0;
    let valore = |i: usize, nome: &str| -> Esito<PathBuf> {
        grezzi
            .get(i + 1)
            .filter(|v| !v.starts_with("--"))
            .map(PathBuf::from)
            .ok_or_else(|| Errore::Uso(format!("{nome} needs a value\n{USO}")))
    };
    while i < grezzi.len() {
        match grezzi[i].as_str() {
            "--scope" if scope.is_none() => {
                scope = Some(valore(i, "--scope")?);
                i += 1;
            }
            "--firma" if firma.is_none() => {
                firma = Some(valore(i, "--firma")?);
                i += 1;
            }
            "--audit" if audit.is_none() => {
                audit = Some(valore(i, "--audit")?);
                i += 1;
            }
            "--esegui" => esegui = true,
            "--conferma" => conferma = true,
            "--json" => json = true,
            "-h" | "--help" => return Err(Errore::Uso(USO.to_string())),
            a if a.starts_with('-') => {
                return Err(Errore::Uso(format!(
                    "option {a:?} not accepted (or given twice)\n{USO}"
                )));
            }
            a => target.push(a.to_string()),
        }
        i += 1;
    }
    let scope = scope.ok_or_else(|| Errore::Uso(format!("--scope is required\n{USO}")))?;
    if target.is_empty() {
        return Err(Errore::Uso(format!("no target given\n{USO}")));
    }
    Ok(Argomenti {
        scope,
        firma,
        audit: audit.unwrap_or_else(|| PathBuf::from(AUDIT_PREDEFINITO)),
        esegui,
        conferma,
        json,
        target,
    })
}

fn leggi_limitato(p: &Path, massimo: u64, cosa: &str) -> Esito<Vec<u8>> {
    let f = std::fs::File::open(p)
        .map_err(|e| Errore::ScopeInvalido(format!("{cosa} {}: {e}", p.display())))?;
    traccia!("opened the {cosa}");
    let mut dati = Vec::new();
    f.take(massimo + 1)
        .read_to_end(&mut dati)
        .map_err(|e| Errore::ScopeInvalido(format!("{cosa} {}: {e}", p.display())))?;
    traccia!("read {} bytes of the {cosa}", dati.len());
    if dati.len() as u64 > massimo {
        return Err(Errore::ScopeInvalido(format!(
            "{cosa} {} is too large",
            p.display()
        )));
    }
    Ok(dati)
}

fn esadecimale(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// The user from the system, never from $USER, which the caller sets at will.
#[cfg(unix)]
fn utente() -> String {
    use std::os::unix::fs::MetadataExt;
    let Ok(uid) = std::fs::metadata("/proc/self").map(|m| m.uid()) else {
        return "unknown".into();
    };
    let nome = std::fs::read_to_string("/etc/passwd").ok().and_then(|t| {
        t.lines().find_map(|r| {
            let c: Vec<&str> = r.split(':').collect();
            (c.len() > 2 && c[2] == uid.to_string()).then(|| c[0].to_string())
        })
    });
    nome.unwrap_or_else(|| format!("uid {uid}"))
}

/// NONOS has no user accounts: a capsule runs as the box it was given.
/// NONOS has one user, whose home is /home/nonos.
#[cfg(not(unix))]
fn utente() -> String {
    "nonos".into()
}

fn confermato(a: &Argomenti, sc: &scope::Scope) -> bool {
    if a.conferma {
        return true;
    }
    if !std::io::stdin().is_terminal() {
        return false;
    }
    println!(
        "\nYou are about to probe on behalf of: {}",
        sc.autorizzato_da
    );
    print!(
        "Type the engagement reference ({}) to continue: ",
        sc.riferimento
    );
    let _ = std::io::stdout().flush();
    let mut riga = String::new();
    std::io::stdin().lock().read_line(&mut riga).is_ok() && riga.trim() == sc.riferimento
}

/// A backstop for a system call that never returns. Each target is bounded on its own (its
/// connect, its request and its answer, TEMPO_MASSIMO each), so a run ends well inside this
/// limit; reaching it means the network stack stopped answering. The audit log then has a start
/// record and no end record for this run.
fn arma_scadenza(n: usize) {
    let limite = sonda::TEMPO_MASSIMO * (3 * n as u32 + 1);
    std::thread::spawn(move || {
        std::thread::sleep(limite);
        eprintln!(
            "recon_probe: run deadline of {}s passed, stopping",
            limite.as_secs()
        );
        std::process::exit(errors::FALLITO);
    });
}

fn esegui(a: Argomenti) -> Esito<i32> {
    if firma::radice_di_prova() {
        eprintln!(
            "recon_probe: TEST BUILD (feature radice-di-prova), trust root {}; a default build uses /etc/nonos-recon/allowed_signers only",
            firma::radice().display()
        );
    }
    traccia!("reading the scope {}", a.scope.display());
    let grezzo = leggi_limitato(&a.scope, SCOPE_MASSIMO, "scope file")?;
    let percorso_firma = a.firma.clone().unwrap_or_else(|| {
        let mut s = a.scope.as_os_str().to_os_string();
        s.push(".sig");
        PathBuf::from(s)
    });
    let firma_testo =
        String::from_utf8(leggi_limitato(&percorso_firma, FIRMA_MASSIMA, "signature")?)
            .map_err(|_| Errore::ScopeInvalido("signature: not text".into()))?;
    // The bytes that were verified are the bytes that are parsed: the file is read once.
    traccia!("verifying the signature");
    let chi = firma::verifica(&grezzo, &firma_testo, &firma::radice())?;
    traccia!("signature valid: {}", chi.impronta);
    let sc = scope::leggi(&grezzo)?;
    sc.verifica_validita(data::Data::oggi())?;

    let mut bersagli: Vec<Bersaglio> = Vec::new();
    let mut fuori = Vec::new();
    for t in &a.target {
        match bersaglio::leggi(t) {
            Ok(b) => match sc.motivo_esclusione(b.indirizzo) {
                None => bersagli.push(b),
                Some(m) => fuori.push(format!("  {t:?}: {m}")),
            },
            Err(e) => fuori.push(format!("  {e}")),
        }
    }
    if !fuori.is_empty() {
        return Err(Errore::FuoriScope(format!(
            "targets outside the scope or malformed, nothing runs:\n{}",
            fuori.join("\n")
        )));
    }

    let mut base = Map::new();
    base.insert("strumento".into(), "recon_probe".into());
    base.insert("ingaggio".into(), sc.nome.clone().into());
    base.insert("riferimento".into(), sc.riferimento.clone().into());
    base.insert(
        "scope_sha256".into(),
        esadecimale(&Sha256::digest(&grezzo)).into(),
    );
    base.insert("scope_firmato_da".into(), chi.principale.clone().into());
    base.insert("scope_firma_fp".into(), chi.impronta.clone().into());
    base.insert("target".into(), Value::from(a.target.clone()));
    base.insert(
        "indirizzi".into(),
        Value::from(
            bersagli
                .iter()
                .map(|b| format!("{}:{}", b.indirizzo, b.porta))
                .collect::<Vec<_>>(),
        ),
    );
    base.insert("utente".into(), utente().into());

    dire!(a.json, "Engagement: {} ({})", sc.nome, sc.riferimento);
    dire!(
        a.json,
        "Signature : valid, {} ({})",
        chi.principale,
        chi.impronta
    );
    for b in &bersagli {
        dire!(
            a.json,
            "  ok  {}  -> GET {} from {}:{}",
            b.testo,
            b.percorso,
            b.indirizzo,
            b.porta
        );
    }

    if !a.esegui {
        audit::registra(&a.audit, "dry_run", base)?;
        dire!(
            a.json,
            "\nDry run: nothing was sent. Add --esegui to probe."
        );
        return Ok(errors::OK);
    }
    if !confermato(&a, &sc) {
        audit::registra(&a.audit, "rifiutato", base)?;
        return Err(Errore::Rifiutato(
            "confirmation missing, nothing runs".into(),
        ));
    }
    traccia!("writing the audit record");
    audit::registra(&a.audit, "avviata", base)?;
    traccia!("audit record written");
    arma_scadenza(bersagli.len());

    let mut esiti = Vec::new();
    let mut falliti = 0;
    for b in &bersagli {
        let mut e = Map::new();
        e.insert("target".into(), b.testo.clone().into());
        e.insert(
            "url".into(),
            format!("http://{}:{}{}", b.indirizzo, b.porta, b.percorso).into(),
        );
        traccia!("connecting to {}:{}", b.indirizzo, b.porta);
        match sonda::sonda(b) {
            Ok(r) => {
                e.insert("stato".into(), r.stato.into());
                e.insert("titolo".into(), r.titolo.clone().into());
                e.insert("server".into(), r.server.clone().into());
                e.insert("tipo".into(), r.tipo.clone().into());
                e.insert("location".into(), r.location.clone().into());
                e.insert("tecnologie".into(), Value::from(r.tecnologie.clone()));
                e.insert("lunghezza".into(), r.lunghezza.into());
                e.insert("sha256".into(), r.sha256.clone().into());
                e.insert("troncata".into(), r.troncata.into());
                e.insert("ms".into(), r.ms.into());
                if a.json {
                    println!("{}", Value::Object(e.clone()));
                } else {
                    println!(
                        "http://{}:{}{} [{}] [{} B] [{} ms] title={:?} server={:?} type={:?} tech=[{}]{}{}",
                        b.indirizzo,
                        b.porta,
                        b.percorso,
                        r.stato,
                        r.lunghezza,
                        r.ms,
                        r.titolo.as_deref().unwrap_or(""),
                        r.server.as_deref().unwrap_or(""),
                        r.tipo.as_deref().unwrap_or(""),
                        r.tecnologie.join(", "),
                        r.location
                            .as_ref()
                            .map(|l| format!(" location={l:?} (not followed)"))
                            .unwrap_or_default(),
                        if r.troncata { " (truncated)" } else { "" }
                    );
                }
            }
            Err(m) => {
                falliti += 1;
                e.insert("errore".into(), m.clone().into());
                if a.json {
                    println!("{}", Value::Object(e.clone()));
                } else {
                    println!(
                        "http://{}:{}{} error: {m}",
                        b.indirizzo, b.porta, b.percorso
                    );
                }
            }
        }
        esiti.push(Value::Object(e));
    }
    let mut fine = Map::new();
    fine.insert("ingaggio".into(), sc.nome.clone().into());
    fine.insert("esiti".into(), Value::Array(esiti));
    traccia!("writing the closing audit record");
    audit::registra(&a.audit, "conclusa", fine)?;
    traccia!("closing audit record written");
    Ok(if falliti == 0 {
        errors::OK
    } else {
        errors::FALLITO
    })
}

fn main() {
    // The std layer of some targets drops the default panic message, so the hook reports it itself.
    std::panic::set_hook(Box::new(|info| {
        eprintln!("recon_probe: internal error: {info}")
    }));
    traccia!("start");
    let grezzi: Vec<String> = std::env::args().skip(1).collect();
    let codice = match argomenti(&grezzi).and_then(esegui) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("recon_probe: {e}");
            e.codice()
        }
    };
    traccia!("exit code {codice}");
    std::process::exit(codice);
}
