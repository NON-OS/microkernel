# docs_core

`nonos_docs_core` reads a Markdown page into blocks, gives each heading an
anchor, and wraps a block into lines for a renderer. `no_std` with `alloc`,
no dependencies. A renderer on the machine and a pack built on the host
share these rules, so an anchor the pack resolves is an anchor the renderer
finds.

## Public surface

| Item | What it does | Source |
|---|---|---|
| `parse(src) -> Vec<Block>` | Headings, paragraphs, fenced code, lists, quotes, GitHub tables, rules. An HTML comment is dropped. | `src/parse.rs`, `src/parse/list.rs`, `src/parse/table.rs` |
| `parse_inline(src) -> Vec<Inline>` | Code spans, strong, emphasis, links, backslash escapes; an image reads as its alt text. | `src/inline.rs` |
| `slug(text)` | The heading anchor: lower case, letters, digits, `-` and `_` kept, a space becomes `-`. The repository host and the site use the same rule. | `src/slug.rs` |
| `outline(blocks) -> Vec<Heading>` | The headings in order; a repeated anchor gains `-1`, `-2`. | `src/slug.rs` |
| `wrap(spans, max, measure) -> Vec<Line>` | Lines no wider than `max`, broken at spaces; a word wider than the line breaks between characters. The caller measures, so one wrap serves a proportional face and a fixed cell. | `src/layout.rs` |
| `pack::build` | Pages to a pack: block trees with resolved links, titles, sections, and a word index. | `src/pack/write.rs`, `src/pack/links.rs`, `src/pack/terms.rs` |
| `pack::Pack::open`, `blocks`, `find` | Read a pack; decode one page when it opens. A truncated or altered pack reads as `None`. | `src/pack/read.rs`, `src/pack/cursor.rs` |
| `pack::Pack::search` | Prefix search: each query word matches the index words it begins; a page must match every word; a title word weighs 24, a heading word 4, a body word 1. | `src/pack/search.rs` |
| `anchors(blocks)` | The `<a id>` anchors of a page and their blocks. | `src/anchor.rs` |

A space between two words is drawn plain, so a code box or a link underline
never runs across it (`styles_split_runs_and_keep_spaces` in
`tests/layout.rs`).

## Limits

The parser reads the subset of Markdown the pages under `docs/` use. It does
not read setext headings, indented code blocks, reference links or inline
HTML other than `<a id="x"></a>` and `<br>`; any other `<...>` reads as
text, since the pages use it for placeholders such as `<name>`.

Quotes, lists, emphasis and links nest at most 32 deep (`MAX_NEST` in
`src/block.rs`); deeper, a quote or list reads as plain paragraphs and a
marker as its text. The pack reader takes a tree no deeper than the parser
makes and reserves no more than it has read (`src/pack/cursor.rs`).

## Tests

```
cd userland/docs_core && cargo test
```

`tests/parse.rs` holds the block and inline cases and parses every page
under `docs/`, checking that a non-empty page gives blocks and that every
outline entry points at a heading block. `tests/layout.rs` wraps with a
width of one unit per character. `tests/pack.rs` builds a pack of two
pages and checks each link scheme, the tables, prefix search and ranking,
and that every truncation and every flipped byte of the pack reads as
`None` or decodes without a panic.
`tests/nest.rs` parses pages of deeply nested quotes and links and reads a
pack of nested quotes; `tests/reserve.rs` counts the heap a forged pack
of nested lists takes. Two fuzz targets are in [`fuzz/`](fuzz/README.md).
