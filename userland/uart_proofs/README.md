# uart_proofs

Host tests for the pure part of the aarch64 console UART, mounted by `#[path]`
from `src/arch/aarch64/uart/`:

- `divisor.rs`: the PL011 integer and fractional divisors, the 16550 divisor
  latch and the BCM2835 mini-UART baud register. Each is pinned at the
  values the boards here use (the 24 MHz PL011 of QEMU virt, the 48 MHz of the Pi
  PL011 and 250/500 MHz mini-UART, a 1.8432 MHz 16550), and swept to show
  the chosen divisor is the nearest one and that a rate no divisor can make
  is refused rather than truncated.

The x86_64 console, `src/arch/x86_64/console.rs`, is mounted whole by two
test binaries in `tests/`, over a model 16550 in `tests/model/mod.rs` that
stands in for `inb` and `outb` and records every port access:

- [`console_absent.rs`](tests/console_absent.rs#L32 "fn no_uart_is_found"): a
  machine with no UART at 0x3F8, whose bus reads 0xFF. The probe writes and
  reads the scratch register alone and finds nothing, and no byte written
  after it touches a port. A process of its own, since the probe's answer is a
  static the console never takes back.
- [`console_present.rs`](tests/console_present.rs#L57 "fn the_probe_leaves"):
  a UART that answers. The probe writes 0 to the interrupt enable register
  and nothing turns an interrupt on, so a receiver flooded with bytes raises
  none; 4096 bytes written over a flooded receiver all reach the wire, with
  one line-status read each and the receive buffer never read, so the
  console keeps no input anywhere
  ([`console_present.rs:68`](tests/console_present.rs#L68 "fn a_flooded"));
  a transmitter that never empties costs one byte exactly the console's
  [`TX_RETRIES`](../../src/arch/x86_64/console.rs#L32 "TX_RETRIES") reads, then
  the byte is dropped, and the next byte goes out once it empties
  ([`console_present.rs:81`](tests/console_present.rs#L81 "fn a_transmitter")).

With the probe's answer ignored, the bound raised to 10,000,000 or the
receive interrupt turned on, a test fails.

The same file is fuzzed over any UART the bus can present: see [fuzz](fuzz/README.md).

Limits: a transmitter that never empties costs every byte the whole bound,
not only the first; the aarch64 console stops waiting after one such miss
until the port has room (`src/arch/aarch64/uart/api.rs`). `console.rs` is an
extracted module, so it is held here as it is, not changed.

Run with `RUST_TEST_THREADS=1 cargo test --release --config
profile.release.overflow-checks=true` from this directory. `nix flake check`
runs the same as `proofs-uart_proofs`, with clippy.
