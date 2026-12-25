# Marketplace: where this comes from

Where each fact on the pages of [Marketplace](marketplace.md) comes from in the code.

## Where this comes from

The code behind each section, at the commit in the footer.

- What you can install
  - The 20 tiers: `userland/capsule_market/linux-guests.json`, and the empty Linux list: `userland/capsule_market/linux-packages.txt`.
  - The tabs: `TABS` in [`userland/capsule_app_store/src/store/tab.rs:33`](../../userland/capsule_app_store/src/store/tab.rs#L33 "TABS"), and the empty-tab lines: `empty` in [`userland/capsule_app_store/src/store/tab.rs:52-61`](../../userland/capsule_app_store/src/store/tab.rs#L52-L61 "empty").
  - Only listings under `linux.` install: `ask` in [`userland/capsule_app_store/src/store/install.rs:28-44`](../../userland/capsule_app_store/src/store/install.rs#L28-L44 "ask").
  - The signed catalogue in the build: `signedInputs` in `tools/nix/capsules.nix`, and a seal that leaves it as it is: `seal` in `tools/nonos_seal/market.py`.
  - The payment capsule no profile embeds: `userland/capsule_payment`.
- Use the Marketplace window
  - The keys: `on_key` in [`userland/capsule_app_store/src/store/event_keys.rs:32-57`](../../userland/capsule_app_store/src/store/event_keys.rs#L32-L57 "on_key") and `act` in [`userland/capsule_app_store/src/store/event_actions.rs:29-66`](../../userland/capsule_app_store/src/store/event_actions.rs#L29-L66 "act").
- Use the Terminal
  - The four `market` forms: `USAGE` in [`userland/capsule_terminal/src/command/builtin/market/run.rs:21-22`](../../userland/capsule_terminal/src/command/builtin/market/run.rs#L21-L22 "USAGE").
- How a listing is checked before it installs
  - The built-in and newer catalogue: `PATH` and `BASELINE` in [`userland/capsule_market/src/boot_index.rs:22-31`](../../userland/capsule_market/src/boot_index.rs#L22-L31 "BASELINE").
  - One trusted operator key: `TRUSTED_OPERATORS` in [`userland/capsule_market/src/bootstrap_trust/keys.rs:23`](../../userland/capsule_market/src/bootstrap_trust/keys.rs#L23 "TRUSTED_OPERATORS").
  - The 11 gates: `GATES` in [`userland/market_proto/src/readiness.rs:24-36`](../../userland/market_proto/src/readiness.rs#L24-L36 "GATES"). `evaluate` decides the first six ([`userland/capsule_market/src/install_ready/checks.rs:29-66`](../../userland/capsule_market/src/install_ready/checks.rs#L29-L66 "evaluate")); `row` adds commerce, release attest, guest policy, price and bond, and answers ready only when all 11 pass ([`userland/capsule_market/src/install_ready/row.rs:21-34`](../../userland/capsule_market/src/install_ready/row.rs#L21-L34 "gates")).
  - The kernel second ask and the hand-off to `app.linux.install`: `install` in [`src/userspace/init/linux_jobs/service.rs:47-73`](../../src/userspace/init/linux_jobs/service.rs#L47-L73 "install").
  - The chat program held to its BLAKE3: `install` in [`userland/capsule_linux/src/linux/install/tier/install.rs:40-54`](../../userland/capsule_linux/src/linux/install/tier/install.rs#L40-L54 "install"), with `pinned` in [`userland/capsule_linux/src/linux/install/tier/program.rs:29`](../../userland/capsule_linux/src/linux/install/tier/program.rs#L29 "pinned").
  - A Linux package and what it depends on: `closure` and `fetch` in `install_all` at [`userland/capsule_linux/src/linux/install/run.rs:45-69`](../../userland/capsule_linux/src/linux/install/run.rs#L45-L69 "install_all").
  - The two `Installed software` answers: `MODES` in [`userland/capsule_setup_wizard/src/render/screens/local_software.rs:25`](../../userland/capsule_setup_wizard/src/render/screens/local_software.rs#L25 "MODES").
- What needs a network
  - Linux packages over Tor: `for_installs` in [`userland/nonos_route_link/src/chosen.rs:46-48`](../../userland/nonos_route_link/src/chosen.rs#L46-L48 "for_installs").
- Where installs are kept
  - The held-in-memory line: `installed_line` in [`userland/market_proto/src/reason/line.rs:25-32`](../../userland/market_proto/src/reason/line.rs#L25-L32 "installed_line").
- When an install stops
  - The reasons, and when Retry is offered: `reason` in [`userland/market_proto/src/reason/line.rs:54-59`](../../userland/market_proto/src/reason/line.rs#L54-L59 "reason").
  - Host tests that pass: `market_proofs` (425 tests in the crate; 418 passed on 2026-12-21).
- Install a package file
  - What the installer does: `userland/capsule_installer/README.md`.
  - The images that carry it: `nonos-capsule-installer` in the `microkernel-desktop-base` list in `Cargo.toml`, dropped from the air-gapped profile by `networkFeatures` in [`tools/nix/config.nix:50-58`](../../tools/nix/config.nix#L50-L58 "networkFeatures").
- Put the file in /pkgs
  - The tiles of a `desktop-dock` build: `refresh` in [`userland/capsule_desktop_shell/src/server/packages.rs:28-45`](../../userland/capsule_desktop_shell/src/server/packages.rs#L28-L45 "refresh").
- The Launchpad of a `desktop-dock` build
  - The `Install package?` panel: `begin` in [`userland/capsule_desktop_shell/src/server/handlers/pkg_install.rs:21-31`](../../userland/capsule_desktop_shell/src/server/handlers/pkg_install.rs#L21-L31 "begin").
  - The hidden-caps line: `TRUNCATED` in [`userland/capsule_desktop_shell/src/render/pkg_consent.rs:20`](../../userland/capsule_desktop_shell/src/render/pkg_consent.rs#L20 "TRUNCATED").
- Install from the Terminal
  - The `pkg` usage: `USAGE` in [`userland/capsule_terminal/src/command/builtin/nox/pkg/work.rs:35`](../../userland/capsule_terminal/src/command/builtin/nox/pkg/work.rs#L35 "USAGE").
  - The store lines of `pkg status`: `status` in [`userland/capsule_terminal/src/command/builtin/nox/pkg/manage.rs:28`](../../userland/capsule_terminal/src/command/builtin/nox/pkg/manage.rs#L28 "status").
  - Ctrl+C stops only the waiting: `stop_waiting` in [`userland/capsule_terminal/src/command/builtin/nox/pkg/job_step.rs:48`](../../userland/capsule_terminal/src/command/builtin/nox/pkg/job_step.rs#L48 "stop_waiting").
- What is checked
  - The 16 MiB limit: `MAX_PACKAGE` in [`userland/capsule_installer/src/server/handlers/pkg_query.rs:26`](../../userland/capsule_installer/src/server/handlers/pkg_query.rs#L26 "MAX_PACKAGE").
  - The kernel checks: `run` in [`src/syscall/microkernel/capsule_verify/verify.rs:49-86`](../../src/syscall/microkernel/capsule_verify/verify.rs#L49-L86 "run"), with the trailer under `verify_measured` in [`src/security/capsule_attest/verify.rs:42`](../../src/security/capsule_attest/verify.rs#L42 "verify_measured").
  - The digest checked again on approval: `pkg_commit` in [`userland/capsule_installer/src/server/handlers/pkg_commit.rs:39-51`](../../userland/capsule_installer/src/server/handlers/pkg_commit.rs#L39-L51 "pkg_commit").
- Where it lands, and whether it stays
  - The four parts' names: `EXTS` in [`userland/capsule_installer/src/server/handlers/pkg_paths.rs:23`](../../userland/capsule_installer/src/server/handlers/pkg_paths.rs#L23 "EXTS").
  - Written to the disk store when data is kept: `may_persist` in [`userland/capsule_vfs/src/server/handlers/store_install.rs:63`](../../userland/capsule_vfs/src/server/handlers/store_install.rs#L63 "may_persist").
- Running it
  - The launch question for a name typed in a Terminal: `installed` in [`userland/capsule_desktop_shell/src/server/handlers/launch_by_name/installed.rs:32-38`](../../userland/capsule_desktop_shell/src/server/handlers/launch_by_name/installed.rs#L32-L38 "installed").
- When a package is refused
  - The refusal lines: `package` in [`userland/capsule_desktop_shell/src/state/says/refusals.rs:23-34`](../../userland/capsule_desktop_shell/src/state/says/refusals.rs#L23-L34 "package") and `error` in [`userland/capsule_terminal/src/command/builtin/nox/pkg/emit.rs:38-46`](../../userland/capsule_terminal/src/command/builtin/nox/pkg/emit.rs#L38-L46 "error").
