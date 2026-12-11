# capsule_recon_probe

`recon_probe` is a scope-checked HTTP probe for authorised testing, built on
the std platform layer (`CAPSULE_BUILD_STD := std,panic_abort`). It sends one
HTTP/1.1 GET to each target address, but only after it has verified a signed
scope file and found every target inside it. Each run is recorded in a
hash-chained audit log. The scope, signature and audit formats and the exit
codes are those of the Python tools in `nonos_recon_core`, so one signed scope
and one log serve both; that Python code is not in this repository.

On NONOS the terminal runs it as `recon-probe` through the kernel tool
registry (`src/userspace/tool_capsules/first_party.rs`), with the arguments
of the caller; its output goes to that terminal.

## Usage

```text
recon_probe --scope FILE [--firma FILE] [--audit FILE] [--esegui] [--conferma] [--json] TARGET...
```

A run, in order (`src/main.rs`):

1. Read the scope file once (at most 1 MiB) and its signature (`--firma`, or
   `FILE.sig`; at most 64 KiB), verify the signature against the trust root,
   and parse the bytes that were verified.
2. Refuse the run if today (UTC) is outside the scope `valido_dal` and
   `valido_fino`, or if any target is malformed or outside the scope. Nothing
   runs when one target fails.
3. Without `--esegui`: print what would be probed, append a `dry_run` record,
   stop.
4. With `--esegui`: ask on the terminal for the engagement reference, or take
   `--conferma`. Without either, append `rifiutato` and exit. Otherwise append
   `avviata`, probe each address once, append `conclusa` with the results.

The audit log defaults to `recon-probe.audit.jsonl` in the working directory.
`--json` prints one JSON object per target on stdout and the rest on stderr.

## What it accepts

- Targets (`src/bersaglio.rs`): `http://A.B.C.D[:port][/path]`, `A.B.C.D:port`
  or `A.B.C.D`, with a strict dotted-decimal IPv4 address. Refused: `https`
  (there is no TLS), other schemes, host names (it never resolves a name),
  IPv6, whitespace, control characters, a leading `-`, `%`, `@`, `\` and a
  `#` fragment.
- Scope (`src/scope.rs`): TOML with `[engagement]` (`nome`, `autorizzato_da`,
  `riferimento`, `valido_dal`, `valido_fino`) and `[scope]` (`include`,
  optional `esclude`). Each entry is a strict network, an address or a host
  name pattern; anything else makes the whole scope invalid. An IPv4 include is
  no wider than /8 and all IPv4 includes together cover at most 2^24
  addresses. A target is admitted when no exclusion contains it and an
  included network does. Host name and IPv6 entries are validated but never
  match.
- Signature (`src/firma.rs`): OpenSSH SSHSIG, namespace `httpx-cli`, verified
  in-process. Ed25519 keys only, hash sha512 or sha256. An `allowed_signers`
  line with any option other than `namespaces="..."` is not trusted.
- Trust root: `/etc/nonos-recon/allowed_signers`, fixed. On NONOS it must be
  under `/etc/nonos-recon`, a tree `vfs` seeds at boot and refuses to let any
  client create, change, rename or remove
  (`userland/capsule_vfs/src/server/handlers/path/is_read_only.rs`). On Unix
  the file and every directory above it must be owned by root and not
  writable by group or others.

## What a probe does

One GET with `Connection: close` and `Accept-Encoding: identity`, reading at
most 256 KiB (`src/sonda.rs`). It reports the status, time, `Server`,
`Content-Type` and `Location` headers, body length and SHA-256, page title and
the technologies named by the headers and the generator tag of the page. A redirect
is reported, never followed. Connect and answer each have 10 s; a target that
does not answer fails on its own and the run goes on. A backstop ends the
process if the whole run passes `10 s * (3n + 1)` for n targets; the log then
has a start record and no end record.

## Audit log

Each line is canonical JSON of `{"prec", "corpo", "hash"}`, where `hash` is
SHA-256 over the previous hash, a newline and the canonical record
(`src/audit.rs`). An anchor file `<log>.ancora` holds the line count and last
hash, and the whole log is verified against it before every append; a log that
fails stops the run. On NONOS, which has no file locks, a lock file
`<log>.blocco` is created exclusively; one left by a run that died stops later
runs until it is removed. Records name the SHA-256 of the scope, its signer and key
fingerprint, the targets and the user (`nonos` on NONOS).

## Exit codes

0 done, 2 usage, 3 a target outside the scope, 4 scope invalid (unreadable,
malformed, out of its dates, too wide, or not validly signed), 5 trust root
missing, 6 not confirmed, 7 audit log or probe failed (`src/errors.rs`).

## Authority

`CAPSULE_REQUIRED_CAPS := 0x5D`: CoreExec, Network (its sockets, through
`net.sockets`), IPC, Memory and FileSystem (scope, signature, trust root and
audit log, through `vfs`). `CAPSULE_OPTIONAL_CAPS := 0x100`, Debug, asked only
by the lab run of a test image. The kernel copy of the grant is `CAPS` in
`src/userspace/capsule_recon_probe/mod.rs`; the tool registry spawns it with
exactly that, and refuses to run it for a caller that does not itself hold
those bits (`src/userspace/tool_capsules/bound.rs`). It reaches the kernel through the std layer `Mk*` calls; it
starts no process and touches no device. Its traffic goes in the clear: there
is no TLS.

## Where it runs

Feature `nonos-capsule-recon-probe`, service
`service:5210:tool.recon-probe`, reply
`reply:5211:endpoint.tool.recon-probe.reply`. No feature set in the root
`Cargo.toml` turns the feature on; an image has the probe only when its build
names it. A `vfs` built without `seed-recon-lab` seeds no trust root, and no
client can write one, so in such an image every run ends with exit code 5.

A test image built with `nonos-recon-probe-lab` runs it once at boot
(`src/userspace/capsule_recon_probe/lab.rs`) against `http://10.0.2.2:18082/`
with `--esegui --conferma --json`, using the scope, signature and trust root
that a development `vfs` seeds from `userland/capsule_vfs/testassets/recon-lab`
(scope `10.0.2.2/32` only). The `traccia` feature, on in a development image,
prints each stage of a run on stderr.

## Tests

Unit tests in `src/` cover dates, targets, scope parsing, signature checks,
the audit chain and response parsing. `tests/fine_a_fine.rs` runs the binary
end to end on loopback with real `ssh-keygen` signatures and an HTTP listener
on 127.0.0.1, and has the Python core read the log it writes. It needs the
`radice-di-prova` feature (which lets the trust root come from
`NONOS_RECON_PROBE_TEST_TRUST_ROOT` and says so on every run), `ssh-keygen`,
`python3`, and the Python core at `NONOS_RECON_CORE` or `../../core`; without
the core the test fails.
