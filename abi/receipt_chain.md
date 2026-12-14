# NRC v1: the receipt chain

A receipt says how a program came to be running on a machine. It goes from
the tests a person approved to the TPM quote of the machine that ran it.
Each step names the one before it by hash. Change any byte, and the step
that byte belongs to stops checking, and so does every step after it.

The byte layout is in [receipt_chain.toml](receipt_chain.toml). It is the
fifth shared interface, beside the engine ABI (`engine.toml`), the task
graph (`task_graph.md`), the event log (`event_log.md`) and the payment ABI
(`NOX_WORK_V1.md`). These are its users:

- the agent loop and `nonos dev build` write it;
- `nonos-verify <receipt>` checks it, and the Agora runs that check before
  every install;
- the proofs panel and the seals of the city open it.

## 1. The seven links

| # | link | what it holds | what it must agree with |
|---|---|---|---|
| 1 | `tests` | the task graph hash, the seal root, the prompt hash | the sealed tests the user approved (`task_graph.md` section 3) |
| 2 | `source` | the tree hash, the commit id | link the tests of 1 are in the tree, at their sealed hashes |
| 3 | `build` | the BLAKE3 of the ELF, the toolchain, the recipe, the inference records | the tree of link 2 |
| 4 | `proofs` | the Lean proof sources' tree hash, the axiom profile digest, theorem, extra-axiom and sorry counts | the same source tree as link 2; sorry count 0 |
| 5 | `admission` | the 65-byte PCR 14 event body, the identity certificate | link 3 ELF, as the kernel measured it at spawn |
| 6 | `results` | one outcome per sealed test, run against link 3 ELF | link the seal root of 1, every test, each once |
| 7 | `quote` | the NONOSATT v6 attestation document, or the NONOSPUB v1 publish document | the chain head after link 6: the challenge of the first, the head of the second |

A program a person wrote has no task graph. Its link 1 has origin 1. The
graph and prompt hashes are zero, and the seal root covers the tests that
came with its source. A program with no tests has seal count 0 and an empty
link 6. Such a receipt still checks, and every reader shows it as "no tests".
Nothing is ever shown as passed when it was not run.

## 2. Encoding

All integers are little-endian, as in the rest of the ABI. A text field is
a `u16` length and then that many bytes of UTF-8, with at most 1024 bytes.

- Header, 16 bytes: `NONOSRCP`, version `u16` = 1, link count `u16` = 7,
  and a reserved `u32` = 0.
- Link, an 8-byte head and then its body. The head is `kind u16`, a
  reserved `u16` = 0, and `len u32`. Links come in kind order, 1 to 7, each
  exactly once. A body is at most 1 MiB, which is the most log a NONOSATT
  document carries.
- Attachments (a proof bundle only, section 5) follow link 7.

A reader refuses all of these:

- a version it does not know;
- a link out of order, missing or repeated;
- a reserved field that is not zero;
- a body with bytes left over, or one that is cut short;
- a closed value outside its set;
- a text field that is not UTF-8.

## 3. The chain

The hashes of All the chain are BLAKE3-256. `|` is concatenation.

- `L0` = BLAKE3(`NONOS.receipt.genesis.v1` | the 16 header bytes)
- `Li` = BLAKE3(`NONOS.receipt.link.v1` | `L(i-1)` | link i head | link the body of i)
- the chain head is `L6`. The machine quotes it: link the document of 7 is
  made with `L6` as its challenge, so the signature of the TPM covers links 1 to 6
  through `qualifying_data` (`src/security/attest_doc/binding.rs`).
- the receipt id is `L7`. The Agora lists it, the seal of the city carries it,
  and a NEVL `receipt` event names it.

Link 3 `recipe_digest` names how the toolchain was asked to build:

- `recipe_digest` = BLAKE3(`NONOS.receipt.recipe.v1` | argv | env)
- `argv` is a `u16` count and then each argument, in the order given, as a
  text field. The first is the program run.
- `env` is a `u16` count and then each variable as the text `NAME=value`,
  sorted by byte order, so an environment given in another order is the same
  recipe. A name holding `=` has no recipe, as two environments would read
  alike.

