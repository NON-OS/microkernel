# capsule_browser_html_proofs fuzz target

A cargo-fuzz target for the HTML of the browser parsing on any bytes, registered
in `fuzz/targets.json` under `ci`.

| Target | Input |
|---|---|
| `html` | Any bytes as a page: the decoder, the tokenizer in every text mode and the tree builder never panic and always end, and the document and fragment hold the arena invariants, the depth and node caps and both attribute budgets |

Run it locally with a nightly toolchain and cargo-fuzz:

    cd userland/capsule_browser_html_proofs/fuzz
    cargo fuzz run html -- -max_total_time=60

A crash leaves its input under `artifacts/html/`; the corpus each run grows
is under `corpus/html/`. CI runs it through `nonos-ci/fuzz-run.sh`.
