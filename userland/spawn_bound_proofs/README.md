# spawn_bound_proofs

Host proofs of the capsule-load bound of the kernel: a capsule started on behalf of a parent never holds a capability the parent lacks, unless the parent is a launcher ([`Cargo.toml:19`](Cargo.toml#L19 "launcher")). The kernel bound, its capability table and the capability arithmetic of verified spawn are mounted by `#[path]` ([`userland/spawn_bound_proofs/src/lib.rs:35`](src/lib.rs#L35 "capabilities")); only the process table, the serial line, the manifest and the attested parent stand in ([`stand_in.rs:17`](src/stand_in.rs#L17 "process")). The same bound is held for tool runs, app instances, the Linux personality roles and argument vectors. No other crate depends on it; the flake runs it as `proofs-spawn_bound_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    parent["parent or caller"] -->|MkCapsuleLoad| loader["load_capsule_from_vfs"]
    loader -->|bound check| spawn["verified spawn"]
    loader -->|bit beyond parent| refusal["refused, one serial line"]
    spawn -->|caps within parent| child["child capsule"]
    class parent,child ring3
    class loader,spawn ring0
    class refusal refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## What it proves

| Area | Property | Tests |
|---|---|---|
| Bound | within the parent is allowed and one bit more is not; only a launcher may start beyond itself; a spawned child stays within its parent even under a launcher | [`userland/spawn_bound_proofs/src/tests/bound.rs:48`](src/tests/bound.rs#L48 "within_the_parent_is_allowed_and_one_bit_more_is_not"), [`userland/spawn_bound_proofs/src/tests/bound.rs:60`](src/tests/bound.rs#L60 "a_launcher_may_start_beyond_itself_and_only_a_launcher"), [`userland/spawn_bound_proofs/src/tests/bound.rs:77`](src/tests/bound.rs#L77 "a_spawned_child_stays_within_its_parent_even_when_the_parent_is_a_launcher") |
| Ambient | `CoreExec`, `IPC` and `Memory` count as held by every parent | [`ambient.rs:26`](src/tests/ambient.rs#L26 "the_ambient_set_is_held_by_every_parent") |
| Check | applied against the attributed parent, else the caller; an unknown caller or parent is refused | [`check.rs:45`](src/tests/check.rs#L45 "the_installer_is_bound_by_whoever_it_loads_for"), [`:58`](src/tests/check.rs#L58 "an_unknown_caller_or_parent_is_refused") |
| Broker | a broker naming no parent, or itself, is refused even within its own set | [`broker.rs:35`](src/tests/broker.rs#L35 "a_broker_naming_no_parent_is_refused_even_within_itself"), [`:45`](src/tests/broker.rs#L45 "a_broker_naming_itself_is_refused") |
| Manifest | a sender asking one bit beyond the manifest is refused; the load check agrees with verified spawn over many masks | [`asked.rs:35`](src/tests/asked.rs#L35 "a_sender_asking_for_one_bit_more_is_refused_and_it_is_said"), [`verify_agree.rs:27`](src/tests/verify_agree.rs#L27 "asked_agrees_with_the_verified_spawn_over_many_masks") |
| Wiring | the loader checks the bound before it spawns | [`wired.rs:45`](src/tests/wired.rs#L45 "the_loader_checks_the_bound_before_it_spawns") |
| Tools | a tool holds no more than its caller unless a launcher; no tool name is exempt; the run path checks before every spawn; only the init self-test runs a tool as the kernel | [`tool.rs:37`](src/tests/tool.rs#L37 "a_caller_without_the_bits_is_refused_and_it_is_said"), [`tool_exempt.rs:37`](src/tests/tool_exempt.rs#L37 "no_name_is_exempt"), [`tool_glue.rs:22`](src/tests/tool_glue.rs#L22 "the_run_path_checks_before_every_spawn"), [`:43`](src/tests/tool_glue.rs#L43 "only_init_s_self_test_takes_the_kernel_run") |
| Tool argv | a blob whose first word is a start header is refused with `EINVAL` on every tool start path | [`tool_argv.rs:28`](src/tests/tool_argv.rs#L28 "a_plain_header_is_refused"), [`userland/spawn_bound_proofs/src/tests/tool_argv_glue.rs:41`](src/tests/tool_argv_glue.rs#L41 "every_tool_start_takes_its_words_from_tool_words"), [`userland/spawn_bound_proofs/src/tests/tool_argv_glue.rs:60`](src/tests/tool_argv_glue.rs#L60 "the_refusal_is_einval") |
| Development tools | a test tool that asks `Debug` runs only for a caller holding the sandbox set and `Debug` | [`tool_dev_serial.rs:33`](src/tests/tool_dev_serial.rs#L33 "a_caller_with_the_sandbox_set_and_debug_runs_it"), [`:39`](src/tests/tool_dev_serial.rs#L39 "a_caller_without_debug_or_spawn_window_is_refused_once_debug_is_asked") |
| Instances | an app instance installs exactly the app own caps; the call carries a name only | [`instance.rs:54`](src/tests/instance.rs#L54 "the_call_carries_a_name_and_only_queues_it"), [`:63`](src/tests/instance.rs#L63 "an_instance_installs_its_app_s_own_caps") |
| Linux roles | only the install role asks for `Network` or `StreamImport`, and only it starts the model fetcher | [`linux_no_net_role.rs:38`](src/tests/linux_no_net_role.rs#L38 "only_the_install_role_asks_for_network"), [`linux_roles.rs:63`](src/tests/linux_roles.rs#L63 "the_install_role_starts_the_fetcher_and_no_other_role_does") |
| Argv | the largest install argv fits `ARGV_BYTES_MAX`; one byte or one word past it is refused | [`argv_bound.rs:30`](src/tests/argv_bound.rs#L30 "the_largest_install_argv_fits"), [`:49`](src/tests/argv_bound.rs#L49 "an_argv_one_byte_past_the_bound_is_refused"), [`:58`](src/tests/argv_bound.rs#L58 "an_argv_one_word_past_the_bound_is_refused") |
| Build environment | the environment cargo gives a build script fits a start, with features and `links` metadata past the old 64 variables and 2048 bytes | [`start_env_cargo.rs:71`](src/tests/start_env_cargo.rs#L71 "the_measured_build_script_fits"), [`:81`](src/tests/start_env_cargo.rs#L81 "a_crate_with_features_and_links_fits") |
| Words | words are counted before any is kept, two kept for the hwcap words beside a header, and a tool header with its words held to the word bound, all E2BIG | [`argv_text.rs:33`](src/tests/argv_text.rs#L33 "words_past_the_bound_are_refused_before_any_is_kept"), [`:50`](src/tests/argv_text.rs#L50 "a_header_blob_keeps_room_for_the_hwcap_words"), [`start_header.rs:77`](src/tests/start_header.rs#L77 "a_tool_header_and_its_words_fit_the_word_bound") |
| Linux routes | the `linux` command and `linux --box` hold their words to the bound before any spawn and answer `E2BIG` | [`tool_argv_glue.rs:84`](src/tests/tool_argv_glue.rs#L84 "the_linux_routes_hold_their_words_to_the_bound_as_e2big") |

## Run it

```sh
cargo test --manifest-path userland/spawn_bound_proofs/Cargo.toml
```

Run on 2026-12-14: 47 passed, 0 failed.

## Limits

- The wiring and glue tests read kernel source with comments removed ([`source.rs:17`](src/tests/source.rs#L17 "comment")); they do not run the load path.
- It bounds what a child may hold, not what a launcher may hold; see [capabilities](../../docs/kernel/capabilities-what-each-bit.md).
