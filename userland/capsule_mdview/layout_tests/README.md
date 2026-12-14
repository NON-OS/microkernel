# mdview_layout_tests

Host tests for the Markdown layout of [`capsule_mdview`](../README.md). The layout and verdict files of the capsule are mounted by `#[path]` and depend on nothing but `std`, `pulldown-cmark` and the display scale of the toolkit, so they run under a plain `cargo test` without the CPL 3 system calls the capsule binary needs ([`Cargo.toml:4`](Cargo.toml#L4 "pulldown-cmark"), [`src/lib.rs:17`](src/lib.rs#L17 "layout")). It is a sibling crate rather than a `tests/` directory inside the capsule, so a test run never builds the runtime of the capsule ([`Cargo.toml:6`](Cargo.toml#L6 "sibling")).

## What it holds

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | `layout` and `verdict` from `src/mdview`, by path |
| [`src/fixtures.rs`](src/fixtures.rs) | the bytes the vfs capsule seeds at `/readme.txt`, and samples with headings, lists and code ([`fixtures.rs:20`](src/fixtures.rs#L20 "README")) |
| [`src/measure.rs`](src/measure.rs) | a fixed per-character advance in place of the TTF measure, so line breaks do not move with font revisions ([`measure.rs:22`](src/measure.rs#L22 "measure")) |

## What it proves

| Test | Property |
|---|---|
| [`readme.rs`](tests/readme.rs) | the seeded readme parses to two paragraphs; no wrapped line overflows the content width; wrapping loses no text; a narrower window reflows to more lines ([`readme.rs:45`](tests/readme.rs#L45 "no_wrapped_line_overflows_the_content_width")) |
| [`markdown.rs`](tests/markdown.rs) | block styles follow source order; heading and code text is kept; inline code survives wrapping as its own mono run; each list item opens its own block ([`markdown.rs:51`](tests/markdown.rs#L51 "inline_code_survives_wrapping_as_its_own_mono_run")) |
| [`nested.rs`](tests/nested.rs) | a nested list or a code block inside an item does not swallow the item ([`nested.rs:32`](tests/nested.rs#L32 "a_nested_list_does_not_swallow_the_outer_item")) |
| [`empty.rs`](tests/empty.rs) | an empty or blank file is named, not drawn blank ([`empty.rs:24`](tests/empty.rs#L24 "an_empty_file_is_named_not_drawn_blank")) |

## Run it

```sh
cargo test --manifest-path userland/capsule_mdview/layout_tests/Cargo.toml
```

Not run here on 2026-12-14: the offline registry lacks `pulldown-cmark`. The files hold 15 test functions.

## Limits

- Glyph widths are a stand-in; real font metrics and rendering are not checked ([`measure.rs:19`](src/measure.rs#L19 "Stand-in")).
- The readme fixture is a copy of the vfs seed, not read from it, so the two can drift ([`fixtures.rs:18`](src/fixtures.rs#L18 "seed.rs")).