The toolchain has its own digest beside it, so the recipe names no
toolchain bytes. `nonos dev build` recipes and the digest are
`userland/nonos_dev/src/recipe.rs`.

## 4. What a checker does, link by link

Each step either passes or fails with the link name and the field that
failed. The checker reports the first failure and also every step after it,
marked as not reached. It runs offline.

1. `tests`: the seal count and the seal root are present. With the bundle
   test files, it recomputes the seal root from them.
2. `source`: with the source of the bundle, it recomputes the tree hash, and
   checks that every sealed path is in it at its sealed hash.
3. `build`: the tree hash equals link 2. With the ELF of the bundle, BLAKE3
   of it equals `elf_digest`. The digest of each inference record is that of an
   attached record (the Tide engine, proof by re-execution).
4. `proofs`: `sorry_count` is 0, and `extra_axioms` is the count the
   axiom profile lists beyond `propext`, `Classical.choice` and `Quot.sound`;
   every reader shows that count beside the seal. With the bundle proof
   sources, the checker recomputes `lean_tree_hash` and, where the Lean
   toolchain named in `toolchain` is present, runs the extraction drift check
   against the tree of link 2, `lake build`, and `check_axioms.sh`, and compares
   the profile with `profile_digest`. Without the toolchain this step checks
   the digests only, and says so; it never reports the proofs as re-checked.
5. `admission`: SHA-256 of `cert` equals the first 32 bytes of the body. The
   kind byte is 1, 2, 3 or 4, and it is shown exactly as it is. With the
   the trailer of the bundle, SHA-256 of it equals the verifier digest, and its STARK
   proof verifies (`nonos-proof-verify`) for `elf_digest`.
6. `results`: the seal root equals link 1, the ELF digest equals link those of 3,
   and the outcomes cover every sealed path, in path byte order, each once.
   The link passes only when every outcome is pass.
7. `quote`: the document parses and its quote verifies (`attest_receipt`,
   `nonos-attest-path`, never a second parser). Its qualifying data folds
   `L6`. Replaying its event log gives the quoted PCR 14, and the log holds
   link the body of 5. If the program is still running, the document registry
   holds an entry whose measurement is `elf_digest`, and its capabilities are
   the ones shown.
   A document that begins `NONOSPUB` is a publish document
   ([ADR 0003](../adr/0003-publish-time-quote.md)), read on its own path
   (`userland/nonos_receipt_check/src/steps/quote_publish.rs`): link 5 is of
   kind 4 with no certificate, links 1 to 6 are the receipt `nonos dev
   build` writes for the four values they carry (`build_shape` of
   `nonos_receipt`), its head is `L6`, and its quote over PCR 8 and 9 binds
   that head and the developer key and is signed by the publish key it
   names. The step passes with the note "quoted at publish, key not
   certified" and both PCR values.

Being proven at kind 4 does not make a program vendor software. Every reader
prints the kind as kind 4.

## 5. Proof bundles

A bundle is a receipt followed by attachments, so that a stranger can run
every step above with no network. An attachment is `kind u16`, a reserved
`u16` = 0, `len u32`, and then its bytes. The kinds are listed in the toml.
Each kind appears at most once, except test files and inference records.
Nothing leaves the machine as a bundle without the yes of the person, typed on
the trusted console path. A bundle can go out anonymously through
`capsule_prove`.

## 6. What this is not

Link 4 says which theorems held for this source tree and on which
assumptions. It does not say the kernel is correct beyond those theorems,
and no reader may present it that way.

The inference records of Link 3 prove AI work by re-execution. In deterministic
mode (`engine.toml`), a machine of the same CPU class re-runs the record and
gets the same token stream. This is not a zero-knowledge proof of inference.
No reader, page or message may call it one.

A receipt shows that this happened once, not that it is happening now. Its
only challenge is `L6`, made from its own links: no nonce from the reader,
no epoch, and no TPM clock or reset count compared. An old receipt checks
as well today as on the day it was made. A reader that needs freshness, such
as an install check made online, asks the machine for a new quote over its
own nonce and checks that quote; it never takes a receipt as proof of what
runs now.
