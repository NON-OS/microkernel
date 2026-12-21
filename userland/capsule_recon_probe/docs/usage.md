# capsule_recon_probe: usage and behaviour

This page covers how to run the probe, the input it accepts, what one probe does, the audit log it writes and its exit codes.

## Usage

```text
recon_probe --scope FILE [--firma FILE] [--audit FILE] [--esegui] [--conferma] [--json] TARGET...
```

A run, in order ([`main.rs:6-13`](../src/main.rs#L6-L13 "wrappers")):

1. Read the scope file once (at most 1 MiB) and its signature (`--firma`, or
   `FILE.sig`; at most 64 KiB), verify the signature against the trust root,
   and parse the bytes that were verified ([`main.rs:34-35`](../src/main.rs#L34-L35 "SCOPE_MASSIMO"),
   [`main.rs:215`](../src/main.rs#L215 "sig")).
2. Refuse the run if today (UTC) is outside the scope `valido_dal` and
   `valido_fino`, or if any target is malformed or outside the scope. Nothing
   runs when one target fails.
3. Without `--esegui`: print what would be probed, append a `dry_run` record,
   stop ([`main.rs:287`](../src/main.rs#L287 "dry_run")).
4. With `--esegui`: ask on the terminal for the engagement reference, or take
   `--conferma`. Without either, append `rifiutato` and exit. Otherwise append
   `avviata`, probe each address once, append `conclusa` with the results
   ([`main.rs:295-301`](../src/main.rs#L295-L301 "rifiutato"), [`main.rs:369`](../src/main.rs#L369 "conclusa")).

The audit log defaults to `recon-probe.audit.jsonl` in the working directory
([`main.rs:36`](../src/main.rs#L36 "AUDIT_PREDEFINITO")). `--json` prints one JSON object per
target on stdout and the rest on stderr ([`main.rs:48`](../src/main.rs#L48 "stderr")).

## What it accepts

- Targets ([`bersaglio.rs:3-12`](../src/bersaglio.rs#L3-L12 "Accepted")): `http://A.B.C.D[:port][/path]`, `A.B.C.D:port`
  or `A.B.C.D`, with a strict dotted-decimal IPv4 address. Refused: `https`
  (there is no TLS), other schemes, host names (it never resolves a name),
  IPv6, whitespace, control characters, a leading `-`, `%`, `@`, `\` and a
  `#` fragment.
- Scope ([`scope.rs:1-12`](../src/scope.rs#L1-L12 "scope")): TOML with `[engagement]` (`nome`, `autorizzato_da`,
  `riferimento`, `valido_dal`, `valido_fino`) and `[scope]` (`include`,
  optional `esclude`). Each entry is a strict network, an address or a host
  name pattern; anything else makes the whole scope invalid. An IPv4 include is
  no wider than /8 and all IPv4 includes together cover at most 2^24
  addresses ([`scope.rs:19-21`](../src/scope.rs#L19-L21 "PREFISSO_MINIMO_V4")). A target is admitted when no exclusion contains it and an
  included network does. Host name and IPv6 entries are validated but never
  match.
- Signature ([`firma.rs:1-14`](../src/firma.rs#L1-L14 "SSH"), [`firma.rs:30`](../src/firma.rs#L30 "NAMESPACE")): OpenSSH SSHSIG, namespace `httpx-cli`, verified
  in-process. Ed25519 keys only, hash sha512 or sha256. An `allowed_signers`
  line with any option other than `namespaces="..."` is not trusted.
- Trust root: `/etc/nonos-recon/allowed_signers`, fixed
  ([`firma.rs:40`](../src/firma.rs#L40 "allowed_signers")). On NONOS it must be
  under `/etc/nonos-recon`, a tree `vfs` seeds at boot and refuses to let any
  client create, change, rename or remove
  ([`userland/capsule_vfs/src/server/handlers/path/is_read_only.rs:21`](../../capsule_vfs/src/server/handlers/path/is_read_only.rs#L21 "READ_ONLY_ROOTS")).
  On Unix the file and every directory above it must be owned by root and not
  writable by group or others ([`firma.rs:16-17`](../src/firma.rs#L16-L17 "root")).

## What a probe does

One GET with `Connection: close` and `Accept-Encoding: identity`, reading at
most 256 KiB ([`sonda.rs:28`](../src/sonda.rs#L28 "RISPOSTA_MASSIMA"),
[`sonda.rs:89`](../src/sonda.rs#L89 "identity")). It reports the status, time, `Server`,
`Content-Type` and `Location` headers, body length and SHA-256, page title and
the technologies named by the headers and the generator tag of the page. A redirect
is reported, never followed ([`sonda.rs:3-9`](../src/sonda.rs#L3-L9 "Connection")). Connect and
answer each have 10 s ([`sonda.rs:27`](../src/sonda.rs#L27 "TEMPO_MASSIMO")); a target that
does not answer fails on its own and the run goes on. A backstop ends the
process if the whole run passes `10 s * (3n + 1)` for n targets
([`main.rs:193`](../src/main.rs#L193 "TEMPO_MASSIMO")); the log then has a start record and no end
record.

## Audit log

Each line is canonical JSON of `{"prec", "corpo", "hash"}`, where `hash` is
SHA-256 over the previous hash, a newline and the canonical record
([`audit.rs:1-4`](../src/audit.rs#L1-L4 "audit")). An anchor file `<log>.ancora` holds the line count and last
hash, and the whole log is verified against it before every append; a log that
fails stops the run ([`audit.rs:5`](../src/audit.rs#L5 "ancora")). On NONOS, which has no file locks, a lock file
`<log>.blocco` is created exclusively; one left by a run that died stops later
runs until it is removed. Records name the SHA-256 of the scope, its signer and key
fingerprint, the targets and the user (`nonos` on NONOS,
[`main.rs:147`](../src/main.rs#L147 "utente")).

## Exit codes

0 done, 2 usage, 3 a target outside the scope, 4 scope invalid (unreadable,
malformed, out of its dates, too wide, or not validly signed), 5 trust root
missing, 6 not confirmed, 7 audit log or probe failed ([`errors.rs:6-12`](../src/errors.rs#L6-L12 "OK")).
