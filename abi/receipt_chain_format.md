# NRC v1: links, encoding and the chain

This page covers the seven links of a receipt, how each is encoded, and how
they chain.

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
