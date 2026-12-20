# Attestation proofs: the JSON report, the limits and the evidence

This page covers the JSON report of `nonos-proof-verify`, what it does not check, and the tests and fuzz targets that hold it.

## The JSON report (v1)

`--json` prints one document instead of the text:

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
  `"note":"development root, not a release"`.
- `refusal` is a reason that covers the whole run (an unreadable root, a
  transcript that does not reproduce its root), else null.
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
  roots. Every committed capsule trailer verifies under the release root, each
  in a slot of its own.
- **Real fixture enrollments** (`tests/fixture`): a kernel, two capsules, and
  a development (path-only) enrollment, each with real proofs. Refused:
  - every header and path byte flipped, and proof bytes across the proof;
  - the wrong root; a swapped image; each of the 64 capability bits;
  - another epoch; every cut and extension; another kind;
  - a proof spliced from another slot onto a path that folds;
  - 600 random multi-byte mutants;
  - a tampered transcript.
- **The binary.** Each exit code, the JSON document (with file names that
  need escaping), and no unchecked run ever reading as verified.

`web/smoke.mjs` runs the browser module through the loader of the page. It checks
the committed material, the cases of the fixture and flipped trailers, and requires
each report to match the command line byte for byte.

`nonos-proof-verify/fuzz` holds two cargo-fuzz targets. `trailer` runs the
whole check, STARK included, against a real enrollment and admits only the
honest bytes. `transcript` runs the transcript reader.
