# usbnet_proofs

Host-runnable proofs for the USB network core. The shipped modules are
mounted at the same paths the drivers name (`nonos_usbnet::desc`, ...), so a
the proofs of the driver crate takes this crate as `nonos_usbnet`.

The code under test is [nonos_usbnet](../nonos_usbnet/README.md).

## Tests

```
cargo test --manifest-path userland/usbnet_proofs/Cargo.toml
```

63 tests:

| File | Tests | What it shows |
|---|---|---|
| `src/batch_tests.rs` | 1 | net.core asks a card for OP_RX_BATCH before anything else and binds the batch path when the card answers it with status 0 |
| `src/book_tests.rs` | 5 | Which ports a pass tries |
| `src/changing_tests.rs` | 4 | A device whose answers come short or change between reads: only the bytes it sent are taken, never what was asked for, and a configuration is never read past the length its own head gave |
| `src/contract_tests.rs` | 5 | The NNET contract as net.core holds it, read from the source of the net.core: the same numbers for the same operations, and no answer to an operation net.core numbers that it could read as another |
| `src/desc_fuzz_tests.rs` | 2 | The descriptor walk over random bytes and over the configurations of QEMU mutated: nothing panics, and what is read stays inside its own rules |
| `src/desc_tests.rs` | 5 | The descriptor walk over QEMU the configurations of usb-net, and over bytes a hostile device could send |
| `src/found_tests.rs` | 3 | Reading a device descriptors over endpoint 0 |
| `src/hosts_book_tests.rs` | 2 | Each host keeps its own port book, and a host that never registers costs nothing but its lookup |
| `src/hosts_tests.rs` | 2 | Every USB host searched, fastest first: two modelled hosts, a device on each, both served, and a host that registers late picked up next pass |
| `src/manifest_tests.rs` | 1 | The capabilities the manifest of each USB NIC capsule asks for, read from the Capsule.mk the build signs: IPC, Memory and Crypto, with Debug only as the optional bit a serial-debug build grants |
| `src/nnet_tests.rs` | 3 | The NNET answers net.core and net.l2 get, bound and unbound |
| `src/present_tests.rs` | 3 | What a look at the notification endpoint says of the device being there, and when it is asked GET_STATUS besides |
| `src/reader_sweep_tests.rs` | 1 | Every reader the class drivers bind on, over configurations told one lie: each finds what the model finds in the descriptors the walk owes, so an honest descriptor after a lie is still found where it stands |
| `src/resend_tests.rs` | 2 | A single frame whose reply came too late is not lost: net.core asks the same number again and gets the same frame (nonos_mac::resend) |
| `src/say_tests.rs` | 1 | What reaches the serial log when a device comes up: how the drawn address was taken, never the address |
| `src/scan_tests.rs` | 3 | The search, run whole against a played driver.xhci0: what a slow device and a failing one cost the thread that answers net.core |
| `src/station_tests.rs` | 3 | The station address every bind is handed: drawn from CryptoRandom, made locally administered unicast, and drawn once a run, the same for every bind in it; without entropy no device is addressed (`entropy`), and it is never formatted (`format`) |
| `src/station_tests/entropy.rs` | 2 | Without entropy no device is addressed, and the address the device carries is never taken in its place; once entropy comes, the search goes on with the address drawn then |
| `src/station_tests/format.rs` | 1 | A station address has no `Debug`, so no `{:?}` puts it in a log line or a panic message (C5): only `bytes()` reaches the six bytes |
| `src/stats_gone_tests.rs` | 5 | What tells a device gone: failed looks far apart never add up, and an answered look hides no failed send; and how long the link reads down once the next one is bound |
| `src/stats_tests.rs` | 2 | What the driver counts, and when it takes a device as gone |
| `src/total_sweep_tests.rs` | 1 | wTotalLength told wrong: the configuration read is cut where the count of the device and the control buffer allow, and every descriptor wholly inside what came is found |
| `src/walk_sweep_tests.rs` | 2 | The walk over configurations built sound and then told one lie: it gives each descriptor it owes as built, reads the bytes of only the buffer, and ends |
| `src/xhci_client_tests.rs` | 4 | The client side of driver.xhci0 against replies a broken or hostile controller driver could send: each is refused by name, none panics |
| `src/xhci_count_tests.rs` | 2 | Counts and lengths in driver.xhci0 replies that reach past the bytes that came, or past what was asked for: each is refused, none is read |

Every `*_proofs` crate with a Cargo.lock runs in the flake checks
(`tools/nix/checks.nix`).
Fuzz targets are in [fuzz/](fuzz/README.md).
The libc under the mounted files is [libc_shim/](libc_shim/README.md).

## Limits

driver.xhci0 and every device are played by the proof; no test reaches a USB
controller.
