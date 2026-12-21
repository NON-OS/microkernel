# capsule_browser_html_proofs

Host tests for the HTML parser of the browser. The crate builds for the host and compiles the tokenizer and the tree builder of `userland/capsule_browser` unchanged through `#[path]`, under the same module paths [`userland/capsule_browser_html_proofs/src/lib.rs:17`](src/lib.rs#L17 "//! Host proofs for the browser"), so `cargo test` runs the parser source the capsule ships against known answers and hostile input, with no boot, no renderer and no network. It has no dependencies [`userland/capsule_browser_html_proofs/Cargo.toml:16`](Cargo.toml#L16 "dependencies").

## What it mounts

| Shipping source | Mounted as | Holds |
|---|---|---|
| `userland/capsule_browser/src/browser/dom/mod.rs` | `browser::dom` [`userland/capsule_browser_html_proofs/src/browser/mod.rs:21`](src/browser/mod.rs#L21 "dom/mod.rs") | the tree builder and the node arena it fills |
| `userland/capsule_browser/src/browser/html/mod.rs` | `browser::html` [`userland/capsule_browser_html_proofs/src/browser/mod.rs:23`](src/browser/mod.rs#L23 "html/mod.rs") | the input decoder, the tokenizer and the character reference table |

Two local helpers read results back: `src/shape.rs`, the markup under an element, elements by name, the nesting depth and the structural invariants of the arena [`userland/capsule_browser_html_proofs/src/shape.rs:17`](src/shape.rs#L17 "//! What the proofs read back"), and `src/tokens.rs`, tokens as short strings read from a chosen tokenizer state [`userland/capsule_browser_html_proofs/src/tokens.rs:17`](src/tokens.rs#L17 "//! Tokens as short strings").

## The limits it holds the parser to

| Limit | Value | Source |
|---|---|---|
| Nodes per document | 60,000 | [`userland/capsule_browser/src/browser/dom/limits.rs:17`](../capsule_browser/src/browser/dom/limits.rs#L17 "pub const MAX_NODES") |
| Element depth, the document at 0 | 256 | [`userland/capsule_browser/src/browser/dom/limits.rs:23`](../capsule_browser/src/browser/dom/limits.rs#L23 "pub const MAX_DEPTH") |
| Attributes per document | 200,000 | [`userland/capsule_browser/src/browser/dom/limits.rs:28`](../capsule_browser/src/browser/dom/limits.rs#L28 "pub const MAX_ATTRS") |
| Attribute bytes per document | 16 MiB | [`userland/capsule_browser/src/browser/dom/limits.rs:31`](../capsule_browser/src/browser/dom/limits.rs#L31 "pub const MAX_ATTR_BYTES") |
| Attributes per tag | 64 | [`userland/capsule_browser/src/browser/html/tokenizer/limits.rs:20`](../capsule_browser/src/browser/html/tokenizer/limits.rs#L20 "pub const MAX_TAG_ATTRS") |
| Bytes of one attribute value | 1 MiB | [`userland/capsule_browser/src/browser/html/tokenizer/limits.rs:24`](../capsule_browser/src/browser/html/tokenizer/limits.rs#L24 "pub const MAX_VALUE") |

## What the tests hold

The oracle for each module is the WHATWG HTML Living Standard; the doc comment of each module names the sections it targets. The thirteen modules are listed in [`userland/capsule_browser_html_proofs/src/lib.rs:27-51`](src/lib.rs#L27-L51 "mod budget_tests").

| Module | Sections | Properties, by test |
|---|---|---|
| `tokenizer_tests.rs` | 13.2.5 [`userland/capsule_browser_html_proofs/src/tokenizer_tests.rs:17`](src/tokenizer_tests.rs#L17 "(13.2.5)") | names lowercased and the first duplicate attribute wins [`userland/capsule_browser_html_proofs/src/tokenizer_tests.rs:28`](src/tokenizer_tests.rs#L28 "fn names_are_lowercased_and_the_first_duplicate_wins"); a stray `<` is text; comments end where the standard says [`userland/capsule_browser_html_proofs/src/tokenizer_tests.rs:44`](src/tokenizer_tests.rs#L44 "fn comments_end_where_the_specification_says") |
| `raw_text_tests.rs` | 13.2.5.2 to 13.2.5.29 [`userland/capsule_browser_html_proofs/src/raw_text_tests.rs:17`](src/raw_text_tests.rs#L17 "(13.2.5.2 to 13.2.5.29)") | RCDATA and RAWTEXT end only at the right end tag; script data escapes hide a nested end tag; CDATA opens only in foreign content [`userland/capsule_browser_html_proofs/src/raw_text_tests.rs:24-42`](src/raw_text_tests.rs#L24-L42 "fn raw_text_ends_only_at_the_appropriate_end_tag") |
| `tree_tests.rs` | 13.2.6.4 [`userland/capsule_browser_html_proofs/src/tree_tests.rs:17`](src/tree_tests.rs#L17 "(13.2.6.4)") | html, head and body always exist; implied end tags; the adoption agency reopens misnested formatting; a table closes a paragraph except in quirks mode [`userland/capsule_browser_html_proofs/src/tree_tests.rs:30-66`](src/tree_tests.rs#L30-L66 "fn html_head_and_body_are_always_there") |
| `table_tests.rs` | 13.2.6.4.9 to 13.2.6.4.15 [`userland/capsule_browser_html_proofs/src/table_tests.rs:17`](src/table_tests.rs#L17 "(13.2.6.4.9 to 13.2.6.4.15)") | implied sections and rows; stray content fostered before the table [`userland/capsule_browser_html_proofs/src/table_tests.rs:29-53`](src/table_tests.rs#L29-L53 "fn sections_and_rows_are_implied") |
| `foreign_tests.rs` | 13.2.6.5 [`userland/capsule_browser_html_proofs/src/foreign_tests.rs:17`](src/foreign_tests.rs#L17 "(13.2.6.5)") | SVG names keep case and namespace; an HTML tag breaks out; MathML integration points hold HTML; self-closing honoured only in foreign content [`userland/capsule_browser_html_proofs/src/foreign_tests.rs:24-69`](src/foreign_tests.rs#L24-L69 "fn svg_names_keep_their_case_and_namespace") |
| `fragment_tests.rs` | 13.4 [`userland/capsule_browser_html_proofs/src/fragment_tests.rs:17`](src/fragment_tests.rs#L17 "(13.4)") | the context element sets the insertion mode and tokenizer state; innerHTML never adds html, head or body [`userland/capsule_browser_html_proofs/src/fragment_tests.rs:31-59`](src/fragment_tests.rs#L31-L59 "fn a_row_set_on_a_tbody_is_a_row") |
| `entity_tests.rs` | 13.2.5.72 to 13.2.5.80 [`userland/capsule_browser_html_proofs/src/entity_tests.rs:17`](src/entity_tests.rs#L17 "(13.2.5.72 to 13.2.5.80)") | the longest name in the full named table wins; numeric references follow the replacement rules [`userland/capsule_browser_html_proofs/src/entity_tests.rs:29-43`](src/entity_tests.rs#L29-L43 "fn the_longest_name_in_the_table_wins") |
| `legacy_tests.rs` | | a legacy name before `=` or a letter in an attribute stays as written; `push_decoded` keeps what it does not know [`userland/capsule_browser_html_proofs/src/legacy_tests.rs:26-37`](src/legacy_tests.rs#L26-L37 "fn an_attribute_keeps_a_legacy_name") |
| `input_tests.rs` | | one U+FFFD per maximal invalid UTF-8 subpart; BOM dropped and newlines normalised; values not cut at a fixed length; a value over 1 MiB dropped whole while the rest of the tag stays [`userland/capsule_browser_html_proofs/src/input_tests.rs:27-67`](src/input_tests.rs#L27-L67 "fn invalid_utf8_becomes_one_replacement_per_maximal_subpart") |
| `content_tests.rs` | | text merges unless a comment stood between; template and noscript children are ordinary children; pre and textarea drop one leading newline [`userland/capsule_browser_html_proofs/src/content_tests.rs:24-44`](src/content_tests.rs#L24-L44 "fn text_merges_unless") |
| `budget_tests.rs` | | a tag keeps its first attributes up to the cap; the document attribute budget holds; the node cap stops growth and says so [`userland/capsule_browser_html_proofs/src/budget_tests.rs:25-44`](src/budget_tests.rs#L25-L44 "fn a_tag_keeps_its_first_attributes_up_to_the_cap") |
| `hostile_tests.rs` | | nesting stops at the depth cap and keeps every element; unmatched end tags under a deep stack cost constant time; misnested formatting floods stay bounded [`userland/capsule_browser_html_proofs/src/hostile_tests.rs:26-59`](src/hostile_tests.rs#L26-L59 "fn nesting_stops_at_the_depth_cap") |
| `fuzz_tests.rs` | | 3,000 rounds of up to 400 markup pieces from a fixed xorshift seed, each document and fragment held to the arena invariants and the depth cap [`userland/capsule_browser_html_proofs/src/fuzz_tests.rs:47-49`](src/fuzz_tests.rs#L47-L49 "let mut rng = Rng(0x9E37_79B9_7F4A_7C15)"); 20 runs of 3,000 random openers stay under the cap [`userland/capsule_browser_html_proofs/src/fuzz_tests.rs:63`](src/fuzz_tests.rs#L63 "fn deep_random_nesting_stays_under_the_cap") |

## Coverage-guided fuzzing

The cargo-fuzz target `fuzz/fuzz_targets/html.rs` feeds any bytes as a page: the decoder, the tokenizer in every text mode and the tree builder must not panic and must end, and the document and fragment hold the arena invariants, both caps and both attribute budgets [`userland/capsule_browser_html_proofs/fuzz/fuzz_targets/html.rs:17-21`](fuzz/fuzz_targets/html.rs#L17-L21 "//! Any bytes as a page"). It is listed under `ci` in [`fuzz/targets.json:344`](../../fuzz/targets.json#L344 "userland/capsule_browser_html_proofs"); [fuzz/README.md](fuzz/README.md) says how to run it.

## Run it

```sh
cd userland/capsule_browser_html_proofs && cargo test --release
nix build .#checks.x86_64-linux.proofs-capsule_browser_html_proofs -L
```

`nix flake check` runs it as `proofs-capsule_browser_html_proofs`: every `userland/*_proofs` crate with a `Cargo.lock` is a proof lane [`tools/nix/checks.nix:22-24`](../../tools/nix/checks.nix#L22-L24 "proofDirs ="). The lane runs `cargo test --release` with overflow checks on [`tools/nix/checks.nix:149`](../../tools/nix/checks.nix#L149 "cargo test --frozen --release --config"), then clippy with `-D warnings` over all targets [`tools/nix/checks.nix:110`](../../tools/nix/checks.nix#L110 "cargo clippy --frozen --release --all-targets"). See [the flake checks page](../../docs/build/nix-flake-checks.md).

## Not covered

CSS, layout, paint, scripting, fetch and TLS are not mounted here; several of those are in `userland/capsule_browser_proofs`. Nothing in this crate runs the parser inside the capsule or on a machine.
