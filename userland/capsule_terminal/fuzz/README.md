# capsule_terminal fuzz

Cargo-fuzz targets for the readers in [capsule_terminal](../README.md) that take bytes from outside.
`pull_reply` reads what a web server sends the `pull` command, through the pull module mounted by
path ([`pull.rs`](fuzz_targets/pull_reply/pull.rs#L25 "scan.rs")). The request writer it mounts
alongside calls the terminal's own `format_u64`, mounted the same way
([`term.rs`](fuzz_targets/pull_reply/term.rs#L19 "format_u64.rs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`pull_reply`](fuzz_targets/pull_reply.rs#L58 "fuzz_target!(") | Nothing panics; a response head ends at its first blank line, a framed body lies inside the reply and is the length the head names, and a directory listing gives only names that stay inside the folder they are pulled to. | nightly ([list](../../../fuzz/targets.json)) |
| [`url_ping`](fuzz_targets/url_ping.rs#L66 "fuzz_target!(") | Nothing panics; a URL the `http` command takes keeps a host with no slash or colon, a path that starts with a slash and a port that is not 0, and is sent over TLS unless it starts with `http://`; an echo request reads back as what was built, with a checksum that holds. | nightly ([list](../../../fuzz/targets.json)) |
| [`shell_handed`](fuzz_targets/shell_handed.rs#L66 "fuzz_target!(") | Nothing panics; a line the desktop shell hands over runs, or waits on the prompt, only when it is UTF-8 with no control byte and no longer than `LINE_MAX`, and a policy string is only ever the answer to the field asked. | nightly ([list](../../../fuzz/targets.json)) |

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

`url_ping` mounts the `http` command's
[`parse_url`](../src/command/builtin/nox/http/url.rs#L32 "pub fn parse_url") and the `ping`
command's [`build_echo`](../src/command/builtin/ping/icmp.rs#L21 "pub fn build_echo") and
[`parse_reply`](../src/command/builtin/ping/icmp.rs#L38 "pub fn parse_reply"). A URL with no
`http://` in front goes over TLS whatever port it names
([`url_ping.rs:37`](fuzz_targets/url_ping.rs#L37 "assert_eq!(u.secure")), and every echo request
sums, checksum included, to all ones
([`url_ping.rs:63`](fuzz_targets/url_ping.rs#L63 "assert_eq!(sum(")).

`shell_handed` mounts the terminal's
[`handed::parse`](../src/term/handed/parse.rs#L42 "pub fn parse"), with the terminal's sizes
mounted beside it ([`term.rs`](fuzz_targets/shell_handed/term.rs#L19 "dimensions.rs")), and
[`decode_str`](../src/term/identity/wire.rs#L30 "pub fn decode_str"). A handed line holds no
byte below a space and no delete
([`shell_handed.rs:46`](fuzz_targets/shell_handed.rs#L46 "assert!(l.iter().all")), and a policy
string is the payload the reply's own header names
([`shell_handed.rs:63`](fuzz_targets/shell_handed.rs#L63 "assert_eq!(s, &rx")).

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
