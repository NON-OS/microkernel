# kernel_proofs fuzz

cargo-fuzz targets for kernel source that [kernel_proofs](../README.md) mounts unchanged: the
capsule ELF header reader, the syscall gate and allowlist, the peer layout and pin rules, the mmap
allocator, the capability IPC core, the thread redirect decision, the FADT and MADT readers, the GPT
reader, the MkData name checks, the launch word, feed piece and artifact bounds, the capability
grant, revoke and check rules, the futex waiter lists, the IRQ and receive wait rules, the reply
inbox rule, the address-space lock slots, the launch and ACPI owner gates, the ledger of bytes
capsule loads hold, the HDA and AHCI clients' reading of their drivers' replies and the NVMe
client's sector reads ([`Cargo.toml:17`](Cargo.toml#L17 "ELF"),
[`Cargo.toml:37`](Cargo.toml#L37 "kernel_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`elf_header`](fuzz_targets/elf_header.rs#L34 "assert") | Any bytes as a capsule ELF: no panic; an accepted program header table lies inside the file in 56-byte entries. | nightly ([list](../../../fuzz/targets.json)) |
| [`syscall_gate`](fuzz_targets/syscall_gate.rs#L81 "fuzz_target!(") | Each 32-byte step a call (number, capability bits, address, length): decode agrees with the ABI registry, capability bits round-trip, and a decision depends only on token and number. | nightly, seeded ([list](../../../fuzz/targets.json)) |
| [`allowlist`](fuzz_targets/allowlist.rs#L59 "assert") | The allowlist of a capsule against the capability tables it comes from: a call the tables allow and the list refuses, or the reverse, is a crash; an unsigned token permits nothing. | nightly ([list](../../../fuzz/targets.json)) |
| [`peer_rows`](fuzz_targets/peer_rows.rs#L65 "assert") | `peer_rows_shape.rs` of MkPeerReadRows: a layout is taken exactly when a u128 reference allows it, and every row of a taken layout lies inside its span at the offset the syscall copies it to. | nightly ([list](../../../fuzz/targets.json)) |
| [`peer_pin`](fuzz_targets/peer_pin.rs#L48 "fuzz_target!(") | `pin_rule.rs` mounted from `src/kernel_core/surface_registry/pin`: a shape is pinned exactly when the reference allows it, and no page a guest may not pin is taken ([`fuzz_targets/peer_pin.rs:27`](fuzz_targets/peer_pin.rs#L27 "pin_rule.rs")). | nightly ([list](../../../fuzz/targets.json)) |
| [`mmap_va_views`](fuzz_targets/mmap_va_views.rs#L49 "assert") | Any run of reserves and releases on `mmap_va`, held to a model: a view release returns only an exact live guarded range; no range or guard overlaps another. | nightly ([list](../../../fuzz/targets.json)) |
| [`pin_world`](fuzz_targets/pin_world.rs#L76 "assert") | Maps, pins, unpins, reprotects, unmaps, exits, attaches and releases through the pin, register, unmap and rights rules: no view reads a freed frame, and no frame is left held at the end. | nightly ([list](../../../fuzz/targets.json)) |
| [`cap_ipc`](fuzz_targets/cap_ipc.rs#L58 "assert") | Any sequence of capability core calls (`src/capabilities/core`): after every step the invariants of `cap_core/invariants.rs` hold. | nightly ([list](../../../fuzz/targets.json)) |
| [`msg_wire`](fuzz_targets/msg_wire.rs#L30 "fuzz_target!(") | Any bytes through `msg_wire.rs` of the capability core: bytes that fit a message are taken and come back byte for byte, longer ones are refused, and any length field encodes without reading past the words. | nightly ([list](../../../fuzz/targets.json)) |
| [`driver_reply`](fuzz_targets/driver_reply.rs#L38 "fuzz_target!(") | Any bytes as the reply a driver capsule sends a client in the kernel, through the v1 frame decoder they all share ([`decode_v1_response`](../../../src/services/lifecycle/transport/frame.rs#L63 "pub fn decode_v1_response")): a reply is taken only under the magic and version asked, with a payload of its status and at most the most body bytes, all inside what came back; its fields are the bytes at their places ([`driver_reply.rs:53`](fuzz_targets/driver_reply.rs#L53 "the body")); and a reply framed by them reads back the same. | nightly ([list](../../../fuzz/targets.json)) |
| [`hda_reply`](fuzz_targets/hda_reply.rs#L98 "fuzz_target!(") | Any status and body as the reply the HDA driver capsule sends the kernel, through the client calls of `src/hardware/hda_capsule/client` mounted by path with only the transport and caller gate stood in for: a nonzero status is lifted as `status_map.rs` says; a reply is taken exactly when it holds the bytes its call reads, and every field is then the bytes at its place ([`hda_reply_check.rs:66`](fuzz_targets/hda_reply_check.rs#L66 "every field the bytes at its place")); a codec or stream list is no longer than its cap or what it declares. | nightly ([list](../../../fuzz/targets.json)) |
| [`ahci_reply`](fuzz_targets/ahci_reply.rs#L98 "fuzz_target!(") | Any status and body as the reply the AHCI driver capsule sends the kernel, through the client calls of `src/hardware/ahci_capsule/client` mounted by path with only the transport and caller gate stood in for: a nonzero status is lifted as `status_map.rs` says; a capacity, controller or port list reply is taken exactly when it holds the bytes its call reads, every field then the bytes at its place, and a port list no longer than its cap or what it declares; a read is taken only as exactly the sectors asked ([`ahci_reply_check.rs:106`](fuzz_targets/ahci_reply_check.rs#L106 "the sectors read")) and leaves the buffer untouched otherwise ([`ahci_reply_check.rs:104`](fuzz_targets/ahci_reply_check.rs#L104 "a refused read wrote the buffer")). | nightly ([list](../../../fuzz/targets.json)) |
| [`nvme_read`](fuzz_targets/nvme_read.rs#L118 "fuzz_target!(") | Any LBA size, MDTS and run of bad read replies from the NVMe driver capsule, against the sector reads of `src/hardware/nvme_capsule/client` mounted by path with only the transport, caller gate, generation and log stood in for: a namespace the client cannot address is refused; every capsule read is of whole LBAs, at least one, within MDTS and the buffer ([`nvme_read_check.rs:113`](fuzz_targets/nvme_read_check.rs#L113 "a read past MDTS")); the LBAs the sectors touch are read each once and in order ([`nvme_read_check.rs:118`](fuzz_targets/nvme_read_check.rs#L118 "each once, in order")); a read taken holds the drive's bytes; and the first bad reply ends the read with its error. | nightly ([list](../../../fuzz/targets.json)) |
| [`thread_redirect`](fuzz_targets/thread_redirect.rs#L44 "assert") | MkThreadRedirect `decide.rs`: only ops 0 to 2, only a user-half handler, and a thread marked only when an independent reading of ADR 0002 allows it. | nightly ([list](../../../fuzz/targets.json)) |
| [`acpi_tables`](fuzz_targets/acpi_tables.rs#L60 "fuzz_target!(") | Any bytes as a FADT and a MADT, through `fadt_decode.rs` and `madt/walk.rs` mounted by path: a FADT is taken only for a FACP table, and bytes past its length change nothing; every MADT structure follows the last and ends inside the table. | nightly ([list](../../../fuzz/targets.json)) |
| [`gpt_table`](fuzz_targets/gpt_table.rs#L95 "fuzz_target!(") | The first sectors, last sector and entry array of a disk through the GPT reader of `src/hardware/block_device/gpt`, mounted by path: a believed table names partitions on the disk, none sharing a sector. | nightly ([list](../../../fuzz/targets.json)) |
| [`wait_rules`](fuzz_targets/wait_rules.rs#L38 "fuzz_target!(") | Any timeouts and clock readings through `irq/bound.rs` and `ipc/wait_rule.rs` mounted by path: an IRQ wait is never zero and never past `MAX_WAIT_MS` ([`wait_rules.rs:41`](fuzz_targets/wait_rules.rs#L41 "assert!(ms > 0")), and a receive with nothing queued tries again only with no timeout, times out only once its time has passed, and otherwise sleeps no later than its start plus its timeout ([`wait_rules.rs:51`](fuzz_targets/wait_rules.rs#L51 "Next::SleepUntil(at)")). | nightly ([list](../../../fuzz/targets.json)) |
| [`ipc_rules`](fuzz_targets/ipc_rules.rs#L41 "fuzz_target!(") | Any facts and numbers through `ipc/reply_dest.rs`, `ipc/enqueued_at.rs` and `retired.rs` mounted by path: a service's answer lands only in the inbox its live, reachable caller still owns ([`ipc_rules.rs:56`](fuzz_targets/ipc_rules.rs#L56 "assert!(facts.alive")), a message is never queued after now ([`ipc_rules.rs:65`](fuzz_targets/ipc_rules.rs#L65 "never queued after now")), and only the retired numbers are refused as retired. | nightly ([list](../../../fuzz/targets.json)) |
| [`space_claims`](fuzz_targets/space_claims.rs#L31 "fuzz_target!(") | Any run of claims and releases on `memory/space_claims.rs` mounted by path: every caller of one address space gets that space's lock slot and two spaces with callers never share one ([`space_claims.rs:45`](fuzz_targets/space_claims.rs#L45 "one space, one slot")), and a claim is refused only when every slot is held by another space ([`space_claims.rs:20`](fuzz_targets/space_claims.rs#L20 "refused only when")). | nightly ([list](../../../fuzz/targets.json)) |
| [`launch_gate`](fuzz_targets/launch_gate.rs#L36 "fuzz_target!(") | Any caller, listing and number through `app_launch_rule.rs` and `acpi/owner_gate.rs` mounted by path: MkAppLaunch runs a listing for no one only from a free launcher and as a served run only for a capsule that owns it ([`launch_gate.rs:53`](fuzz_targets/launch_gate.rs#L53 "assert_eq!(got, want)")), and the ACPI calls only the owner may make are exactly its list. | nightly ([list](../../../fuzz/targets.json)) |
| [`held_bytes`](fuzz_targets/held_bytes.rs#L35 "fuzz_target!(") | Any run of reserves, drops and thread teardowns on `capsule_load/held_bytes.rs` mounted by path: the ledger's sum is always the bytes of the holds still live ([`held_bytes.rs:67`](fuzz_targets/held_bytes.rs#L67 "the sum is the bytes")), a reserve is refused for a gone caller, past the bound or with every slot taken ([`held_bytes.rs:48`](fuzz_targets/held_bytes.rs#L48 "assert_eq!(got.is_some()")), and a hold a teardown took back gives nothing back twice. | nightly ([list](../../../fuzz/targets.json)) |
| [`data_name`](fuzz_targets/data_name.rs#L31 "fuzz_target!(") | Any bytes as the name an MkData call gives, through `data/name_shape.rs` and `data/kept_name.rs` mounted by path: a well-formed name is one flat name of 1 to 63 bytes under the root that does not start with a dot, and ForeignExec is asked about exactly the kept names ([`data_name.rs:46`](fuzz_targets/data_name.rs#L46 "asked, kept")), so a caller without it reaches none of them ([`data_name.rs:47`](fuzz_targets/data_name.rs#L47 "assert_eq!(reached")). | nightly ([list](../../../fuzz/targets.json)) |
| [`syscall_words`](fuzz_targets/syscall_words.rs#L78 "fuzz_target!(") | Any numbers and bytes through `app_launch_word.rs`, `data/feed_piece.rs` and `capsule_load/bounds.rs` mounted by path: MkAppLaunch takes a word only from a window that owns its listing, under that capsule's prefix, plain and at most `MOST` bytes ([`syscall_words.rs:51`](fuzz_targets/syscall_words.rs#L51 "assert!(mine")); an MkData feed piece never wraps and never runs past its feed ([`syscall_words.rs:59`](fuzz_targets/syscall_words.rs#L59 "assert_eq!(n, (len - done)")); an artifact is admitted only within its bound and copied whole in pieces no longer than `PIECE` ([`syscall_words.rs:75`](fuzz_targets/syscall_words.rs#L75 "assert_eq!(at, len)")). | nightly ([list](../../../fuzz/targets.json)) |
| [`cap_rules`](fuzz_targets/cap_rules.rs#L38 "fuzz_target!(") | Any words as the operands of sys_cap_grant, sys_cap_revoke and MkCapCheck, and any register as a narrowed argument, through `capability/grant_rule.rs`, `capability/check_gate.rs` and `narrow.rs` mounted by path: a grant never gives a bit the caller lacks ([`cap_rules.rs:19`](fuzz_targets/cap_rules.rs#L19 "the caller lacks")) or the envelope of the target bars ([`cap_rules.rs:47`](fuzz_targets/cap_rules.rs#L47 "above its envelope")), only init revokes from a protected service ([`cap_rules.rs:53`](fuzz_targets/cap_rules.rs#L53 "assert!(adm")), and a register is never cut down to a field it does not fit. | nightly ([list](../../../fuzz/targets.json)) |
| [`futex_queue`](fuzz_targets/futex_queue.rs#L81 "fuzz_target!(") | Any run of waits, leaves and wakes on `futex/waiters.rs` mounted by path: a wake takes the live waiters in the order they came and no more than asked ([`futex_queue.rs:70`](fuzz_targets/futex_queue.rs#L70 "assert_eq!(woken, live)")), a waiter that leaves early takes itself out or passes its wake on to the next live one ([`futex_queue.rs:57`](fuzz_targets/futex_queue.rs#L57 "assert!(!ended(n)")), and no list is kept empty ([`futex_queue.rs:21`](fuzz_targets/futex_queue.rs#L21 "no list is kept empty")). | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/kernel_proofs/fuzz
python3 seed.py --out corpus/syscall_gate
cargo +nightly-2026-01-16 fuzz run syscall_gate
```

CI names each target in `fuzz/targets.json` as crate `userland/kernel_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-kernel_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L17 "Seed") writes one 32-byte step per call the ABI registry names, with every
capability and with none, and one seed that runs them all; CI seeds `syscall_gate` with it.
`mmap_va_model.rs` is a module, not a target. The corpus stays out of the tree (`.gitignore` line 2,
`corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
