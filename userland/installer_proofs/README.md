# installer_proofs

Host proofs for the load and package handlers of
[`capsule_installer`](../capsule_installer/README.md). Two integration test
targets mount the real handler sources with `#[path]`; host stand-ins replace
only the syscalls, the installer pid, the kernel service registry and the vfs
client ([`Cargo.toml`](Cargo.toml), [`src/lib.rs`](src/lib.rs)). The library
itself holds nothing. It uses `nonos-pack-core` to lay out real NOS1 packages
and pins `blake3` 1.8.6. No other crate depends on it.

## What it holds

| Path | Role |
|---|---|
| [`tests/handlers_host.rs`](tests/handlers_host.rs#L32 "handlers") | the load and pkg handlers, driven through their request frames |
| [`tests/parts_host.rs`](tests/parts_host.rs#L29 "artifacts") | the `Artifacts` reader of the load handler on its own |
| [`tests/support/packages.rs`](tests/support/packages.rs#L20 "MAX_PACKAGE") | NOS1 packages as `nonos-pack` lays them out: header, four entries, sections, a two-signature trailer |
| [`tests/support/caps_of.rs`](tests/support/caps_of.rs#L24 "CAPS_OF_SPAWN_WINDOW"), [`verify.rs`](tests/support/verify.rs#L28 "NAME") | stand-ins for `mk_caps_of` and `mk_capsule_verify`, each call kept |
| [`tests/support/syscall.rs`](tests/support/syscall.rs#L25 "tag") | the syscall bridge under the real `capsule_load.rs` |
| [`tests/support/store.rs`](tests/support/store.rs#L28 "ERR_INVALID"), [`clients.rs`](tests/support/clients.rs#L19 "vfs") | vfs stat, install, uninstall and read over one store |

## What it proves

| Property | Cite |
|---|---|
| Each package op refuses a sender the kernel says lacks the right, and the dispatcher gates before any op (S-13b) | [gate](tests/handlers_host/gate_tests.rs#L32 "each_package_op_needs_a_launcher_and_asks_about_its_own_sender") |
| The four store artifacts are read under a 16 MiB cap; one byte past it is refused | [read](tests/handlers_host/load_by_name_read_tests.rs#L32 "the_four_artifacts_are_read_as_the_installer_one_byte_past_max_artifact"), [artifacts](tests/parts_host/artifacts_tests.rs#L34 "read_takes_max_artifact_bytes_and_refuses_one_more") |
| A spawned capsule is attributed to the sender pid, never to a pid in the payload | [on behalf](tests/handlers_host/load_by_name_tests.rs#L25 "on_behalf_of_is_the_sender_pid_and_never_the_payload") |
| A refused load is told to its sender with its reason, and to no one else | [outcome](tests/handlers_host/load_outcome_tests.rs#L39 "a_refused_load_is_told_to_its_sender_with_its_reason_and_to_no_one_else") |
| A sender naming no capability set gets the manifest set; the installer reads the manifest head with the kernel layout | [own caps](tests/handlers_host/own_caps_tests.rs#L54 "a_sender_naming_no_set_gets_the_manifest_s_own"), [layout](tests/handlers_host/own_caps_glue_tests.rs#L33 "the_installer_reads_the_head_with_the_kernel_s_layout") |
| `pkg_query` reads a 16 MiB package whole and verified; one byte more is refused unverified | [query](tests/handlers_host/pkg_query_tests.rs#L35 "a_package_of_max_package_bytes_is_read_whole_and_verified") |
| `pkg_commit` installs a verified package whole, and refuses one whose digest is not the committed one | [commit](tests/handlers_host/pkg_commit_tests.rs#L29 "a_verified_package_of_max_package_bytes_is_installed_whole") |
| A committed package loads by name; a name a running service holds is not installed | [installed](tests/handlers_host/pkg_installed_tests.rs#L38 "a_committed_package_loads_by_name_from_its_verified_sections") |
| The op table is 1 to 8; op 3, `OP_LOAD_FROM_STORE`, is retired and refused with `EINVAL` | [ops](tests/handlers_host/protocol_tests.rs#L30 "the_op_table_is_one_to_eight_with_the_loads_at_three_and_four"), [retired](tests/handlers_host/retired_tests.rs#L31 "op_3_is_refused_and_loads_nothing") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/installer_proofs/Cargo.toml
```

Run on 2026-12-14: 36 tests passed, 0 failed.

## Limits

The kernel side of `capsule_load`, `mk_capsule_verify` and `mk_caps_of` is a
stand-in with a set answer, so the signature and admission checks of the
kernel are not run here. The real store and vfs capsules are not booted.
