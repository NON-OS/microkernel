# ADR 0012: product system calls become requests to services

**Status:** proposed, 2026-12-20. Design only: this record changes no code. It sorts the product calls into those that move to a service over IPC, those that wait for the root task of ADR 0013, and those that stay because the kernel is the party that must answer.

How to read it. A sentence about the tree cites the file and line it rests on, on main at 374735aeb. A sentence marked "proposed" describes code that does not exist.

## Context

The kernel publishes 232 calls (`grep -c '^\[desc\.' abi/syscalls.toml`, 14c7774b0, 2026-12-20). Some of them carry a request from one capsule to a party that runs in ring 0 only because init does. A call that goes away keeps its number and answers EINVAL ([`src/syscall/microkernel/retired.rs:17`](../src/syscall/microkernel/retired.rs#L17 "retired under the stable-ABI rule")).

## What the code does today

1. **Battery is a relay.** `capsule_acpi` evaluates the battery methods and reports through `MkAcpiPower`; the kernel keeps the word and answers `MkBatteryStatus` from it ([`src/syscall/microkernel/battery.rs:27`](../src/syscall/microkernel/battery.rs#L27 "runs no AML")).
2. **Install is a request to init.** `MkAppInstall` checks the id and queues it for init ([`src/syscall/microkernel/app_install.rs:52`](../src/syscall/microkernel/app_install.rs#L52 "request_install")); nothing the caller says about readiness is taken, init asks the market ([`:31`](../src/syscall/microkernel/app_install.rs#L31 "Nothing the caller says")).
3. **Launch waits on init.** `MkAppLaunch` refuses while init has a run waiting ([`src/syscall/microkernel/app_launch.rs:59`](../src/syscall/microkernel/app_launch.rs#L59 "run_waiting")).
4. **The market policy is already in ring 3.** The kernel side embeds, spawns and names the market capsule and does not parse its JSON or know its pricing ([`src/security/market_capsule/mod.rs:20`](../src/security/market_capsule/mod.rs#L20 "does not parse")).
5. **Consent is asked by the kernel.** Local consent ([`src/syscall/microkernel/local_consent.rs:17`](../src/syscall/microkernel/local_consent.rs#L17 "MkLocalConsent")), the developer root ([`src/syscall/microkernel/enrol_dev_root.rs:17`](../src/syscall/microkernel/enrol_dev_root.rs#L17 "MkDevRootRequest")), the send consent ([`src/syscall/microkernel/send_consent.rs:17`](../src/syscall/microkernel/send_consent.rs#L17 "MkSendConsentAsk")) and the workbench identity ([`src/syscall/microkernel/workbench_of.rs:17`](../src/syscall/microkernel/workbench_of.rs#L17 "MkWorkbenchOf")).

## Decision

Proposed, in three groups:

1. **Battery, first of the moves.** `capsule_acpi` serves the battery and AC word over IPC to the capsules its manifest lists as peers; the libc `battery` call asks it. The boot census reads the same word for its summary line ([`src/hardware/boot_census/gather.rs:101`](../src/hardware/boot_census/gather.rs#L101 "state")), so the census takes its battery fact from the capsule too, or keeps a report of its own, before `MBAT` retires. `MACP` retires only if the census no longer needs it. The critical-battery shutdown takes a separate report and does not move here.
2. **Moves with the root task (ADR 0013):** `MkAppInstall`, `MkAppInstallStatus`, `MkAppUninstall`, `MkAppLaunch`, the tool run and `MkProveJob`. Each becomes a request to the root task, gated by a capability the store, the shell or the window holds; each old call retires once no capsule uses it. The spawn admission check stays in ring 0 and decides every start the root task asks for.
3. **Stays: consent and keys.** The kernel asks for consent on its own console so that no capsule can forge the yes of the person; local sign and verify use machine keys; install source hands out the bytes the loader verified. In these the kernel is the party whose answer counts, so a move would make the kernel trust a capsule for the very property. Nothing here changes.

## Why the kernel no longer trusts the answer

- Battery: the kernel enforces nothing on a charge; today it only caches what a capsule said. After the move it holds nothing.
- Install and launch: the root task can only ask. The kernel admits each image by its own measurement and attestation path and grants only what its manifest names; a bug in the root task can start the wrong admitted program, never an unadmitted one or one with more capabilities. Readiness is already the verdict of the market capsule, checked again by the gates of `userland/market_proto/src/readiness.rs`.

## Limits

- Group 1 reaches libc, `capsule_acpi`, `capsule_terminal`, the manifest of every reader and the census, measured at 107 code lines of the kernel battery path (`grep -cvE` over `battery.rs`, `battery/`, `acpi/power.rs`, `power_report.rs`, 14c7774b0, 2026-12-20). Group 2 cannot land before ADR 0013; both are 0.9.5 work.
- Each retired call reaches every capsule that links the libc call; each such capsule needs the new IPC peer in its manifest, and the Linux personality is unaffected.
- Ring-0 lines that leave are measured per unit, never promised.

## Check it yourself

- `grep -rln 'MBAT\|MkBatteryStatus' userland` lists the callers of the battery call.
- Each unit: every shipped kernel profile, `python3 scripts/check_syscall_abi.py`, `bash nonos-ci/local-checks.sh origin/main`, `python3 tools/nonos-tcb` down or equal, a booted run on Nil with the shell indicator and the About page showing the charge.
