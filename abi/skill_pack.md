# Skill pack v1: a fine-tuned adapter and the score it is offered on

A skill pack is what a NONOS machine lists when it offers a LoRA adapter it
trained on its own verified work: listing kind 2, skill pack
([NOX_WORK_V1_CALLS.md](NOX_WORK_V1_CALLS.md), NoxWorkSettlement). `forge pack` writes one;
`forge examples` and `tools/nonos-agent-learn.py` make what goes in it.

## Files

A pack is a folder of four files, and a fifth once it is listed:

- `adapter.gguf`: the LoRA adapter, as llama.cpp loads it with `--lora`.
- `examples.jsonl`: the verified examples it was trained on, one per line,
  as `forge examples` wrote them; each names the run log that vouches for it.
- `CLAIM`: the score claim.
- `MANIFEST`: the contents of the pack by their hashes.
- `SCORE.json`, when listed: the machine signed SCORE Statement.

All hashes are SHA-256, written as 64 lower-case hex digits. All text is
UTF-8 with `\n` line ends and a final `\n`.

## MANIFEST

```
nonos-skillpack 1
adapter adapter.gguf <hash of adapter.gguf>
base <base model file name> <hash of the base model gguf>
examples examples.jsonl <hash of examples.jsonl> <number of examples>
claim CLAIM <hash of CLAIM>
```

The package hash, a listing `contentHash`, is the hash of `MANIFEST`.

## CLAIM

```
nonos-score 1
benchmark <hash of the project list>
projects <n>
base <hash of the base model gguf>
adapter <hash of adapter.gguf>
score <projects autonomous with the adapter>
baseline <projects autonomous without it>
<project> <seal root> <1|0 with> <1|0 without>      one line per project, in name order
```

The project list is one line per held-out project, `<project> <seal root>`,
in name order. The seal root of a project is the BLAKE3 seal root of its sealed
tests ([task_graph.md](task_graph.md) section 3), so the claim names exactly
the tests it was scored on.

The claim hash, a listing `claimHash`, is the hash of `CLAIM`.

## The SCORE Statement

Listed, the claim is also asserted by the listing machine: a Statement
(NOX_WORK_V1.md section 4) of kind 3, SCORE, whose `subject` is the
listingId and whose `body` is the claim hash, signed by the keyring with
the operator key of the machine. `forge pack --listing <id>`, given the
machine (`--machine`, `--release`, `--attestation`, `--chain`, and `--bond`
where the config holds no bond contract for the chain), writes it to
`SCORE.json` with every hash its signature is over. `--release` is the
release the attestation of the machine recorded (a releaseId, NOX_WORK_V1.md
section 3). No call reads a SCORE Statement; signed, it is evidence for
`proveEquivocation` and `proveContradiction`.

## What the score of a project means

A project counts as autonomous when the log replays of its run to `shipped` and
every sealed test passes on its shipped package, laid out afresh and run in
the box. `forge pack` grades every project again this way from the runs it
is given; it does not take the word of a run. The held-out projects are ones
the examples did not come from.

## How a claim is challenged

Anyone can rerun the held-out projects with the base model, with and
without the adapter, and grade them the same way. `challengeScore` on
the listing opens a jury (NoxJury, [NOX_WORK_V1_CALLS.md](NOX_WORK_V1_CALLS.md));
if it finds the claim does not reproduce, the bond of the listing machine is
slashed for the challenger and the listing is withdrawn. Model runs on CPU are not bit-exact
across machines, so a jury compares the score, not every token.
