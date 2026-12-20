# Developer tools

The developer tools of NONOS are the Terminal commands that build and publish an app on the machine itself, the git client the Terminal runs, the SDK crates an app links, and the host tools that build images, drives and capsules. 0.9.4 adds `nonos dev` (new, grant, confirm, build, run, publish), git diff, merge, rebase, status, fetch and pull with credentials the keyring holds, the packages drive that carries a toolchain to `/pkg`, and a development image that builds in minutes with throwaway keys.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    T[Terminal nonos dev]:::ring3
    W[app.manifest in plain words]:::ring3
    B[offline Linux box build]:::ring3
    D[packages drive /pkg]:::trusted
    S[MkLocalSign]:::ring0
    X[caps past LOCAL_CEILING]:::refused
    R[receipt and recipe digest]:::trusted
    A[Agora listing, local]:::ring3
    Y[keyring devkey and gitcred]:::ring3
    G[nonos_git]:::ring3
    O[remote over Tor]:::ring3
    T -->|manifest lines| W
    W -->|capability bits| S
    S -->|bits beyond the ceiling| X
    T -->|app sources| B
    D -->|rustc, cargo, sysroot| B
    B -->|program and recipe| R
    R -->|start tag and developer root| A
    T -->|publish proposal| Y
    Y -->|token for host and path| G
    G -->|fetch, push packs| O
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## New in 0.9.4

### nonos dev

