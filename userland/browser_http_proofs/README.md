# browser_http_proofs

Host test crate for the HTTP response path of the browser. It compiles modules of
`userland/capsule_browser` through `#[path]`, at the paths the capsule gives
them, and runs them against known answers and recorded responses, with no
boot and no network. Its one dependency is `nonos_inflate` (`Cargo.toml`). The
browser itself is described in
[docs/using/browser.md](../../docs/using/browser.md).

## What is under test

`src/browser/mod.rs` mounts:

- `capsule_browser/src/browser/http/` and `url/`: request and response
  parsing, framing, chunked transfer, content codings, charsets.
- `fetch/apply_css/css_cut.rs` and `css_fold.rs`: folding a fetched sheet into
  the page CSS and deciding when the page lays out again.

`vectors/` holds the inputs: 54 synthetic RFC 9110 and RFC 9112 cases listed
in `vectors/cases.txt` with the outcome each must give, pages in legacy
encodings under `vectors/encodings/`, and a gzip vector (`kernel.gz`) with its
expected output, a gzip of bytes that are not text that stops before its
trailer (`gzip_binary_no_trailer.raw`), and 44 hostile responses under
`vectors/hostile/` listed in `vectors/hostile.txt` with the outcome each
must give.

## What the tests check

50 `#[test]` functions in fourteen test modules, listed in `src/lib.rs`:

- `cases_tests.rs`, `framing_tests.rs`, `chunked_tests.rs`, `keepalive_tests.rs`:
  every conformance case parses as listed, and framing agrees with parsing on
  each; chunk sizes, extensions and trailers; HTTP/1.0 and `Connection: close`
  do not keep the connection.
- `inflate_tests.rs`, `partial_tests.rs`: gzip and deflate decoding, a page cut
  short keeps what arrived, images and scripts are whole or nothing, a large
  page is cut at the inflate cap, and a decompression bomb is refused.
- `brotli_tests.rs`: a page sent as `br` reads as its bytes, with or without
  chunked framing; one cut short or corrupt is refused whole, every stream
  the reference encoder made decodes within its cap and not one byte past it,
  and the cap is the inflate cap and 256 times the coded size.
- `charset_tests.rs`, `sniff_tests.rs`, `prescan_tests.rs`: the header, then a
  `<meta>` within the first 1024 bytes, then a guess decide the encoding; a
  byte order mark wins and is removed.
- `refusal_tests.rs`: each refused response is refused for its own reason
  (status line, header cap, `Content-Length` against the body that came,
  lengths that disagree, chunked framing, codings), and the error page's
  words for each say what happened and hold none of the response.
- `hostile_tests.rs`: heads cut anywhere or past their cap, lengths too
  large or unreadable, chunk sizes that are no size, codings that do not
  undo or stack too deep, and bombs in every framing: each ends as listed,
  frames within the bytes that came, says why in words that hold none of
  the response, and holds no more than six times the inflate cap and
  twice its size at once.
- `css_fold_tests.rs`: a page lays out once whatever its sheets do, and an
  oversized sheet is cut after a whole rule.

## Running

```sh
cd userland/browser_http_proofs
cargo test --release
```

CI runs it through `nix flake check`, which `tools/nix/checks.nix` builds over
every `userland/*_proofs` crate with a `Cargo.lock`: the tests in release mode
with overflow checks on, then clippy over all targets with `-D warnings`.

## Not covered

The socket and DNS calls, TLS, the fetch state machine and the DOM are not
mounted here; `userland/capsule_browser_proofs` covers the fetch machine and
TLS records, `userland/capsule_browser_html_proofs` the HTML parser.
