# Contributing to NONOS: Make a change

Part of [Contributing to NONOS](README.md).

## Make a change

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    A[Edit the code] --> B[Run its proof crate]
    B --> C[Run the static checks]
    C --> D[Run nix flake check]
    D --> E[Open a pull request]
    E --> F[CI runs]
    F --> G[Review]
    G --> H[Merge]
    F -- a check fails --> A
    G -- changes asked for --> A
```

1. Edit the code, following [Code style](code-style.md).
2. Run its proof crate: the [proof
   crate](../overview/glossary-peer-list.md#proof-crate) that compiles the
   source you changed and tests it on the host.
3. Run the static checks that read the whole tree. Most compare against a
   [baseline](../overview/glossary-amnesic-boot.md#baseline) that may only
   shrink.
4. Run `tools/nonos-unit-check`, then `nix flake check` or `make check`,
   before you push.
5. Open a pull request against `main`.
6. CI runs the workflows that [Review](review.md) lists.
7. Review follows. Reviewers ask for evidence: a serial log, a failing proof, a
   diff.
8. Merge. A maintainer merges the pull request.

For step 4, `tools/nonos-unit-check` holds the commits you are about to push:
rustfmt, the line limit, no new `#[allow]`, no key material, and
`tools/nix/inputs.json` current (`python3 tools/nix/inputs.py --check`), as its header lists ([FMT](../../tools/nonos-unit-check#L28 "FMT") to [INPUTS](../../tools/nonos-unit-check#L34 "INPUTS")). A
change that adds a file a crate reads, or a crate, carries the regenerated
`inputs.json` in the same commit; run `python3 tools/nix/inputs.py` and commit
what it writes.

For step 2, `tools/nix/inputs.json` lists the paths each crate reads, so this
prints the proof crates that read a given file:

```
python3 -c "import json,sys; f=sys.argv[1]; d=json.load(open('tools/nix/inputs.json')); print(' '.join(k for k,v in d.items() if k.endswith('_proofs') and any(f==p or f.startswith(p+'/') for p in v['include'])))" src/ipc/nonos_inbox/budget/
```

For that file it prints every proof crate that mounts it, `userland/kernel_proofs`
among them; an empty line means no proof crate reads the file. [Tests and proofs](tests-and-proofs-proof-crates.md#proof-crates) gives
the command that runs one crate, and [Static
checks](tests-and-proofs-static-checks.md#static-checks) the commands for step 3.
