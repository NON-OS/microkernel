//! End to end, on loopback only: real ssh-keygen signatures, a real HTTP listener on 127.0.0.1,
//! and the Python core (nonos-review/core) reading the audit log this program writes.
//!
//! Run with: cargo test --features radice-di-prova
//! Needs ssh-keygen and python3 on PATH, and the Python core: NONOS_RECON_CORE names the
//! directory that holds nonos_recon_core, and without it the core is looked for at
//! ../../core, where it sits in nonos-review. A missing one fails the test, it does not skip it.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_recon_probe");
/// The directory that holds the Python core's package, nonos_recon_core.
fn core() -> PathBuf {
    let dir = std::env::var_os("NONOS_RECON_CORE")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../core"));
    assert!(
        dir.join("nonos_recon_core/audit.py").is_file(),
        "the Python core is not at {}: set NONOS_RECON_CORE to the directory that holds nonos_recon_core",
        dir.display()
    );
    dir
}

struct Lab {
    dir: PathBuf,
    radice: PathBuf,
    scope: PathBuf,
}

fn ok(o: &Output) -> String {
    format!(
        "code {:?}\nstdout:\n{}\nstderr:\n{}",
        o.status.code(),
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn ssh_keygen(args: &[&str]) {
    let o = Command::new("ssh-keygen")
        .args(args)
        .output()
        .expect("ssh-keygen must be on PATH");
    assert!(o.status.success(), "ssh-keygen {args:?}: {}", ok(&o));
}

fn oggi_piu(giorni: i64) -> String {
    let o = Command::new("python3")
        .args([
            "-c",
            &format!("import datetime as d;print(d.datetime.now(d.timezone.utc).date()+d.timedelta(days={giorni}))"),
        ])
        .output()
        .expect("python3 must be on PATH");
    String::from_utf8(o.stdout).unwrap().trim().to_string()
}

impl Lab {
    /// A lab directory under target/, which is owned by root and not group- or world-writable
    /// when the tests run as root, so the trust root passes the ownership check.
    fn nuovo(nome: &str, dal: i64, fino: i64) -> Lab {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("lab-{nome}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        ssh_keygen(&[
            "-q",
            "-t",
            "ed25519",
            "-N",
            "",
            "-C",
            "tester@lab",
            "-f",
            dir.join("chiave").to_str().unwrap(),
        ]);
        let pubblica = std::fs::read_to_string(dir.join("chiave.pub")).unwrap();
        let radice = dir.join("allowed_signers");
        std::fs::write(&radice, format!("tester@lab {}", pubblica.trim())).unwrap();
        let scope = dir.join("scope.toml");
        std::fs::write(
            &scope,
            format!(
                "[engagement]\nnome = \"lab locale\"\nautorizzato_da = \"chi gestisce il lab\"\nriferimento = \"LAB-1\"\n\
                 valido_dal = {}\nvalido_fino = {}\n\n[scope]\ninclude = [\"127.0.0.0/8\"]\nesclude = [\"127.0.0.9\"]\n",
                oggi_piu(dal),
                oggi_piu(fino)
            ),
        )
        .unwrap();
        let lab = Lab { dir, radice, scope };
        lab.firma("httpx-cli");
        lab
    }

    fn firma(&self, namespace: &str) {
        let _ = std::fs::remove_file(self.dir.join("scope.toml.sig"));
        ssh_keygen(&[
            "-Y",
            "sign",
            "-q",
            "-f",
            self.dir.join("chiave").to_str().unwrap(),
            "-n",
            namespace,
            self.scope.to_str().unwrap(),
        ]);
    }

    fn audit(&self) -> PathBuf {
        self.dir.join("audit.jsonl")
    }

    fn lancia(&self, extra: &[&str]) -> Output {
        Command::new(BIN)
            .env("NONOS_RECON_PROBE_TEST_TRUST_ROOT", &self.radice)
            .args([
                "--scope",
                self.scope.to_str().unwrap(),
                "--audit",
                self.audit().to_str().unwrap(),
            ])
            .args(extra)
            .output()
            .unwrap()
    }

    /// The Python core's verdict on the audit log: (valid, lines).
    fn verifica_python(&self) -> (bool, u64) {
        let o = Command::new("python3")
            .env("PYTHONPATH", core())
            .args([
                "-I",
                "-c",
                "import sys; sys.path.insert(0, sys.argv[2]); from nonos_recon_core import audit; \
                 e = audit.verifica(sys.argv[1]); print(e.valido, e.righe, e.errore)",
                self.audit().to_str().unwrap(),
                core().to_str().unwrap(),
            ])
            .output()
            .expect("python3 must be on PATH");
        let t = String::from_utf8_lossy(&o.stdout).to_string();
        let mut p = t.split_whitespace();
        (
            p.next() == Some("True"),
            p.next().and_then(|n| n.parse().ok()).unwrap_or(0),
        )
    }
}

/// A listener on 127.0.0.1 that answers every connection with `risposta` and counts them.
fn server(risposta: &'static [u8]) -> (u16, Arc<AtomicUsize>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = l.local_addr().unwrap().port();
    let conteggio = Arc::new(AtomicUsize::new(0));
    let c = conteggio.clone();
    thread::spawn(move || {
        for s in l.incoming() {
            let Ok(mut s) = s else { continue };
            c.fetch_add(1, Ordering::SeqCst);
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let _ = s.write_all(risposta);
        }
    });
    (porta, conteggio)
}

/// A listener on 127.0.0.1 that answers with `risposta`, if any, and then keeps the connection
/// open without closing it, as a server that ignores `Connection: close` does.
fn server_aperto(risposta: Option<&'static [u8]>) -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = l.local_addr().unwrap().port();
    thread::spawn(move || {
        let mut tenute = Vec::new();
        for s in l.incoming() {
            let Ok(mut s) = s else { continue };
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            if let Some(r) = risposta {
                let _ = s.write_all(r);
            }
            tenute.push(s);
        }
    });
    porta
}

const PAGINA: &[u8] =
    b"HTTP/1.1 200 OK\r\nServer: lab-httpd\r\nContent-Type: text/html\r\nConnection: close\r\n\r\n<title>Pagina del lab</title>";
const RINVIO: &[u8] =
    b"HTTP/1.1 302 Found\r\nLocation: http://10.9.9.9/\r\nConnection: close\r\n\r\n";

#[test]
fn corsa_a_secco_poi_vera_e_registro_letto_dal_core_python() {
    let lab = Lab::nuovo("corsa", -1, 1);
    let (porta, conteggio) = server(PAGINA);
    let t = format!("http://127.0.0.1:{porta}/");

    let o = lab.lancia(&[&t]);
    assert_eq!(o.status.code(), Some(0), "{}", ok(&o));
    assert!(String::from_utf8_lossy(&o.stdout).contains("Dry run"));
    assert_eq!(
        conteggio.load(Ordering::SeqCst),
        0,
        "a dry run sends nothing"
    );

    let o = lab.lancia(&["--esegui", &t]);
    assert_eq!(
        o.status.code(),
        Some(6),
        "no terminal and no --conferma: refused\n{}",
        ok(&o)
    );
    assert_eq!(conteggio.load(Ordering::SeqCst), 0);

    let o = lab.lancia(&["--esegui", "--conferma", &t]);
    assert_eq!(o.status.code(), Some(0), "{}", ok(&o));
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(
        out.contains("200") && out.contains("Pagina del lab") && out.contains("lab-httpd"),
        "{out}"
    );
    assert_eq!(conteggio.load(Ordering::SeqCst), 1);

    // dry_run, rifiutato, avviata, conclusa: four records, verified by the Python core.
    assert_eq!(lab.verifica_python(), (true, 4));
}

#[test]
fn un_rinvio_e_riportato_non_seguito() {
    let lab = Lab::nuovo("rinvio", 0, 0);
    let (porta, conteggio) = server(RINVIO);
    let o = lab.lancia(&["--esegui", "--conferma", &format!("127.0.0.1:{porta}")]);
    assert_eq!(o.status.code(), Some(0), "{}", ok(&o));
    assert!(
        String::from_utf8_lossy(&o.stdout).contains("location=\"http://10.9.9.9/\" (not followed)")
    );
    assert_eq!(conteggio.load(Ordering::SeqCst), 1);
}

#[test]
fn fuori_scope_nulla_parte() {
    let lab = Lab::nuovo("fuori", 0, 0);
    let (porta, conteggio) = server(PAGINA);
    for (target, atteso) in [
        (format!("127.0.0.9:{porta}"), 3),
        ("10.0.0.1".to_string(), 3),
        ("localhost".to_string(), 3),
        ("127.0.0.1\n10.0.0.1".to_string(), 3),
        ("https://127.0.0.1/".to_string(), 3),
    ] {
        // One good target and one bad one: nothing runs at all.
        let o = lab.lancia(&[
            "--esegui",
            "--conferma",
            &format!("127.0.0.1:{porta}"),
            &target,
        ]);
        assert_eq!(o.status.code(), Some(atteso), "{target:?}\n{}", ok(&o));
    }
    assert_eq!(conteggio.load(Ordering::SeqCst), 0);
    assert!(
        !lab.audit().exists(),
        "a refusal before the run writes no record"
    );
}

#[test]
fn firma_e_scope_rifiutati() {
    let lab = Lab::nuovo("firma", 0, 0);

    lab.firma("nmap-cli");
    let o = lab.lancia(&["127.0.0.1"]);
    assert_eq!(
        o.status.code(),
        Some(4),
        "another tool's namespace\n{}",
        ok(&o)
    );
    lab.firma("httpx-cli");

    let originale = std::fs::read_to_string(&lab.scope).unwrap();
    std::fs::write(&lab.scope, originale.replace("127.0.0.9", "127.0.0.8")).unwrap();
    let o = lab.lancia(&["127.0.0.1"]);
    assert_eq!(
        o.status.code(),
        Some(4),
        "scope changed after signing\n{}",
        ok(&o)
    );
    std::fs::write(&lab.scope, &originale).unwrap();

    std::fs::write(
        &lab.radice,
        "altro ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl\n",
    )
    .unwrap();
    let o = lab.lancia(&["127.0.0.1"]);
    assert_eq!(o.status.code(), Some(4), "signer not trusted\n{}", ok(&o));

    let pubblica = std::fs::read_to_string(lab.dir.join("chiave.pub")).unwrap();
    std::fs::write(&lab.radice, format!("tester@lab {}", pubblica.trim())).unwrap();
    let o = lab.lancia(&["127.0.0.1"]);
    assert_eq!(o.status.code(), Some(0), "{}", ok(&o));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&lab.radice, std::fs::Permissions::from_mode(0o664)).unwrap();
        let o = lab.lancia(&["127.0.0.1"]);
        assert_eq!(
            o.status.code(),
            Some(4),
            "group-writable trust root\n{}",
            ok(&o)
        );
    }
}