- **`nonos dev new NAME LANGUAGE`** makes an app folder from a template for Rust, C, Go or Python ([`new.rs:30`](../../../userland/capsule_terminal/src/command/builtin/dev/new.rs#L30 "new"), [`lang.rs:21`](../../../userland/nonos_dev/src/lang.rs#L21 "Language")). Its `app.manifest` names what the app needs and may ask for in plain phrases, each one grant a person can read ([`words.rs:36`](../../../userland/nonos_dev/src/words.rs#L36 "WORDS")); anything the manifest does not say whole is refused with its line and why.
- **`nonos dev grant` and `confirm`** grant one capability the manifest says the app may ask for, at the console ([`grant.rs:33`](../../../userland/capsule_terminal/src/command/builtin/dev/grant.rs#L33 "grant")).
- **`nonos dev build`** runs the toolchain of the packages drive (`/pkg/bin`) as a Linux program in an `offline` box, the sources sent in and the program kept ([`build.rs:36`](../../../userland/nonos_dev/src/build.rs#L36 "TOOLCHAIN_BIN")). It writes a receipt beside the program ([`receipt.rs:41`](../../../userland/nonos_dev/src/receipt.rs#L41 "receipt")) whose build link carries the digest of the recipe the toolchain ran ([`recipe.rs:34`](../../../userland/nonos_dev/src/recipe.rs#L34 "RECIPE_DOMAIN")).
- **`nonos dev run`** starts the build under a local tag. The kernel tags a local build only inside `LOCAL_CEILING`, and a manifest asking more is told which phrases are beyond it ([`local.rs:31`](../../../userland/nonos_dev/src/local.rs#L31 "LOCAL_CEILING")); the start blob carries the working directory and arguments as nonos-std reads them ([`start.rs:29`](../../../userland/nonos_dev/src/start.rs#L29 "start_blob")).
- **`nonos dev publish`** lists the build in the Agora under Community ([`userland/capsule_terminal/src/command/builtin/dev/publish.rs:44`](../../../userland/capsule_terminal/src/command/builtin/dev/publish.rs#L44 "prepare")): `nonos_dev_listing` makes the proposal the keyring signs and seals it into a one-entry index ([`seal.rs:46`](../../../userland/nonos_dev_listing/src/seal.rs#L46 "proposal")), and `nonos_devkey` carries the key, publish and withdraw requests to the keyring ([`client.rs:57`](../../../userland/nonos_devkey/src/client.rs#L57 "publish_request")).
- **Developer roots.** `nonos_dev_root` gives the root and trailer of one app built here, which the spawn gate folds against ([`lib.rs:25`](../../../userland/nonos_dev_root/src/lib.rs#L25 "app_proof")); another machine checks a release in five steps before it enrols that root ([`userland/nonos_dev_release_check/src/check.rs:51`](../../../userland/nonos_dev_release_check/src/check.rs#L51 "check")).

### git in the Terminal

`nonos_git` grows from clone, commit and push to the daily commands, each tested against git on the host:

- `git diff` of the work tree, the index and commits ([`diff.rs:49`](../../../userland/nonos_git/src/repo/diff.rs#L49 "diff")); `git status` with upstream, merge and rebase state ([`userland/nonos_git/src/repo/status/mod.rs:52`](../../../userland/nonos_git/src/repo/status/mod.rs#L52 "StatusHead")).
- `git merge` with a three-way merge of each file as xdiff does it ([`merge/mod.rs:77`](../../../userland/nonos_git/src/repo/merge/mod.rs#L77 "merge"), [`file.rs:47`](../../../userland/nonos_git/src/merge/file.rs#L47 "Merged")); `git rebase` as the default merge backend replays commits ([`rebase/mod.rs:86`](../../../userland/nonos_git/src/repo/rebase/mod.rs#L86 "rebase")).
- `git fetch` with shallow history ([`shallow_file.rs:34`](../../../userland/nonos_git/src/repo/fetch/shallow_file.rs#L34 "read_shallow")) and `git pull --ff-only` ([`pull.rs:33`](../../../userland/nonos_git/src/remote/pull.rs#L33 "pull_ff")); push sends deltas the client now encodes ([`encode.rs:96`](../../../userland/nonos_git/src/pack/delta/encode.rs#L96 "encode")).
- **Credentials.** `nonos_gitcred` keeps a token for one host and path prefix, bound to one workbench, released only to the Terminal while consent holds and never written in the clear ([`lib.rs:17`](../../../userland/nonos_gitcred/src/lib.rs#L17 "credentials")); the table holds 16 slots ([`table.rs:30`](../../../userland/nonos_gitcred/src/table.rs#L30 "SLOTS")), and the Terminal sends the token with HTTPS requests and wipes it after ([`credential.rs:27`](../../../userland/capsule_terminal/src/git/transport/credential.rs#L27 "wipe")).

### Images, drives and capsules

- **`tools/nonos-dev-image`** builds a development image to boot and test with no real key ([`nonos-dev-image:18`](../../../tools/nonos-dev-image#L18 "development")), now from the files the checkout still tracks, with `--with-feature` for extra kernel features such as a test capsule ([`cli.py:25`](../../../tools/nonos_dev_image/cli.py#L25 "with-feature")).
- **The packages drive.** `nonos_pkg_drive` defines a read-only drive whose header carries Ed25519 and ML-DSA-65 signatures and whose every chunk is checked before use ([`lib.rs:17`](../../../userland/nonos_pkg_drive/src/lib.rs#L17 "drive")); `tools/nonos-drive-pack` packs a directory into one ([`main.rs:110`](../../../tools/nonos-drive-pack/src/main.rs#L110 "main")), and `tools/nonos_dev_drive.py` packs the musl-hosted Rust toolchain, the native sysroot and the pip wheel for `/pkg` with the development keys ([`nonos_dev_drive.py:16`](../../../tools/nonos_dev_drive.py#L16 "toolchain")).
- **Capsule checks.** `tools/nonos-preflight` checks every image configuration on the host ([`__init__.py:16`](../../../tools/nonos_preflight/__init__.py#L16 "preflight")); `tools/nonos-capsule-blobs` links capsule pieces as objects and checks the linked kernel holds them byte for byte ([`nonos-capsule-blobs:17`](../../../tools/nonos-capsule-blobs#L17 "kernel")); `tools/nonos-native-check` refuses a program with a Linux trap of its own ([`nonos-native-check:10`](../../../tools/nonos-native-check#L10 "traps")); `tools/nonos-dev-floor-approve` approves the writes of the rollback floor on a development image under QEMU ([`nonos-dev-floor-approve:18`](../../../tools/nonos-dev-floor-approve#L18 "floor")).

### SDK

The `nonos_std` crate of the SDK makes `MutexGuard` Sync only when `T` is ([`mutex.rs:63`](../../../userland/sdk/nonos_std/src/sync/mutex.rs#L63 "_shared")) and `OnceLock::get_or_init` wait for a racing set ([`oncelock.rs:65`](../../../userland/sdk/nonos_std/src/sync/oncelock.rs#L65 "waits")); its TCP stream over Tor is renamed from the earlier anonymity network name.

### Tools on a development image

The Terminal offers the test tools a development image carries, and grants LocalSign and ProcessSpawn there so `nonos dev run` can start a build ([`Capsule.mk:28`](../../../userland/capsule_terminal/Capsule.mk#L28 "LocalSign")). The runtimes and test capsules a developer runs are on [runtimes-and-compilers.md](runtimes-and-compilers.md).

## Changed

- Git in the Terminal reads the token from the keyring for each HTTPS request ([`with_credential.rs:24`](../../../userland/capsule_terminal/src/git/transport/with_credential.rs#L24 "authorized")).
- The tool registry of the kernel is split into listed apps, first-party tools and the list that joins them ([`registry.rs:24`](../../../src/userspace/tool_capsules/registry.rs#L24 "embedded_tools")).

## Status and limits

- **A4.1-3** built (no gate log recorded): `nonos dev new`, `grant`, `confirm` on a booted image. **A4.2** open: `nonos dev build` compiles on the machine and signs. **A4.4-8** open: developer root, local prover, install, open, publish to a second machine.
- **O-R15** open: `nonos dev` end to end on a booted image. **O-R16** open: an SDK and documentation an outside developer follows. **O-A13** open: editor with language servers.
- **O-K14** open: `nonos dev run` on a release Terminal; this release ships the design only.
- **E8** open: a `nonos dev build` receipt has an empty link 7 and fails at the quote until `nonos dev publish` quotes it; the quoted receipt passes, noted as quoted by a key not certified.

## Check it yourself

```sh
cargo test --manifest-path userland/nonos_git/Cargo.toml
cargo test --manifest-path userland/nonos_dev/Cargo.toml
cargo test --manifest-path userland/nonos_dev_listing/Cargo.toml
cargo test --manifest-path userland/nonos_dev_release_check/Cargo.toml
cargo test --manifest-path tools/nonos-drive-pack/Cargo.toml
tools/nonos-dev-image --profile qemu
tools/nonos-preflight
```
