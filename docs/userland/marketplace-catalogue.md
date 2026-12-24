# The marketplace catalogue

How a curated Linux app becomes a schema-3 Marketplace listing that carries its own box, and how to add one.

## What a listing carries

A catalogue app is an Alpine v3.20 package. Its release pins the BLAKE3 of the `.apk`. It also carries a `guest_policy`, the 256-byte box of the plan, written for the exact program the installer will record (`install/market/choose.rs`):

- `usr/bin/<package>` when the package has a regular file there;
- else its first ELF under `usr/bin`, in archive order;
- or, for a package of many programs, the one its recipe names as `program` (monero `usr/bin/monero-wallet-cli`).

On the device a market install records the program whose bytes its policy names: of the names under `usr/bin` whose last copy is an ELF of those bytes, `usr/bin/<package>` if it is one, else the first in archive order. A policy naming bytes the package does not carry records nothing, and the install is refused. The generator holds the `program` of a recipe to that same rule and refuses one that would lead the device to another name (`tools/nonos_market_catalogue/apk.py`, `chosen_by_bytes`).

The bytes hashed are the last copy of that name, which is the one that lands. A package whose `usr/bin/<package>` is not an ELF is refused, never passed over (`tools/nonos_market_catalogue/apk.py`, `program`).

The policy listing and release ids are derived from the publisher key by `marketplace_abi` rule, so the policy gate of the market answers Valid. A schema-3 Linux release without a policy answers Missing and can never be installed. Every catalogue listing is free (`settle_mode` 0): it needs no bond, binding or ReleaseAttest.

init asks the market for the release policy (`OP_GET_LINUX_POLICY`, I-C5) and hands it to the installer, which binds it to the app program. A policy the market does not vouch for refuses the install, and no listed package from an index installs without one (`userland/capsule_linux/src/linux/install/market/run.rs`, `install_from`). Each release note says so ([`tools/nonos_market_catalogue/catalogue.py:30`](../../tools/nonos_market_catalogue/catalogue.py#L30 "NOTE"), `NOTE`).

The policy of a market release names one program, the one its listing starts. Every other ELF of that package is held: the installer writes an unvouched policy beside each one before its bytes land, and the program gets its real policy only once that policy is bound. So no ELF of the listed package starts outside its box at its installed path. That holds if its install is cut off, and if an uninstall leaves some of it behind (`userland/capsule_linux/src/linux/install/market/minted.rs`). The other programs of the package are refused at their installed paths until they have a policy of their own. In 0.9.3 those are git HTTP and SSH helpers, age `age-keygen` and flac `metaflac`, and their listings say so.

The box is kept by path, so three ways around it are open today. Each ends in the default box of the project: the terminal, the person home, exec, every Linux call and no network.

- **Dependencies:** a listed package dependencies install unheld (tig pulls git, bat pulls less, vim pulls xxd), and each runs in the default box.
- **A copy:** a held ELF copied to another path along with its trailer.
- **The loader:** `/lib/ld-musl-x86_64.so.1 <program>`, because the loader gate checks only the trailer.

The fix is to tie a policy to the hash of the program, not its path, so that a copy or a loader exec keeps its box.

Nothing is listed until the generator has authenticated it as the device does, under the Alpine keys the device pins: [Catalogue authentication](marketplace-catalogue-authentication.md).

## Parts

- [The recipes file, listed arguments, extra packages, generating listings and the lock](marketplace-catalogue-recipes.md)
- [Apps built from source, and the release binary of upstream](marketplace-catalogue-from-source.md)
- [Catalogue authentication](marketplace-catalogue-authentication.md)

## Adding an app

1. Check that the package is in Alpine v3.20, that its licence is on the allowlist, and that it needs nothing the platform lacks: no program over 256 MiB ([`userland/capsule_linux/src/linux/program_max.rs:27`](../../userland/capsule_linux/src/linux/program_max.rs#L27 "PROGRAM_MAX"), [`tools/nonos_market_catalogue/apk.py:24`](../../tools/nonos_market_catalogue/apk.py#L24 "MAX_IMAGE")), no inbound network. A pseudo-terminal is there (`/dev/ptmx` and `/dev/pts/N`, see [the Linux personality](linux-personality-guest.md#pseudo-terminals)), but no app has yet run on one.
2. Add its recipe with the narrowest mask it works in.
3. Run the generator and the documents step, and commit the new document.
4. Run once with `--update-lock` and commit the lock with the recipe.
5. After the boot runs (docs/market/catalogue-boot-plan.md), run `python3 -m nonos_market_catalogue.verdict --write APP=LOG ...`. It checks each log, one per run:
   - the app installed in its box;
   - no policy refusal;
   - the workload ended well, with a process exiting status 0 and none exiting otherwise or on a signal;
   - exactly one measured set, the app.

   It then writes the union of the runs' sets into the recipe (`tools/nonos_market_catalogue/verdict_run.py`, `run_verdict`).

## Proofs

`python3 -m unittest discover -s tools/nonos_market_catalogue -t tools` runs these. It needs `b3sum` (BLAKE3) on the PATH, as the generator does, because the listings carry its digests. Without it the suite stops at once with one line saying so, and skips nothing (`tools/nonos_market_catalogue/__init__.py`, `load_tests`).

- **A real package:** `vectors/` holds one real Alpine package (CC0-1.0) and its signed index record. RSA verification and the package chain are tested against the signature of Alpine, and a test key covers the padding and length rules.
- **Hostile inputs:** tests for every refusal: gzip, tar, pax, the chain, the index, names, recipes, documents, fetches and the run.
- **A seeded fuzz sweep:** `test_fuzz.py`, over every parser of untrusted input. Use NONOS_FUZZ_ITERS and NONOS_FUZZ_SEED for a long run.
- **Mutants:** `test_mutants.py` applies each of the 280 mutants in `tools/nonos_market_catalogue/mutants.json` (count read from the file on 2026-12-24) to a copy of the tree. The suite must fail on every one and pass on the unmutated copy. A mutant that hangs the suite counts as killed after 120 s ([`tools/nonos_market_catalogue/test_mutants.py:55`](../../tools/nonos_market_catalogue/test_mutants.py#L55 "timeout")).