#[test]
fn scope_scaduto() {
    let lab = Lab::nuovo("scaduto", -10, -1);
    let o = lab.lancia(&["127.0.0.1"]);
    assert_eq!(o.status.code(), Some(4), "{}", ok(&o));
}

#[test]
fn registro_scritto_dal_python_esteso_dal_rust_e_viceversa() {
    let lab = Lab::nuovo("interop", 0, 0);
    let scrivi_python = || {
        let o = Command::new("python3")
            .args([
                "-I",
                "-c",
                "import sys; sys.path.insert(0, sys.argv[2]); from nonos_recon_core import audit; \
                 audit.registra(sys.argv[1], 'prova', testo='àé\\u0001\"', n=1)",
                lab.audit().to_str().unwrap(),
                core().to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", ok(&o));
    };
    scrivi_python();
    let o = lab.lancia(&["127.0.0.1"]);
    assert_eq!(o.status.code(), Some(0), "{}", ok(&o));
    scrivi_python();
    assert_eq!(lab.verifica_python(), (true, 3));

    // A log shortened behind both programs' backs stops the next run.
    let t = std::fs::read_to_string(lab.audit()).unwrap();
    let righe: Vec<&str> = t.lines().collect();
    std::fs::write(lab.audit(), format!("{}\n", righe[..2].join("\n"))).unwrap();
    let o = lab.lancia(&["127.0.0.1"]);
    assert_eq!(o.status.code(), Some(7), "{}", ok(&o));
}

/// An answer framed by Content-Length is complete when its body is in: the probe does not wait
/// for a server that keeps the connection open.
#[test]
fn risposta_completa_senza_attendere_la_chiusura() {
    let lab = Lab::nuovo("aperto", 0, 0);
    let porta = server_aperto(Some(
        b"HTTP/1.1 200 OK\r\nContent-Length: 30\r\nContent-Type: text/html\r\n\r\n<title>Tenuta aperta</title>\r\n",
    ));
    let inizio = Instant::now();
    let o = lab.lancia(&["--esegui", "--conferma", &format!("127.0.0.1:{porta}")]);
    assert_eq!(o.status.code(), Some(0), "{}", ok(&o));
    assert!(
        String::from_utf8_lossy(&o.stdout).contains("Tenuta aperta"),
        "{}",
        ok(&o)
    );
    assert!(
        inizio.elapsed() < Duration::from_secs(5),
        "waited for a close: {:?}",
        inizio.elapsed()
    );
}

/// A target that accepts and never answers fails on its own within its time, and the run still
/// ends normally: the audit log has its closing record.
#[test]
fn bersaglio_muto_fallisce_e_la_corsa_si_chiude() {
    let lab = Lab::nuovo("muto", 0, 0);
    let porta = server_aperto(None);
    let inizio = Instant::now();
    let o = lab.lancia(&["--esegui", "--conferma", &format!("127.0.0.1:{porta}")]);
    let durata = inizio.elapsed();
    assert_eq!(o.status.code(), Some(7), "{}", ok(&o));
    assert!(
        String::from_utf8_lossy(&o.stdout).contains("no complete answer within 10s"),
        "{}",
        ok(&o)
    );
    assert!(
        durata >= Duration::from_secs(10) && durata < Duration::from_secs(15),
        "{durata:?}"
    );
    // avviata, conclusa: both records, the chain valid for the Python core.
    assert_eq!(lab.verifica_python(), (true, 2));
}
