# usb_hub_proofs

Host proofs for `nonos_usb_hub`, the shared USB hub class that [capsule_driver_usb_hub](../capsule_driver_usb_hub/README.md) links, and for `nonos_usb_virt`, the virtual ports a host lists for parked children. Both crates are path dependencies, so the code under test is the code the drivers link ([`lib.rs`](src/lib.rs#L16 "against")); the hub capsule wire is mounted by path and its one libc call goes to the [shim](libc_shim/README.md). The proofs cover the hub descriptor, port status and route rules, and the port walk over a modelled hub and clock. It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `userland/capsule_driver_usb_hub` (1 file) | [`lib.rs:68`](src/lib.rs#L68 "wire") |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L16 "against") | Declares the fake host, the sweeps and the tests; mounts the hub capsule `wire.rs` |
| [`mod.rs`](src/fake/mod.rs#L16 "answering"), [`model.rs`](src/fake/model.rs#L16 "modelled"), [`state.rs`](src/fake/state.rs#L17 "modelled") | Modelled hubs and the devices on their ports, answering as USB 2.0 chapter 11 and USB 3.2 chapter 10 say |
| [`host.rs`](src/fake/host.rs#L16 "nonos_usb_hub"), [`classes.rs`](src/fake/classes.rs#L16 "caller") | The library `Host` over modelled hubs and a clock that moves only when the walk waits; the caller side that binds, attaches or leaves each child |
| [`control.rs`](src/fake/control.rs#L16 "requests"), [`standard.rs`](src/fake/standard.rs#L16 "standard"), [`status.rs`](src/fake/status.rs#L17 "GET_STATUS") | Hub class requests, standard requests and port status as a modelled device answers them |
| [`bringup_steps.rs`](src/bringup_steps.rs#L17 "millisecond"), [`sweep_answer.rs`](src/sweep_answer.rs#L17 "GET_STATUS"), [`sweep_rng.rs`](src/sweep_rng.rs#L17 "generator") | A bring-up looked at every millisecond; a host whose port status answers any four bytes; the seeded sweep generator |

## What it proves

- [`bringup_tests.rs`](src/bringup_tests.rs#L17 "deadline"), [`bringup_turn_tests.rs`](src/bringup_turn_tests.rs#L17 "debounced"), [`bringup_swap_tests.rs`](src/bringup_swap_tests.rs#L17 "swapped"), [`bringup_failure_tests.rs`](src/bringup_failure_tests.rs#L17 "deadline") (6 tests): a port device is brought up one step per look with every wait a deadline (100 ms debounce, reset read no sooner than 10 ms, 10 ms recovery), one device at a time at address 0, at most three tries a minute; a reset that never ends fails at 800 ms
- [`hub_clock_tests.rs`](src/hub_clock_tests.rs#L17 "Bringing") (2 tests): bringing up ports never sleeps, and a hub whose ports flap stays within its port reset budget
- [`hub_descriptor_tests.rs`](src/hub_descriptor_tests.rs#L17 "descriptor"), [`hub_removable_tests.rs`](src/hub_removable_tests.rs#L2 "DeviceRemovable"), [`hub_sweep_tests.rs`](src/hub_sweep_tests.rs#L17 "descriptors") (8 tests): hub descriptors from QEMU, a common USB 2 hub chip and a SuperSpeed hub decode; a descriptor too short for its port count is refused; a sweep over 1 to 255 ports with one lie reads only the bytes the hub sent
- [`hub_port_tests.rs`](src/hub_port_tests.rs#L17 "status"), [`port_sweep_tests.rs`](src/port_sweep_tests.rs#L17 "GET_STATUS") (3 tests): port status words as USB 2.0 table 11-21 and USB 3.2 table 10-10 lay them out; a short answer is none
- [`hub_route_tests.rs`](src/hub_route_tests.rs#L17 "section") (2 tests): route string and TT rules of xHCI 1.2 sections 8.9 and 6.2.2
- [`enum_hostile_tests.rs`](src/enum_hostile_tests.rs#L2 "endpoint") (3 tests): an endpoint 0 size the speed does not allow is not parked, and a status endpoint with no size or interval is not polled
- [`walk_tests.rs`](src/walk_tests.rs#L16 "modelled"), [`walk_more_tests.rs`](src/walk_more_tests.rs#L16 "address") (6 tests): the walk over a high-speed hub: attach, bring up through route and TT, unplug, a reset that never ends, a refused address, a hub below a hub removed whole
- [`parker_tests.rs`](src/parker_tests.rs#L16 "nonos_usb_hub"), [`virt_park_tests.rs`](src/virt_park_tests.rs#L16 "OP_PARK"), [`virt_list_tests.rs`](src/virt_list_tests.rs#L16 "OP_PARK"), [`virt_claim_tests.rs`](src/virt_claim_tests.rs#L16 "claimant") (9 tests): children are parked with the host by `OP_PARK`, read back whole by `nonos_usb_virt`, listed as virtual ports, and claimed with the slot going to the claimant
- [`hub_leaves_tests.rs`](src/hub_leaves_tests.rs#L17 "keyboard") (2 tests): a hub pulled off its root port with a keyboard and a mouse parked below it and the keyboard claimed by driver.usb_hid0: every slot the walk held is given back to a `nonos_usb_virt` table; the unclaimed mouse goes at once; the claimed keyboard's port reads disconnected in every listing, whoever lists first, until the HID driver gives its slot back, and then both slots go with the port; the HID driver forgets a port by that same connected bit
- [`wire_reply_tests.rs`](src/wire_reply_tests.rs#L17 "controller") (3 tests): a reply on the capsule wire is read only as far as it came, whatever length its header names

## Run it

```sh
cargo test --manifest-path userland/usb_hub_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 42 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- The hubs and devices are models from the USB specifications; no test here drives a real hub.
- Host controller transfers are not exercised: the fake host answers each request directly. The controllers are proved in their own crates, such as [uhci_proofs](../uhci_proofs/README.md).
- The library source names no overcurrent state, so overcurrent handling is not proved.
