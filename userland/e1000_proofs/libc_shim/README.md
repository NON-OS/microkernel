# e1000_proofs libc_shim

A host stand-in for `nonos_libc` under the included Intel e1000 driver files, named `nonos_libc` on the library side so their `use` lines resolve unchanged ([`Cargo.toml:5`](Cargo.toml#L5 "nonos_libc")). Its user is [`e1000_proofs`](../README.md) ([`../Cargo.toml:24`](../Cargo.toml#L24 "libc_shim")).

The call that matters is `crypto_random`. The station address is drawn from it, and the driver promises that with no entropy the card is never brought on the air under the address in its EEPROM; the tests switch entropy off to hold the driver to that ([`src/lib.rs:20`](src/lib.rs#L20 "crypto_random")). Deadlines wait on the turns of the running device model from `nonos_devmodel`, so a reset waits for the model to answer ([`Cargo.toml:21`](Cargo.toml#L21 "nonos_devmodel")).

| File | Stands in for |
|---|---|
| [`src/entropy.rs`](src/entropy.rs) | the entropy switch and `crypto_random` |
| [`src/deadline.rs`](src/deadline.rs), [`src/look.rs`](src/look.rs) | the uptime deadline of reset and the transmit watchdog; a test acting when the driver looks at the clock |
| [`src/devices.rs`](src/devices.rs), [`src/mmio.rs`](src/mmio.rs) | the device list a test offers; a BAR map of at most the length a test allows |
| [`src/pci.rs`](src/pci.rs), [`src/pci_write.rs`](src/pci_write.rs), [`src/steps.rs`](src/steps.rs) | the PCI Command register, its two write forms, and a log of each write and give-back |
| [`src/grants.rs`](src/grants.rs) | release calls, recorded per thread |
| [`src/ipc.rs`](src/ipc.rs), [`src/debug.rs`](src/debug.rs) | requests a test lines up and their replies; console lines kept per thread |
| [`src/safe_forms.rs`](src/safe_forms.rs) | the safe wrappers under the names libc gives them |

## Limits

It holds no NIC itself; registers are answered by the device model the tests run, and no capability is enforced beyond what a test scripts.
