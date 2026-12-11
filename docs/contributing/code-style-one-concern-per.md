# Code style: One concern per file

Part of [Code style](code-style.md).

## One concern per file

A file holds one concern and stays at or under 125 lines, and a `mod.rs` only
declares modules and re-exports names. `src/arch/aarch64/mod.rs` is a plain
example: module declarations, then `pub use` lines, nothing else. When a file
would grow past the limit, move a part into a child module; `table_geom.rs` does
that with `table_span` and says why
([`userland/capsule_process_manager/src/pm/ui/table_geom.rs:30-34`](../../userland/capsule_process_manager/src/pm/ui/table_geom.rs#L30-L34 "table_span")).

The static checks enforce this in the bootloader only:

- A `mod.rs` under `nonos-bootloader/src` may hold comments, blank lines,
  attributes, `mod` declarations and `pub use` re-exports, or `boot_mod_bodies`
  fails the check ([`nonos-ci/run-static-checks.sh:2483-2503`](../../nonos-ci/run-static-checks.sh#L2483-L2503 "firmware_sig")). A plain `use` is
  not allowed there.
- Those `mod.rs` files stay at or under 75 lines (`boot_mod_oversize`,
  [`nonos-ci/run-static-checks.sh:2506-2512`](../../nonos-ci/run-static-checks.sh#L2506-L2512 "f")).
- Files under `nonos-bootloader/src/entry` stay at or under 75 lines and carry
  no comment after line 15, where the header ends (`boot_entry_oversize`,
  `boot_entry_comments`, [`nonos-ci/run-static-checks.sh:2547-2562`](../../nonos-ci/run-static-checks.sh#L2547-L2562 "boot_entry_comments")).
- The kernel verification module of the bootloader is held to the same two limits
  (`kernel_verify_oversize`, [`nonos-ci/run-static-checks.sh:2556-2571`](../../nonos-ci/run-static-checks.sh#L2556-L2571 "kernel_verify_oversize")).

Everywhere else `tools/nonos-unit-check`, which `nonos-ci/local-checks.sh` runs
before every push, holds each Rust file a change adds or touches to 125 lines,
and one already longer may only shrink. Older code does not all meet it.

## Comments

Say why, not what the next line does. A module opens with a `//!` comment that
says what the module is for and what it is not for; the one in
[`src/arch/time_counter.rs:21-26`](../../src/arch/time_counter.rs#L21-L26 "x86_64") names what `x86_64` and `aarch64` read and why
callers must not use it as wall-clock time.

- An `unsafe fn` documents its contract in a `# Safety` section, as
  `enable_interrupts` does ([`src/arch/abi.rs:46-50`](../../src/arch/abi.rs#L46-L50 "enable_interrupts")).
- An `unsafe` block has a `// SAFETY:` comment above it naming the fact that
  makes it sound, as the call to `rdrand_u64` does
  ([`src/arch/cpu_random/read.rs:36-39`](../../src/arch/cpu_random/read.rs#L36-L39 "rdrand_u64")).

No check requires a `SAFETY:` comment, so write one for every new `unsafe`
block. `tools/nonos_console.py` counts `unsafe {` sites and `SAFETY:` comments
across the tree and prints the comments, counted into `documented`, as a share
of the sites ([`tools/nonos_console.py:1329-1334`](../../tools/nonos_console.py#L1329-L1334 "documented")).

Shipping comments carry no markers of unfinished work. The `hygiene` scan
rejects the four in `COMMENT_PATTERNS`, among them `FIXME`, `for now` and
`placeholder`, in any line that starts as a comment
([`nonos-verify/src/hygiene/patterns.rs:32-33`](../../nonos-verify/src/hygiene/patterns.rs#L32-L33 "placeholder")).
