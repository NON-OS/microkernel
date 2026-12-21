# nonos-harden: the verdict format, signing and exit status

This page covers the `nonos-harden-verdict/1` document, how a verdict is signed and checked, and the exit codes.

## The verdict format, `nonos-harden-verdict/1`

`--format json` prints the verdict as one JSON object, and `--out` writes it
the same way. If the meaning of any field changes, the format gets a new
number. It is never changed silently.

| field | meaning |
|---|---|
| `format` | always `"nonos-harden-verdict/1"` ([`nonos-harden/src/verdict/mod.rs:35`](../../nonos-harden/src/verdict/mod.rs#L35 "FORMAT")) |
| `tool` | `"nonos-harden <version>"` |
| `overall` | `"go"` or `"no-go"` |
| `verdict` | the one line: `GO` or `GO (development image, not a release)`, followed by `, N declared limit(s)` when checks carry limits; or `NO-GO: …` |
| `kind` | `"release"`, `"development"` or `"unknown"` |
| `limits` | how many limits the checks carry, in all |
| `release` | the release directory, as an absolute path |
| `record_sha256` | the SHA-256 of `nonos-release.json`, or `null` if it was not read |
| `tree` | the tree checked against, as an absolute path, or `null` |
| `tree_head` | the HEAD commit of the tree, or `null` |
| `signer` | the Ed25519 public key of the operator in hex when the verdict is signed, else `null` |
| `scope` | what the verdict covers (host checks only; nothing booted; [`nonos-harden/src/verdict/mod.rs:37`](../../nonos-harden/src/verdict/mod.rs#L37 "SCOPE")) |
| `checks` | one object per check, in run order: `id`, `status` (`pass`, `fail`, `not-run`), `reason`, and `limits` (only when there are any) |

The text form holds the same facts, in this order:

1. one line per check
2. the verdict line
3. one `  limit: <check>: does not cover <what>` line per limit

Control characters and bidirectional marks in any reason are replaced with
U+FFFD, so a hostile file name cannot rewrite your terminal
([`nonos-harden/src/verdict/text.rs:58-63`](../../nonos-harden/src/verdict/text.rs#L58-L63 "clean")).

## Signing

```
nonos-harden check --release out/ --out verdict.json --format json --sign-key ~/my.key
nonos-harden verify-signature --verdict verdict.json --signature verdict.json.sig --public-key <hex>
```

- **Key forms.** `--sign-key` takes your Ed25519 key in one of three forms: a
  32-byte seed file, 64 hex digits, or a nonos-sign `NONOSSK1` seed file. The
  key is read and vetted **before** any check runs
  ([`nonos-harden/src/plan.rs:56`](../../nonos-harden/src/plan.rs#L56 "check_with")). It is read once, at most 4 KiB of it, and the
  bytes read are cleared ([`nonos-harden/src/sign/key.rs:30-32`](../../nonos-harden/src/sign/key.rs#L30-L32 "read_regular")).
- **Refused keys.** The key is refused if it lies under `nonos-data/` or
  `nonos-bootloader/keys/`, or in the `.keys/` directory of a NONOS checkout.
  Links are followed first ([`nonos-harden/src/sign/refuse.rs:31`](../../nonos-harden/src/sign/refuse.rs#L31 "by_place")). It is also refused if its public key is any
  Ed25519 key published in `nonos-data/trust/keys/` of the tree, whether in a
  NONOSPK1 file or raw, as the kernel key is kept. Each published key file is
  read bounded and without following a link.
- **The signature file.** The signature (64 bytes, hex) is written to
  `FILE.sig` and covers the exact bytes of `FILE`. The verdict names the
  signer.
- **How files are written.** Each file is written into a new file created
  beside it under an unpredictable name, then renamed into place
  ([`nonos-harden/src/write.rs:45`](../../nonos-harden/src/write.rs#L45 "rename")). Nothing is
  ever written through a name or link someone planted there.
- **If writing fails.** If the verdict or the signature cannot be written,
  nothing is delivered. No unsigned file is left behind, and the exit status
  is 3.
- **Verifying.** `verify-signature` checks the signature with strict
  verification ([`nonos-harden/src/sign/verify.rs:51`](../../nonos-harden/src/sign/verify.rs#L51 "verify_strict")). It also checks that the verdict names the given key as its
  signer.

## Exit status

Each code is a constant in [`nonos-harden/src/exit.rs:22-33`](../../nonos-harden/src/exit.rs#L22-L33 "GO").

| code | meaning |
|---|---|
| 0 | GO over a release (for `verify-signature`: the signature verifies) |
| 1 | NO-GO |
| 2 | bad command line, a signing key refused, or a tree inside the release |
| 3 | the verdict could not be written or signed |
| 4 | the signature does not verify |
| 5 | GO over a development image: every check passed, but it is not a release |

The command line is read strictly
([`nonos-harden/src/cli/flags.rs:23`](../../nonos-harden/src/cli/flags.rs#L23 "read")). It refuses unknown, repeated or empty flags, and it refuses `--sign-key` without `--out`.
