# nonos-harden: one GO or NO-GO before an image touches a machine

`nonos-harden` is a host command. It runs the verifiers this tree holds over
one sealed release and prints one verdict: **GO** or **NO-GO**, with every
check behind it and the reason each one gives. You can sign the verdict with
your own Ed25519 key. It is never signed with a NONOS key.

```
nonos-harden check --release DIR [--tree DIR] [--format text|json]
                   [--out FILE [--sign-key KEY]]
nonos-harden verify-signature --verdict FILE --signature FILE --public-key KEY
nonos-harden --help | --version
```

Build it with `cargo build --release --manifest-path nonos-harden/Cargo.toml`.
Run it from the checkout that built the release, or pass `--tree`. A
development image from `tools/nonos-dev-image` is built in
`target/dev/tree`, a git repository with throwaway keys, so check it with
`--tree target/dev/tree`.

## What is trusted, and what is not

- **The release directory is untrusted.** That covers everything in it: the
  record (`nonos-release.json`), the receipt, the kernel, the ESP and the
  images. Every file there is opened as a regular file, without following a
  link ([`nonos-harden/src/release/read.rs:29`](../../nonos-harden/src/release/read.rs#L29 "open_regular")). Nothing in it signs the record.
- **The tree is a checkout the operator owns.** Its git store (`.git`) is
  trusted to hold the commits it holds. `tree.source` then shows the files on
  disk are those of that commit, except where the seal stages what it writes.
- **The tree is never taken from inside the release.** A tree at or inside
  the release directory is refused (exit 2), whether it was given with
  `--tree` or found from where the command runs
  ([`nonos-harden/src/tree/mod.rs:53`](../../nonos-harden/src/tree/mod.rs#L53 "choose")). A release cannot
  bring the verifiers that judge it.

## Parts

- [What GO means](nonos-harden-go.md)
- [What GO does not mean, and declared limits](nonos-harden-limits.md)
- [NO-GO, and the checks in the order they run](nonos-harden-checks.md)

## The verdict, signing and proofs

[nonos-harden-verdict.md](nonos-harden-verdict.md) gives the verdict format, how a verdict is signed and checked, the exit status, and how the crate is proved, with every mutant and the proof that catches it.
