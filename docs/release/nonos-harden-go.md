# nonos-harden: what GO means

This page lists what a GO verdict establishes about a sealed release.

## What GO means

GO means all of these were true when the command ran:

1. **Every check passed.** All 13 checks below ran, and every one passed
   ([`nonos-harden/src/plan.rs:30`](../../nonos-harden/src/plan.rs#L30 "STEPS")).
2. **The sealed bytes match the record.** Every artifact the release record
   seals has exactly the bytes the record names. A sealed directory holds
   exactly the files listed, no more and no fewer. Links, FIFOs and other
   special files are refused, and every file is opened once, without
   following a link.
3. **The kernel that boots is signed.** The kernel carries the release
   signature the loader checks, and both halves of it, Ed25519 and
   ML-DSA-65, verify under the kernel public keys in the tree, read as the
   seal writes them: `kernel_signing_ed25519.pub` is the raw 32-byte key (the
   loader build takes its last 32 bytes), and `kernel_mldsa65.pub` is a
   nonos-sign NONOSPK1 file ([`nonos-harden/src/release/kernel_keys.rs:27`](../../nonos-harden/src/release/kernel_keys.rs#L27 "ED_PUB")). The bytes
   verified are the bytes the record seals as `kernel`. The ESP
   `kernel.bin` is those same bytes. The rollback index is the one the record
   names, and a record that names none fails. The NONOSIMG footer is exactly
   what embed-trailer writes, reserved bytes included, and the attestation
   trailer is not empty.
4. **The kernel keys are those of the commit.** For a release, the tree kernel
   public keys (`nonos-data/trust/keys/kernel_*.pub`) are the ones in the
   commit of the receipt. The throwaway of a development image keys pass only as a
   stated limit.
5. **The tree is the release source.** HEAD is the commit of the receipt or a
   later one. Every tracked file on disk has the bytes, kind and executable
   bit that commit records, and no file it lacks is present. Differences are
   allowed only under `nonos-data/trust/`, `nonos-data/market/` and
   `nonos-data/models/`, which is where the seal stages what it writes
   ([`nonos-harden/src/tree/source.rs:30`](../../nonos-harden/src/tree/source.rs#L30 "STAGED")).
   - The files are hashed by nonos-harden itself, as git hashes a blob, so
     git filters, index flags and rename detection cannot hide a change.
     Git runs with no system or global configuration
     ([`nonos-harden/src/tree/git.rs:41`](../../nonos-harden/src/tree/git.rs#L41 "GIT_CONFIG_NOSYSTEM")).
   - Two kinds of directory are not walked: those named `target` (cargo build
     output) and those named `__pycache__`
     ([`nonos-harden/src/tree/untracked.rs:29`](../../nonos-harden/src/tree/untracked.rs#L29 "SKIP_ANYWHERE")). The verifiers nonos-harden starts
     never read them: cargo builds into the scratch space of the run, and
     Python caches its bytecode there.
6. **The verifiers pass of the tree.** These are:
   - `nonos-verify` hygiene, trust-chain and supply-chain (built with
     `--locked`)
   - `python3 tools/nix/inputs.py --check`
   - the verify matrix static-checks and proof-crates rows

A GO always carries at least one limit, so it reads with a count. For a
release, exiting 0:

```
GO, 1 declared limit
  limit: release.sealed: does not cover the loader, the ESP other files and the USB and ISO images, past being the bytes the release record names: the record is not signed
```

A development image that passes exits 5, not 0
([`nonos-harden/src/exit.rs:33`](../../nonos-harden/src/exit.rs#L33 "DEV_GO")), and reads `GO (development image, not a release)`
([`nonos-harden/src/verdict/decide.rs:27`](../../nonos-harden/src/verdict/decide.rs#L27 "DEV_GO")), followed by its count of limits:

```
GO (development image, not a release), 4 declared limits
  limit: release.sealed: does not cover the loader, the ESP other files and the USB and ISO images, past being the bytes the release record names: the record is not signed
  limit: release.receipt: does not cover the sealing tree held changes beyond <commit> (the seal stages its trust set first)
  limit: tree.source: does not cover the public keys of the kernel are this development tree, not commit <commit>'s
  limit: verify.trust-chain: does not cover per-capsule field assertions (it needs: expose DecodedManifest fields …)
```

The count is what makes a limited GO impossible to mistake for a plain one.
Each limit is listed right under the verdict line.
