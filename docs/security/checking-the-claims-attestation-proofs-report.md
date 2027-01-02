# Attestation proofs: the JSON report, the limits and the evidence

This page covers the JSON report of `nonos-proof-verify`, what it does not check, and the tests and fuzz targets that hold it.

## The JSON report (v1)

Every command but `boot` prints this one document with `--json` instead of the text
([`json`](../../nonos-proof-verify/src/report.rs#L194 "json"),
[`FORMAT_VERSION`](../../nonos-proof-verify/src/report.rs#L28 "FORMAT_VERSION")):

```json
{"format":"nonos-proof-verify","version":1,"tool_version":"1.0.0",
 "verdict":"verified","exit_code":0,"release":true,
 "root":{"hex":"a318...","release":true,"name":"capsule policy root",
         "file":"nonos-data/trust/policy/zk_capsule_policy_root.bin"},
 "transcript":{"file":"...","slots":115,"root_reproduced":true},
 "refusal":null,
 "results":[{"trailer":"...","image":null,"kind":"capsule","slot":30,
             "measurement":"...","caps":"0x0000000000000059",
             "verdict":"verified","proof":"stark",
             "stage":null,"code":null,"reason":null}]}
```

- `release` is true only for a verified run under a committed release root
  where every trailer is a STARK.
- A development root has `"release":false` and
  `"note":"development root, not a release"`
  ([note](../../nonos-proof-verify/src/report.rs#L205 "note")).
- `refusal` is a reason that covers the whole run (an unreadable root, a
  transcript that does not reproduce its root), else null
  ([`refusal`](../../nonos-proof-verify/src/report.rs#L213 "refusal")).
- A field that does not apply is null, never missing.
- A later format that changes the meaning of a field will carry another `version`.

## What it does not check

It checks enrollment, the path and the STARK, and nothing else:
- not a capsule signature or manifest (`nonos-verify trust-chain`);
- not the TCG log or the boot-root approval record (`nonos-boot-measure`);
- not whether a release root was approved: it only names the root.

## Evidence

`cargo test --release` in `nonos-proof-verify` (a test lane) covers:
- **The committed material.** All three committed transcripts reproduce their
  roots ([test](../../nonos-proof-verify/tests/release_material.rs#L27 "every_committed_transcript_reproduces_its_root")).
  Every committed capsule trailer verifies under the release root, each in a
  slot of its own ([test](../../nonos-proof-verify/tests/release_material.rs#L50 "every_committed_capsule_trailer_verifies_under_the_release_root")).
- **Real fixture enrollments** ([`tests/fixture`](../../nonos-proof-verify/tests/fixture/README.md#L3 "Real")):
  a kernel slot with a real proof, two capsules enrolled natively and again as
  v4 trailers with real proofs, and the same capsules under a development
  root ([`mutants.rs`](../../nonos-proof-verify/tests/mutants.rs#L44 "the_honest_trailers_pass")). Refused:
  - every header and path byte flipped, and proof bytes across the proof
    ([test](../../nonos-proof-verify/tests/mutants.rs#L68 "a_flipped_byte_anywhere_is_refused"));
  - the wrong root; a swapped image; each of the 64 capability bits
    ([root](../../nonos-proof-verify/tests/mutants.rs#L87 "the_wrong_root_is_refused"),
    [image](../../nonos-proof-verify/tests/mutants.rs#L104 "a_swapped_image_is_refused"),
    [bits](../../nonos-proof-verify/tests/mutants.rs#L127 "bit"));
  - another epoch; every cut and extension; another kind
    ([epoch](../../nonos-proof-verify/tests/mutants.rs#L138 "another_epoch_is_refused"),
    [cuts](../../nonos-proof-verify/tests/mutants.rs#L155 "a_cut_or_extended_trailer_is_refused"),
    [kind](../../nonos-proof-verify/tests/mutants.rs#L177 "another_kind_is_refused"));
  - a proof spliced from another slot onto a path that folds
    ([test](../../nonos-proof-verify/tests/mutants.rs#L206 "a_proof_from_another_slot_is_refused"));
  - 600 random multi-byte mutants ([test](../../nonos-proof-verify/tests/mutants.rs#L254 "for"));
  - a tampered transcript ([test](../../nonos-proof-verify/tests/cli.rs#L382 "a_tampered_transcript_is_refused")).
- **The binary.** Each exit code, the JSON document (with file names that
  need escaping), and no unchecked run ever reading as verified
  ([exit 1](../../nonos-proof-verify/tests/cli.rs#L129 "refusals_exit_one"),
  [JSON](../../nonos-proof-verify/tests/cli.rs#L421 "json_is_one_well_formed_v1_document_whatever_the_file_names"),
  [exit 2](../../nonos-proof-verify/tests/cli.rs#L211 "what_cannot_be_checked_exits_two_and_never_reads_as_verified")).

[`web/smoke.mjs`](../../nonos-proof-verify/web/smoke.mjs#L20 "npv") runs the browser module through the loader of the page. It checks
the committed material, the cases of the fixture and flipped trailers, and requires
each report to match the command line byte for byte.

`nonos-proof-verify/fuzz` holds four cargo-fuzz targets ([`Cargo.toml`](../../nonos-proof-verify/fuzz/Cargo.toml#L37 "name")). `trailer` runs the
whole check, STARK included, against a real enrollment and admits only the
honest bytes ([`trailer.rs`](../../nonos-proof-verify/fuzz/fuzz_targets/trailer.rs#L68 "HONEST")).
[`transcript`](../../nonos-proof-verify/fuzz/fuzz_targets/transcript.rs#L17 "transcript") runs the
transcript reader. [`device`](../../nonos-proof-verify/fuzz/fuzz_targets/device.rs#L17 "entries") runs the
wire parser and canonical round trip of raw device entries.
[`format8`](../../nonos-proof-verify/fuzz/fuzz_targets/format8.rs#L64 "stark") feeds the
whole check format 8 proofs behind the honest kernel path, and requires
every one to be refused by the STARK verifier itself.
