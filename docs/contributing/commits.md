# Commits

How a NONOS commit is written: the subject line, the body, and what a commit leaves out.

## The subject line

- It starts with the area the change touches and a colon. The area is the component as the tree names it, usually in lower case: `nvme:`, `iommu:`, `futex:`, `rtl8821ce:`, `capsule_browser:`, `docs:`.
- After the colon comes a short imperative summary of the change: `nvme: retry without the host memory buffer after a failed enable`.
- It has no full stop and stays within 72 characters.

## The body

The body is wrapped at 72 columns and written in the present tense. It says:

1. What was wrong or missing, in terms of the system: the file, the behaviour, the input that reaches it.
2. What the change does: the files, the behaviour, and the log line it prints if it prints one.
3. How it is checked: the [proof crate](../overview/glossary-peer-list.md#proof-crate) or test that covers it.

A change that closes a finding of the public audit ends with a trailer that names it:

```
Fixes: NKA-2026-101
```

One body in full:

```
browser: reject control bytes in the request target

The URL parser trimmed only the ends of an address and kept its path
as given, so a CR or LF in an href or src reached the request line and
could start a header or a second request. Control bytes in the path,
query or host now fail the parse.

Fixes: NKA-2026-101
```

## What a commit leaves out

- Key material of any kind. The flake build never holds a key; signing happens in the [seal](../overview/glossary-rollback-index.md#seal), a separate step (`seal`, [Makefile](../../Makefile#L11 "seal")). [Signing and publisher keys](../userland/signing-and-publisher-keys.md) explains where keys live.
- Unrelated changes. One concern per commit; a formatting pass over files the change does not otherwise touch goes in a commit of its own, or nowhere.
- Trailers other than `Fixes:`.

## History shape

The history of `main` is linear. Rebase a branch onto `main` rather than merging `main` into it.

`.gitattributes` gives `nonos-ci/run-static-checks.sh` the `union` merge driver, so two branches that each add a gate to it combine without a conflict ([.gitattributes](../../.gitattributes#L1 "union")). A union merge keeps the lines of both sides, so read the merged script before a push.

## Before a push

`nonos-ci/local-checks.sh` runs the checks a change passes before review, and `nonos-ci/ci-local.sh` runs them together with the Linux jobs of the CI workflows. See [Review](review.md).

## See also

- [Contributing](README.md)
- [Review](review.md)
- [Tests and proofs](tests-and-proofs.md)
- [Code style](code-style.md)
