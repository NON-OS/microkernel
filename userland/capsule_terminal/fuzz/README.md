# capsule_terminal fuzz

A cargo-fuzz target for what a web server sends the terminal's `pull` command, read by the
pull module of [capsule_terminal](../README.md) mounted by path
([`pull.rs`](fuzz_targets/pull_reply/pull.rs#L25 "scan.rs")). The request writer it mounts
alongside calls the terminal's own `format_u64`, mounted the same way
([`term.rs`](fuzz_targets/pull_reply/term.rs#L19 "format_u64.rs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`pull_reply`](fuzz_targets/pull_reply.rs#L58 "fuzz_target!(") | Nothing panics; a response head ends at its first blank line, a framed body lies inside the reply and is the length the head names, and a directory listing gives only names that stay inside the folder they are pulled to. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

The first input byte picks what the rest is:

- a reply: when
  [`parse_head`](../src/command/builtin/nox/pull/http_parse.rs#L22 "pub fn parse_head")
  reads a head, its body starts right after the first `\r\n\r\n`
  ([`pull_reply.rs:37`](fuzz_targets/pull_reply.rs#L37 "assert_eq!(p.body_off, end)")); when
  [`frame`](../src/command/builtin/nox/pull/framing.rs#L33 "pub fn frame") frames it, the body lies
  inside the reply, is the content length the head names and no more than `MAX_BODY`
  ([`pull_reply.rs:39`](fuzz_targets/pull_reply.rs#L39 "assert!(p.body_off <= f.body.start"));
- a directory listing: every name
  [`parse_autoindex`](../src/command/builtin/nox/pull/recurse.rs#L24 "pub fn parse_autoindex")
  gives is quoted in the listing, and, with one trailing slash taken off, is not empty, `.`,
  `..` or a query, and holds no slash or backslash
  ([`pull_reply.rs:49`](fuzz_targets/pull_reply.rs#L49 "assert!(!core.contains")).

## Limits

- The fetch loop, redirects, gzip and the store writes are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/capsule_terminal/fuzz
cargo +nightly-2026-01-16 fuzz run pull_reply -- -max_total_time=1800
```
